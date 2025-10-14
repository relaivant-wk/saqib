//! Audio Capture System - Simplified without whisper/transcription
//! Basic AudioCapture framework integration only

use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use crate::audio_capture_ffi::list_audio_devices_ffi;

// Global state
static AUDIO_INITIALIZED: Mutex<bool> = Mutex::new(false);

pub fn init_audio_capture(app_handle: AppHandle) {
    let mut initialized = AUDIO_INITIALIZED.lock().unwrap();
    if *initialized {
        return;
    }

    println!("🎤 Simple audio capture system initialized");
    *initialized = true;
    
    // Store the app handle for later use if needed
    app_handle.manage(app_handle.clone());
}

// Tauri command for listing audio devices
#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<String>, String> {
    list_audio_devices_ffi()
        .map_err(|e| format!("Failed to list audio devices: {}", e))
}