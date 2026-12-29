//! Everything that talks to GDAL. Add your own functions here.

use std::path::Path;

use gdal::errors::Result;
use gdal::spatial_ref::SpatialRef;
use gdal::vector::{geometry_type_to_name, LayerAccess};
use gdal::{Dataset, DatasetOptions, DriverManager, GdalOpenFlags};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct GdalInfo {
    pub version: String,
    pub formats: Vec<String>,
}

/// A raster has bands, a vector file has layers, and some formats can hold both.
#[derive(Debug, Serialize)]
pub struct DatasetInfo {
    pub format: String,
    pub raster: Option<RasterInfo>,
    pub layers: Vec<LayerInfo>,
}

#[derive(Debug, Serialize)]
pub struct RasterInfo {
    pub width: usize,
    pub height: usize,
    pub bands: usize,
    pub crs: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LayerInfo {
    pub name: String,
    pub geometry: String,
    pub features: u64,
    pub crs: Option<String>,
}

pub fn gdal_info() -> GdalInfo {
    let formats = (0..DriverManager::count())
        .filter_map(|index| DriverManager::get_driver(index).ok())
        .map(|driver| driver.long_name())
        .collect();

    GdalInfo {
        version: gdal::version_info("RELEASE_NAME"),
        formats,
    }
}

pub fn read(path: &Path) -> Result<DatasetInfo> {
    // Asks GDAL to say why when it can't open a file.
    let options = DatasetOptions {
        open_flags: GdalOpenFlags::GDAL_OF_VERBOSE_ERROR,
        ..Default::default()
    };
    let dataset = Dataset::open_ex(path, options)?;

    // GDAL makes up a size for files without bands, so ask for the bands first.
    let bands = dataset.raster_count();
    let raster = (bands > 0).then(|| {
        let (width, height) = dataset.raster_size();
        RasterInfo {
            width,
            height,
            bands,
            crs: dataset.spatial_ref().ok().and_then(describe),
        }
    });

    let layers = dataset
        .layers()
        .map(|layer| LayerInfo {
            name: layer.name(),
            geometry: geometry_type_to_name(layer.defn().geometry_type()),
            features: layer.feature_count(),
            crs: layer.spatial_ref().and_then(describe),
        })
        .collect();

    Ok(DatasetInfo {
        format: dataset.driver().long_name(),
        raster,
        layers,
    })
}

/// A name people know, such as "WGS 84 / UTM zone 18N (EPSG:32618)".
fn describe(crs: SpatialRef) -> Option<String> {
    let name = crs.name()?;
    match (crs.auth_name(), crs.auth_code()) {
        (Some(authority), Ok(code)) => Some(format!("{name} ({authority}:{code})")),
        _ => Some(name),
    }
}
