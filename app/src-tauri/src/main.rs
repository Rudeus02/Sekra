// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clip;
mod commands;
mod host;
mod integration;
mod paths;

fn main() {
    // Browsers start this same executable as the native-messaging host for the
    // extension. In that mode it talks JSON over stdin/stdout and opens no window.
    if host::is_native_messaging_launch() {
        host::run();
        return;
    }

    // Keep browser integration pointing at this executable if it moved (updates, AppImage).
    integration::refresh_if_installed();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::create_vault,
            commands::unlock,
            commands::lock,
            commands::list,
            commands::get_secret,
            commands::save_entry,
            commands::delete_entry,
            commands::restore_entry,
            commands::set_favorite,
            commands::copy_field,
            commands::copy_text,
            commands::generate,
            commands::estimate,
            commands::update_settings,
            commands::change_master,
            commands::export_backup,
            commands::import_backup,
            commands::delete_vault,
            commands::browsers,
            commands::connect_browsers,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sekra");
}
