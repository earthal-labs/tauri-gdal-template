//! GDAL, compiled into the app. `build.rs` does the work. Call [`load`] before anything else in GDAL.

// These bring in the libraries that GDAL calls.
#[cfg(not(target_os = "macos"))]
use curl_sys as _;
use libsqlite3_sys as _;
use link_cplusplus as _;
use proj_sys as _;
use zstd_sys as _;

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr::null;
use std::sync::Once;

use include_dir::{Dir, include_dir};

/// What GDAL looks up while it works, such as names and units for weather files (GRIB).
static TABLES: Dir = include_dir!("$GDAL_TABLES");

unsafe extern "C" {
    fn CPLSetConfigOption(key: *const c_char, value: *const c_char);
    fn OSRSetPROJSearchPaths(folders: *const *const c_char);
    fn VSIFCloseL(file: *mut c_void) -> c_int;
    fn VSIFileFromMemBuffer(
        path: *const c_char,
        contents: *mut u8,
        length: u64,
        own: c_int,
    ) -> *mut c_void;
}

/// Makes GDAL work the same on every computer, also next to another GDAL. Call it before GDAL opens a file.
pub fn load() {
    static ONCE: Once = Once::new();
    ONCE.call_once(prepare);
}

fn prepare() {
    // `/vsimem/` is a folder that GDAL keeps in memory.
    for table in TABLES.files() {
        let path = CString::new(format!("/vsimem/gdal-data/{}", table.path().display())).unwrap();
        let contents = table.contents();
        unsafe {
            VSIFCloseL(VSIFileFromMemBuffer(
                path.as_ptr(),
                contents.as_ptr().cast_mut(), // GDAL only reads them
                contents.len() as u64,
                0,
            ))
        };
    }
    set(c"GDAL_DATA", c"/vsimem/gdal-data");

    // Leave the plugins of another GDAL alone.
    set(c"GDAL_DRIVER_PATH", c"disable");

    // PROJ prefers a coordinate system database that it finds on the computer, and fails when that one is older.
    // It uses the one inside the app when the only folder it may search has none.
    unsafe { OSRSetPROJSearchPaths([c"/vsimem/gdal-data".as_ptr(), null()].as_ptr()) };

    // Every Linux keeps the certificates for web addresses in a place of its own.
    #[cfg(target_os = "linux")]
    if let Some(file) = openssl_probe::probe().cert_file {
        set(
            c"CURL_CA_BUNDLE",
            &CString::new(file.into_os_string().into_encoded_bytes()).unwrap(),
        );
    }
}

fn set(key: &CStr, value: &CStr) {
    unsafe { CPLSetConfigOption(key.as_ptr(), value.as_ptr()) };
}
