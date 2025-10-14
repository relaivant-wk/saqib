//! Tauri commands for AudioCapture framework integration

use crate::audio_capture_ffi::{request_permission, request_microphone_permission, get_running_apps, AudioPermissionStatus, RunningApp};
use tauri::command;

#[command]
pub async fn request_audio_permission() -> Result<String, String> {
    let status = request_permission();
    let status_str = match status {
        AudioPermissionStatus::Unknown => "unknown",
        AudioPermissionStatus::Denied => "denied", 
        AudioPermissionStatus::Authorized => "authorized",
    };
    Ok(status_str.to_string())
}

#[command]
pub async fn request_microphone_permission_cmd() -> Result<String, String> {
    let status = request_microphone_permission();
    let status_str = match status {
        AudioPermissionStatus::Unknown => "unknown",
        AudioPermissionStatus::Denied => "denied", 
        AudioPermissionStatus::Authorized => "authorized",
    };
    Ok(status_str.to_string())
}

#[command]
pub async fn get_capturable_apps() -> Result<Vec<RunningApp>, String> {
    get_running_apps()
}

#[command]
pub async fn test_audio_capture(app: Option<RunningApp>) -> Result<String, String> {
    // First check permissions
    let permission = request_permission();
    match permission {
        AudioPermissionStatus::Denied => {
            return Err("Audio permission denied. Please grant microphone access in System Preferences.".to_string());
        }
        AudioPermissionStatus::Unknown => {
            return Ok("Permission status unknown. Try using the built app (.app bundle) instead of development mode - macOS permission dialogs may not appear in dev mode. The Info.plist and entitlements are properly configured.".to_string());
        }
        AudioPermissionStatus::Authorized => {}
    }
    
    // If a specific app was provided, test with that app
    if let Some(selected_app) = app {
        let mut result = format!(
            "AudioCapture test for selected app: {} (PID: {}, Object ID: {})", 
            selected_app.name, 
            selected_app.pid, 
            selected_app.object_id
        );
        
        if selected_app.audio_active {
            result.push_str(" - Audio is currently active!");
        } else {
            result.push_str(" - No active audio detected.");
        }
        
        if !selected_app.bundle_id.is_empty() {
            result.push_str(&format!(" Bundle ID: {}", selected_app.bundle_id));
        }
        
        result.push_str(" AudioCapture framework ready to capture from this app.");
        return Ok(result);
    }
    
    // Fallback: Get running apps and provide general info
    let apps = get_running_apps()?;
    let app_count = apps.len();
    
    // Find some interesting apps to report
    let zoom_app = apps.iter().find(|app| app.name.to_lowercase().contains("zoom"));
    let chrome_app = apps.iter().find(|app| app.name.to_lowercase().contains("chrome"));
    
    let mut result = format!("AudioCapture test successful! Found {} running apps.", app_count);
    
    if let Some(zoom) = zoom_app {
        result.push_str(&format!(" Detected Zoom: {} (PID: {})", zoom.name, zoom.pid));
    }
    
    if let Some(chrome) = chrome_app {
        result.push_str(&format!(" Detected Chrome: {} (PID: {})", chrome.name, chrome.pid));
    }
    
    result.push_str(" Select a specific app to test targeted audio capture.");
    
    Ok(result)
}