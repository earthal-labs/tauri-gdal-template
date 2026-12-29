use std::env;

fn main() {
    // Where the compiled GDAL keeps its lookup tables, for src/gdal_data.rs.
    let gdal = env::var("DEP_GDAL_SRC_ROOT").expect("gdal-src sets this when it compiles GDAL");
    println!("cargo:rustc-env=GDAL_TABLES={gdal}/share/gdal");

    // On Linux the web view brings its own SQLite. Keep the copy inside GDAL private so the two don't mix.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,--exclude-libs,ALL");
    }

    tauri_build::build()
}
