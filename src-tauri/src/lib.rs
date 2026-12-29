mod dataset;
mod gdal_data;

use std::path::PathBuf;

use gdal::errors::GdalError;

/// The page calls this with `invoke("gdal_info")`.
#[tauri::command]
fn gdal_info() -> dataset::GdalInfo {
    dataset::gdal_info()
}

/// `async` keeps the window responsive while GDAL reads a large file.
#[tauri::command(async)]
fn open_dataset(path: PathBuf) -> Result<dataset::DatasetInfo, String> {
    dataset::read(&path).map_err(|error| match error {
        // Show GDAL's own explanation, without the name of the function that failed.
        GdalError::NullPointer { msg, .. } if !msg.is_empty() => msg,
        other => other.to_string(),
    })
}

pub fn run() {
    gdal_data::load().expect("GDAL could not load its tables");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![gdal_info, open_dataset])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
