//! GDAL looks up names, units and codes in small tables, for weather files (GRIB) among others.
//! They travel inside the app, so a file reads the same on every computer.

use gdal::errors::Result;
use include_dir::{Dir, include_dir};

/// `build.rs` sets the path.
static TABLES: Dir = include_dir!("$GDAL_TABLES");

/// Call this once, before the first file is opened.
pub fn load() -> Result<()> {
    // `/vsimem/` is a folder that GDAL keeps in memory.
    for table in TABLES.files() {
        let path = format!("/vsimem/gdal-data/{}", table.path().display());
        gdal::vsi::create_mem_file(path, table.contents().to_vec())?;
    }
    gdal::config::set_config_option("GDAL_DATA", "/vsimem/gdal-data")
}
