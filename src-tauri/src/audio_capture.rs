//! Audio Capture System - Simplified without whisper/transcription
//! Basic AudioCapture framework integration only

use std::sync::Mutex;
use tauri::{AppHandle, Manager};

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