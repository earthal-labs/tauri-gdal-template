fn main() {
    // On Linux the web view brings its own SQLite and other libraries. Keep the ones inside GDAL private, so that they
    // don't mix.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,--exclude-libs,ALL");
    }

    tauri_build::build()
}
