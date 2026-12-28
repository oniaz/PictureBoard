#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as P, Submenu};
use tauri::Emitter;
use tauri_plugin_dialog::DialogExt;

// Writes the picture to a temporary file so it can be dragged out of the window.
#[tauri::command]
async fn prepare_drag(request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err("No file data".into());
    };
    let name = match request.headers().get("name").and_then(|v| v.to_str().ok()) {
        Some("preview.png") => "preview.png",
        _ => "PictureBoard.png",
    };
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, data).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn menu(app: &tauri::AppHandle, t: &[String]) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, text: &str, key: &str| MenuItem::with_id(app, id, text, true, Some(key));
    let main = Submenu::with_items(app, "PictureBoard", true, &[
        &P::about(app, None, None)?, &P::separator(app)?, &P::hide(app, None)?, &P::quit(app, None)?,
    ])?;
    let file = Submenu::with_items(app, &t[0], true, &[
        &item("import", &t[3], "CmdOrCtrl+I")?,
        &item("open", &t[4], "CmdOrCtrl+O")?,
        &item("save", &t[5], "CmdOrCtrl+S")?,
        &P::separator(app)?,
        &item("export", &t[6], "CmdOrCtrl+E")?,
        &P::close_window(app, None)?,
    ])?;
    let edit = Submenu::with_items(app, &t[1], true, &[
        &item("undo", &t[7], "CmdOrCtrl+Z")?,
        &item("redo", &t[8], "CmdOrCtrl+Shift+Z")?,
        &P::separator(app)?,
        &P::cut(app, None)?, &P::copy(app, None)?, &P::paste(app, None)?, &P::select_all(app, None)?,
        &P::separator(app)?,
        &item("copy", &t[9], "CmdOrCtrl+Shift+C")?,
        &item("clear", &t[10], "CmdOrCtrl+Shift+K")?,
    ])?;
    let window = Submenu::with_items(app, &t[2], true, &[&P::minimize(app, None)?, &P::fullscreen(app, None)?])?;
    Menu::with_items(app, &[&main, &file, &edit, &window])
}

// Ask where to save, then write the exported picture or project there.
#[tauri::command]
async fn save_file(app: tauri::AppHandle, request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err("No file data".into());
    };
    let name = request
        .headers()
        .get("name")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("PictureBoard");
    let name = percent_encoding::percent_decode_str(name).decode_utf8_lossy().into_owned();
    if let Some(path) = app.dialog().file().set_file_name(name).blocking_save_file() {
        let path = path.into_path().map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// Rebuild the menu bar in the app's language.
#[tauri::command]
fn set_menu(app: tauri::AppHandle, labels: Vec<String>) -> Result<(), String> {
    if labels.len() != 11 {
        return Err("Expected 11 menu labels".into());
    }
    let m = menu(&app, &labels).map_err(|e| e.to_string())?;
    app.set_menu(m).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_drag::init())
        .menu(|app| {
            let english = ["File", "Edit", "Window", "Import Pictures…", "Open Project…", "Save Project…", "Export PNG…", "Undo", "Redo", "Copy Image", "Clear Board…"];
            menu(app, &english.map(String::from))
        })
        .on_menu_event(|app, event| {
            let _ = app.emit("menu", event.id().0.as_str());
        })
        .invoke_handler(tauri::generate_handler![save_file, prepare_drag, set_menu])
        .run(tauri::generate_context!())
        .expect("could not start PictureBoard");
}
