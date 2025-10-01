// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// Import modules
mod ai;
mod audio_capture;
mod commands;
mod states;
mod window_mgr;
mod window_monitor;

use commands::*;
use states::{AppState, ManagedAppState};
use window_mgr::*;
use audio_capture::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .manage(ManagedAppState::new(AppState::new()))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            configure_demo,
            start_demo,
            get_demo_configuration,
            validate_demo_config,
            new_demo_configuration,
            get_demo_state,
            start_pre_meeting_demo,
            start_meeting_demo,
            end_meeting_demo,
            show_review_demo,
            reset_demo,
            update_transcription_demo,
            capture_screenshot_demo,
            get_meeting_data,
            get_customer_data,
            get_transcription_data,
            get_screenshots,
            force_demo_state,
            initialize_ai_models,
            check_ai_models,
            analyze_prospect,
            analyze_company,
            find_success_stories,
            generate_pricing,
            run_complete_analysis,
            open_compact_window,
            restore_main_window,
            update_compact_window_title,
            open_transcript_window,
            open_recommendation_window,
            open_analytics_window,
            open_sentiment_window,
            save_demo_settings,
            load_demo_settings,
            check_demo_settings_exists,
            start_window_monitoring,
            stop_window_monitoring,
            get_focused_window,
            transition_to_meeting_window,
            start_audio_recording,
            stop_audio_recording,
            get_transcript,
            clear_transcript,
            test_model_loading,
            list_audio_devices
        ])
        .setup(|app| {
            // Initialize audio capture system
            audio_capture::init_audio_capture(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
