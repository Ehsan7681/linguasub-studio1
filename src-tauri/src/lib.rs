use std::fs;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
async fn save_text_file(
    app: tauri::AppHandle,
    default_name: String,
    content: String,
) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog()
        .file()
        .set_file_name(&default_name)
        .save_file(move |file_path| {
            let _ = tx.send(file_path);
        });

    let chosen = rx.recv().map_err(|e| e.to_string())?;
    if let Some(path) = chosen {
        let path_buf = path.into_path().map_err(|e| e.to_string())?;
        let utf8_bom = format!("\u{FEFF}{}", content);
        fs::write(&path_buf, utf8_bom.as_bytes()).map_err(|e| e.to_string())?;
        return Ok(Some(path_buf.to_string_lossy().to_string()));
    }
    Ok(None)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![save_text_file])
        .run(tauri::generate_context!())
        .expect("error while running LinguaSub Studio");
}
