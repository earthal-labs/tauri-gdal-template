mod dataset;

use gdal::errors::GdalError;

/// The page calls this with `invoke("gdal_info")`.
#[tauri::command]
fn gdal_info() -> dataset::GdalInfo {
    dataset::gdal_info()
}

/// `async` keeps the window responsive while GDAL reads.
#[tauri::command(async)]
fn open_dataset(address: String) -> Result<dataset::DatasetInfo, String> {
    dataset::read(&address).map_err(|error| match error {
        // Show GDAL's own explanation, without the name of the function that failed.
        GdalError::NullPointer { msg, .. } if !msg.is_empty() => msg,
        other => other.to_string(),
    })
}

pub fn run() {
    gdal_src::load();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![gdal_info, open_dataset])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
