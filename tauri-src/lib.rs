// lib.rs - Main Tauri setup for demo

mod states;
mod commands;

use states::ManagedAppState;
use tauri::{Builder, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    Builder::default()
        .setup(|app| {
            // Initialize global state following Tauri v2 patterns
            app.manage(ManagedAppState::default());
            
            println!("🚀 Demo app initialized with state management");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Demo configuration commands
            commands::configure_demo,
            commands::start_demo,
            commands::get_demo_configuration,
            commands::validate_demo_config,
            commands::new_demo_configuration,
            
            // Demo state management commands
            commands::get_demo_state,
            commands::start_pre_meeting_demo,
            commands::start_meeting_demo,
            commands::end_meeting_demo,
            commands::show_review_demo,
            commands::reset_demo,
            
            // Data access commands
            commands::get_meeting_data,
            commands::get_customer_data,
            commands::get_transcription_data,
            commands::get_screenshots,
            
            // Demo simulation commands
            commands::update_transcription_demo,
            commands::capture_screenshot_demo,
            commands::force_demo_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri demo application");
}