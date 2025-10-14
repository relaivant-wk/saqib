


// Import modules
mod audio_capture;
mod audio_capture_ffi;
mod audio_capture_commands;

use audio_capture::*;
use audio_capture_commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            // Audio capture and permission commands
            request_audio_permission,
            request_microphone_permission_cmd,
            get_capturable_apps,
            test_audio_capture
        ])
        .setup(|app| {
            // Initialize audio capture system
            audio_capture::init_audio_capture(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
