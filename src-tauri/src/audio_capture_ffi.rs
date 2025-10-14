//! FFI bindings for AudioCapture framework
//! Provides native macOS audio capture without BlackHole

#[cfg(target_os = "macos")]
use std::ffi::{CStr, CString};
#[cfg(target_os = "macos")]
use std::os::raw::{c_char, c_int, c_void};
#[cfg(target_os = "macos")]
use serde::{Deserialize, Serialize};
use cpal;
use cpal::traits::{HostTrait, DeviceTrait, StreamTrait};

// FFI declarations matching AudioCaptureFFI.h
#[cfg(target_os = "macos")]
extern "C" {
    /// Request audio recording permission
    /// Returns 0 = Unknown, 1 = Denied, 2 = Authorized
    fn request_audio_permission() -> c_int;
    
    /// Activate a ProcessTap for a given PID and AudioObjectID
    fn create_process_tap(pid: i32, object_id: u32, mute: bool) -> *mut c_void;
    
    /// Start capturing on a ProcessTap instance
    fn start_capturing(tap_ptr: *mut c_void);
    
    /// Invalidate and free ProcessTap instance
    fn invalidate_process_tap(tap_ptr: *mut c_void);
    
    /// List running apps as JSON string
    fn list_running_apps() -> *const c_char;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningApp {
    pub name: String,
    #[serde(rename = "bundleIdentifier")]
    pub bundle_id: String,
    pub pid: i32,
    #[serde(rename = "audioActive")]
    pub audio_active: bool,
    #[serde(rename = "objectID")]
    pub object_id: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum AudioPermissionStatus {
    Unknown = 0,
    Denied = 1,
    Authorized = 2,
}

impl From<c_int> for AudioPermissionStatus {
    fn from(value: c_int) -> Self {
        match value {
            1 => AudioPermissionStatus::Denied,
            2 => AudioPermissionStatus::Authorized,
            _ => AudioPermissionStatus::Unknown,
        }
    }
}

pub struct ProcessTap {
    #[cfg(target_os = "macos")]
    ptr: *mut c_void,
    #[cfg(not(target_os = "macos"))]
    _phantom: std::marker::PhantomData<()>,
}

impl ProcessTap {
    /// Create a new ProcessTap for capturing audio from a specific process
    #[cfg(target_os = "macos")]
    pub fn new(pid: i32, object_id: u32, mute: bool) -> Option<Self> {
        unsafe {
            let ptr = create_process_tap(pid, object_id, mute);
            if ptr.is_null() {
                None
            } else {
                Some(ProcessTap { ptr })
            }
        }
    }
    
    #[cfg(not(target_os = "macos"))]
    pub fn new(_pid: i32, _object_id: u32, _mute: bool) -> Option<Self> {
        None // Not supported on non-macOS
    }
    
    /// Start capturing audio
    #[cfg(target_os = "macos")]
    pub fn start_capturing(&self) {
        unsafe {
            start_capturing(self.ptr);
        }
    }
    
    #[cfg(not(target_os = "macos"))]
    pub fn start_capturing(&self) {
        // No-op on non-macOS
    }
}

impl Drop for ProcessTap {
    #[cfg(target_os = "macos")]
    fn drop(&mut self) {
        unsafe {
            invalidate_process_tap(self.ptr);
        }
    }
    
    #[cfg(not(target_os = "macos"))]
    fn drop(&mut self) {
        // No-op on non-macOS
    }
}

/// Request audio recording permission from the user
pub fn request_permission() -> AudioPermissionStatus {
    #[cfg(target_os = "macos")]
    {
        let status_code = unsafe { request_audio_permission() };
        let status = AudioPermissionStatus::from(status_code);
        eprintln!("AudioCapture permission status: {:?} (raw: {})", status, status_code);
        
        // If status is Unknown, it might mean we need to trigger the permission dialog
        // by attempting to use the microphone. The framework might need an actual
        // microphone access attempt to prompt the user.
        if status_code == 0 {
            eprintln!("Permission status is Unknown. This is normal if permission hasn't been requested yet.");
            eprintln!("On macOS, permission may need to be requested through actual microphone usage.");
        }
        
        status
    }
    #[cfg(not(target_os = "macos"))]
    {
        AudioPermissionStatus::Unknown
    }
}

/// Actively request microphone permission by attempting to access microphone
/// This should trigger the system permission dialog if not already granted
pub fn request_microphone_permission() -> AudioPermissionStatus {
    #[cfg(target_os = "macos")]
    {
        eprintln!("Attempting to trigger microphone permission dialog...");
        
        // Try to access the microphone using cpal to trigger the permission dialog
        match cpal::default_host().default_input_device() {
            Some(device) => {
                eprintln!("Found input device: {:?}", device.name().unwrap_or_default());
                
                // Try to get the default input config - this should trigger permission dialog
                match device.default_input_config() {
                    Ok(config) => {
                        eprintln!("Got input config: {:?}", config);
                        
                        // Try to build an input stream - this definitely should trigger permission
                        let stream_result = device.build_input_stream(
                            &config.into(),
                            move |_data: &[f32], _: &cpal::InputCallbackInfo| {
                                // Don't actually do anything with the audio data
                            },
                            move |err| {
                                eprintln!("Input stream error: {}", err);
                            },
                            None,
                        );
                        
                        match stream_result {
                            Ok(stream) => {
                                eprintln!("Successfully created input stream");
                                // Try to play the stream briefly to trigger permission
                                if let Err(e) = stream.play() {
                                    eprintln!("Failed to start input stream: {}", e);
                                }
                                // Let it run briefly
                                std::thread::sleep(std::time::Duration::from_millis(100));
                                drop(stream);
                            }
                            Err(e) => {
                                eprintln!("Failed to create input stream: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to get input config: {}", e);
                    }
                }
            }
            None => {
                eprintln!("No input device found");
            }
        }
        
        // After attempting to access microphone, check permission status
        let status = request_permission();
        eprintln!("Permission status after microphone access attempt: {:?}", status);
        status
    }
    #[cfg(not(target_os = "macos"))]
    {
        AudioPermissionStatus::Unknown
    }
}

/// Get list of running applications that can be captured
pub fn get_running_apps() -> Result<Vec<RunningApp>, String> {
    #[cfg(target_os = "macos")]
    {
        unsafe {
            let json_ptr = list_running_apps();
            if json_ptr.is_null() {
                return Err("Failed to get running apps".to_string());
            }
            
            let c_str = CStr::from_ptr(json_ptr);
            let json_str = c_str.to_str().map_err(|e| format!("Invalid UTF-8: {}", e))?;
            
            // Debug: Log the JSON string to see what we're getting
            eprintln!("AudioCapture JSON response: {}", json_str);
            
            let apps: Vec<RunningApp> = serde_json::from_str(json_str)
                .map_err(|e| format!("Failed to parse JSON: {} | JSON was: {}", e, json_str))?;
            
            // Free the string returned by the framework
            libc::free(json_ptr as *mut c_void);
            
            Ok(apps)
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("AudioCapture framework only available on macOS".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_permission_request() {
        let status = request_permission();
        println!("Audio permission status: {:?}", status);
    }
    
    #[test]
    fn test_get_running_apps() {
        match get_running_apps() {
            Ok(apps) => {
                println!("Found {} running apps", apps.len());
                for app in apps.iter().take(5) {
                    println!("  {} ({}): {}", app.name, app.bundle_id, app.pid);
                }
            }
            Err(e) => println!("Error getting apps: {}", e),
        }
    }
}