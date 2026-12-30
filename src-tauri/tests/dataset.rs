//! Checks the GDAL inside the app: `pnpm test`.

// Included on its own, so the tests don't need any of the window code.
#[path = "../src/dataset.rs"]
mod dataset;

use std::env::consts::DLL_EXTENSION;
use std::ffi::CStr;
use std::path::Path;
use std::process::Command;

use gdal::raster::Buffer;
use gdal::spatial_ref::SpatialRef;
use gdal::vector::{Geometry, LayerAccess, LayerOptions, OGRwkbGeometryType};
use gdal::{Dataset, DriverManager};

// Paths under `/vsimem/` are files that GDAL keeps in memory.

#[test]
fn reads_a_raster() {
    gdal_src::load();
    let path = "/vsimem/raster.tif";
    let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
    let mut raster = driver
        .create_with_band_type::<u8, _>(path, 30, 20, 3)
        .unwrap();
    raster
        .set_spatial_ref(&SpatialRef::from_epsg(32618).unwrap())
        .unwrap();
    raster.close().unwrap();

    let info = dataset::read(path).unwrap();
    let raster = info.raster.unwrap();
    assert_eq!(info.format, "GeoTIFF");
    assert_eq!((raster.width, raster.height, raster.bands), (30, 20, 3));
    assert_eq!(
        raster.crs.as_deref(),
        Some("WGS 84 / UTM zone 18N (EPSG:32618)")
    );
    assert!(info.layers.is_empty());
}

#[test]
fn reads_vector_layers() {
    gdal_src::load();
    let path = "/vsimem/places.gpkg";
    write_a_place("GPKG", path);

    let info = dataset::read(path).unwrap();
    assert!(info.raster.is_none());
    assert_eq!(info.layers.len(), 1);
    assert_eq!(info.layers[0].name, "places");
    assert_eq!(info.layers[0].geometry, "Point");
    assert_eq!(info.layers[0].features, 1);
    assert_eq!(info.layers[0].crs.as_deref(), Some("WGS 84 (EPSG:4326)"));
}

#[test]
fn reads_a_file_on_the_web() {
    gdal_src::load();
    let info = dataset::read(
        "https://raw.githubusercontent.com/OSGeo/gdal/v3.12.4/autotest/gcore/data/byte.tif",
    )
    .unwrap();
    let raster = info.raster.unwrap();
    assert_eq!((raster.width, raster.height, raster.bands), (20, 20, 1));
}

#[test]
fn looks_inside_a_zip_file() {
    gdal_src::load();
    write_a_place("KML", "/vsizip//vsimem/places.kmz/doc.kml");

    let info = dataset::read("/vsimem/places.kmz").unwrap();
    assert_eq!(info.layers[0].name, "places");
    assert_eq!(info.layers[0].features, 1);
}

#[test]
fn reads_every_compression() {
    gdal_src::load();
    let size = (64, 64);
    let pixels: Vec<u8> = (0..size.0 * size.1).map(|i| (i % 251) as u8).collect();
    let mut picture = DriverManager::get_driver_by_name("MEM")
        .unwrap()
        .create_with_band_type::<u8, _>("", size.0, size.1, 3)
        .unwrap();
    picture
        .set_geo_transform(&[-77.0, 0.01, 0.0, 40.0, 0.0, -0.01])
        .unwrap();
    for band in 1..=3 {
        picture
            .rasterband(band)
            .unwrap()
            .write((0, 0), size, &mut Buffer::new(size, pixels.clone()))
            .unwrap();
    }

    for (driver, file, options) in [
        ("GTiff", "deflate.tif", vec!["COMPRESS=DEFLATE"]),
        ("GTiff", "lerc.tif", vec!["COMPRESS=LERC_ZSTD"]),
        (
            "GTiff",
            "webp.tif",
            vec!["COMPRESS=WEBP", "WEBP_LOSSLESS=YES"],
        ),
        ("GTiff", "zstd.tif", vec!["COMPRESS=ZSTD"]),
        (
            "JP2OpenJPEG",
            "picture.jp2",
            vec!["QUALITY=100", "REVERSIBLE=YES"],
        ),
        ("Zarr", "blosc.zarr", vec!["COMPRESS=BLOSC"]),
    ] {
        let path = format!("/vsimem/{file}");
        let driver = DriverManager::get_driver_by_name(driver).unwrap();
        let options = options.into_iter().collect();
        picture
            .create_copy(&driver, &path, &options)
            .unwrap()
            .close()
            .unwrap();
        let copy = Dataset::open(&path).unwrap();
        let band = copy.rasterband(1).unwrap();
        let read = band.read_as::<u8>((0, 0), size, size, None).unwrap();
        assert!(read.data() == pixels, "{file} has other pixels");
    }
}

