//! What GDAL looks up while it works, such as names and units for weather files (GRIB) and coordinate systems,
//! travels inside the app. A file then reads the same on every computer, also next to another GDAL.

use gdal::config::set_config_option;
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
    set_config_option("GDAL_DATA", "/vsimem/gdal-data")?;

    // Leave the plugins of another GDAL alone.
    set_config_option("GDAL_DRIVER_PATH", "disable")?;

    // PROJ prefers a coordinate system database that it finds on the computer, and fails when that one is older.
    // It uses the one inside the app when the only folder it may search has none.
    let folders = [c"/vsimem/gdal-data".as_ptr(), std::ptr::null()];
    unsafe { gdal_sys::OSRSetPROJSearchPaths(folders.as_ptr()) };
    Ok(())
}
