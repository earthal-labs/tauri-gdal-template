//! Checks the GDAL inside the app: `pnpm test`.

// Included on their own, so the tests don't need any of the window code.
#[path = "../src/dataset.rs"]
mod dataset;
#[path = "../src/gdal_data.rs"]
mod gdal_data;

use std::env::consts::DLL_EXTENSION;
use std::ffi::CStr;
use std::path::Path;
use std::process::Command;

use gdal::DriverManager;
use gdal::spatial_ref::SpatialRef;
use gdal::vector::{Geometry, LayerAccess, LayerOptions, OGRwkbGeometryType};

// Paths under `/vsimem/` are files that GDAL keeps in memory.

#[test]
fn reads_a_raster() {
    gdal_data::load().unwrap();
    let path = Path::new("/vsimem/raster.tif");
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
    let path = Path::new("/vsimem/places.gpkg");
    let driver = DriverManager::get_driver_by_name("GPKG").unwrap();
    let mut package = driver.create_vector_only(path).unwrap();
    let mut layer = package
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
    package.close().unwrap();

    let info = dataset::read(path).unwrap();
    assert!(info.raster.is_none());
    assert_eq!(info.layers.len(), 1);
    assert_eq!(info.layers[0].name, "places");
    assert_eq!(info.layers[0].geometry, "Point");
    assert_eq!(info.layers[0].features, 1);
    assert_eq!(info.layers[0].crs.as_deref(), Some("WGS 84 (EPSG:4326)"));
}

#[test]
fn explains_a_file_it_cannot_open() {
    let error = dataset::read(Path::new("Cargo.toml"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("not recognized"), "{error}");
}

#[test]
fn finds_the_tables_inside_the_app() {
    gdal_data::load().unwrap();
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
        ".csv",
        ".grb",
    ] {
        assert!(
            formats.contains(format),
            "{format} is missing from:\n{formats}"
        );
    }
}