#[test]
fn reads_text_in_other_encodings() {
    // Text from an old shapefile, for example. Each system has its own way to convert it.
    let tokyo = unsafe {
        CStr::from_ptr(gdal_sys::CPLRecode(
            c"\x93\x8c\x8b\x9e".as_ptr(),
            c"CP932".as_ptr(),
            c"UTF-8".as_ptr(),
        ))
    };
    assert_eq!(tokyo.to_str(), Ok("東京"));
}

#[test]
fn explains_a_file_it_cannot_open() {
    let error = dataset::read("Cargo.toml").unwrap_err().to_string();
    assert!(error.contains("not recognized"), "{error}");
}

#[test]
fn finds_the_tables_inside_the_app() {
    gdal_src::load();
    let path = unsafe {
        CStr::from_ptr(gdal_sys::CPLFindFile(
            c"gdal".as_ptr(),
            c"grib2_table_4_5.csv".as_ptr(),
        ))
    };
    assert_eq!(path.to_str(), Ok("/vsimem/gdal-data/grib2_table_4_5.csv"));
}

#[test]
fn ignores_another_gdal_on_the_computer() {
    // An old database and a plugin that would both fail.
    let other = Path::new(env!("CARGO_TARGET_TMPDIR")).join("another-gdal");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("proj.db"), "").unwrap();
    std::fs::write(other.join(format!("gdal_other.{DLL_EXTENSION}")), "").unwrap();

    // GDAL reads these settings when a program starts, so run the first test again as a program of its own.
    let run = Command::new(std::env::current_exe().unwrap())
        .args(["reads_a_raster", "--nocapture"])
        .env("PROJ_DATA", &other)
        .env("GDAL_DRIVER_PATH", &other)
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&run.stderr);
    assert!(
        run.status.success() && !errors.contains("ERROR"),
        "{errors}"
    );
}

#[test]
fn has_the_formats_the_readme_promises() {
    let formats = dataset::gdal_info().formats.join("\n");
    for format in [
        "GeoTIFF",
        "GeoPackage",
        "GeoJSON",
        "Shapefile",
        "FlatGeobuf",
        "OpenFileGDB",
        "(KML)",
        "GPX",
        "MBTiles",
        "ProtoMap Tiles",
        "JPEG-2000",
        "OpenStreetMap",
        "Zarr",
        ".csv",
        ".grb",
        "spreadsheet",
    ] {
        assert!(
            formats.contains(format),
            "{format} is missing from:\n{formats}"
        );
    }
}

fn write_a_place(driver: &str, path: &str) {
    let driver = DriverManager::get_driver_by_name(driver).unwrap();
    let mut file = driver.create_vector_only(path).unwrap();
    let mut layer = file
        .create_layer(LayerOptions {
            name: "places",
            srs: Some(&SpatialRef::from_epsg(4326).unwrap()),
            ty: OGRwkbGeometryType::wkbPoint,
            ..Default::default()
        })
        .unwrap();
    layer
        .create_feature(Geometry::from_wkt("POINT (-76.6 39.3)").unwrap())
        .unwrap();
    file.close().unwrap();
}
