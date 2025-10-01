// Window monitoring for Zoom detection and meeting state transitions
use crate::states::{DemoConfiguration, DemoState};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Serialize, Clone)]
pub struct WindowInfo {
    pub title: String,
    pub app_name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_fullscreen: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Clone)]
pub struct WindowEvent {
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub window: WindowInfo,
}

// Static storage for monitoring state
static MONITOR_HANDLE: Mutex<Option<Arc<Mutex<bool>>>> = Mutex::new(None);

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use core_foundation::array::CFArray;
    use core_foundation::base::TCFType;
    use core_foundation::base::{CFGetTypeID, ItemRef};
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::number::CFNumber;
    use core_foundation::string::CFString;
    use core_graphics::window::{
        kCGNullWindowID, kCGWindowListOptionOnScreenOnly, CGWindowListCopyWindowInfo,
    };
    use serde_json::json;
    use std::thread;
    use std::time::Duration;

    pub fn start_window_monitor(app_handle: AppHandle) {
        println!("🔍 Starting macOS window monitor for Zoom detection");

        // Create a shared stop flag
        let stop_flag = Arc::new(Mutex::new(false));

        // Store the stop flag globally
        {
            let mut handle = MONITOR_HANDLE.lock().unwrap();
            *handle = Some(stop_flag.clone());
        }

        // Spawn monitoring thread
        let app_handle_clone = app_handle.clone();
        thread::spawn(move || {
            let mut last_focused_app: Option<String> = None;

            loop {
                // Check stop flag
                {
                    let should_stop = *stop_flag.lock().unwrap();
                    if should_stop {
                        println!("🛑 Window monitor stopped");
                        break;
                    }
                }

                // Get current focused window
                if let Some(window_info) = get_focused_window_info() {
                    let current_app = &window_info.app_name;

                    // Skip monitoring our own app to prevent interference
                    if current_app.contains("rel-demo") || current_app.contains("rel_demo") {
                        thread::sleep(Duration::from_millis(2000)); // Shorter sleep for our own app
                        continue;
                    }

                    // Check if focus changed
                    if last_focused_app.as_ref() != Some(current_app) {
                        println!(
                            "🪟 Focus changed to: {} - {}",
                            current_app, window_info.title
                        );

                        // Emit window change event
                        let _ = app_handle_clone.emit("window-focus-changed", &window_info);

                        last_focused_app = Some(current_app.clone());
                    }
                    
                    // Always check meeting transition regardless of focus changes
                    check_meeting_transition(&app_handle_clone);
                } else {
                    // No focused window detected, still check meeting state
                    check_meeting_transition(&app_handle_clone);
                }

                // Dynamic polling interval based on app state
                let poll_interval = if let Some(state) = app_handle_clone.try_state::<crate::states::ManagedAppState>() {
                    if let Ok(app_state) = state.try_lock() {
                        match app_state.current_state {
                            crate::states::DemoState::InMeeting => {
                                1000 // 1 second for responsive in-meeting monitoring
                            }
                            crate::states::DemoState::PreMeeting => {
                                5000 // 5 seconds for pre-meeting state to reduce interference
                            }
                            _ => {
                                5000 // Default 5 seconds for other states
                            }
                        }
                    } else {
                        5000 // Default if can't get state
                    }
                } else {
                    5000 // Default if no state available
                };

                thread::sleep(Duration::from_millis(poll_interval));
            }
        });
    }

    pub fn stop_window_monitor() {
        if let Some(stop_flag) = MONITOR_HANDLE.lock().unwrap().as_ref() {
            let mut should_stop = stop_flag.lock().unwrap();
            *should_stop = true;
        }
    }

    fn is_zoom_app(app_name: &str) -> bool {
        app_name.to_lowercase().contains("zoom") || app_name == "zoom.us" || app_name == "Zoom"
    }

    fn is_zoom_running() -> bool {
        unsafe {
            let window_list =
                CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID);

            if window_list.is_null() {
                return false;
            }

            let array: CFArray<core_foundation::base::CFType> =
                CFArray::wrap_under_create_rule(window_list);

            // Check all windows to see if any belong to Zoom
            for i in 0..array.len() {
                if let Some(cf_type) = array.get(i) {
                    let dict: CFDictionary<CFString, core_foundation::base::CFType> =
                        CFDictionary::wrap_under_get_rule(cf_type.as_CFTypeRef() as _);

                    let owner_key = CFString::new("kCGWindowOwnerName");
                    if let Some(val) = dict.find(&owner_key) {
                        let tref = val.as_CFTypeRef();
                        if CFGetTypeID(tref) == CFString::type_id() {
                            let app_name = CFString::wrap_under_get_rule(tref as _).to_string();
                            if is_zoom_app(&app_name) {
                                println!("🔍 Found Zoom app: '{}'", app_name);
                                return true;
                            }
                        }
                    }
                }
            }
        }
        false
    }

    fn check_meeting_transition(app_handle: &AppHandle) {
        // Check current app state and meeting time
        if let Some(state) = app_handle.try_state::<crate::states::ManagedAppState>() {
            if let Ok(app_state) = state.try_lock() {
                // Only proceed if we're in PreMeeting state
                if matches!(app_state.current_state, DemoState::PreMeeting) {
                    let meeting_time_arrived = should_start_meeting(&app_state.demo_config);
                    let zoom_running = is_zoom_running();
                    
                    // Get currently focused window
                    let zoom_focused = if let Some(window_info) = get_focused_window_info() {
                        is_zoom_app(&window_info.app_name)
                    } else {
                        false
                    };

                    // Drop the state lock before emitting events
                    drop(app_state);

                    if meeting_time_arrived {
                        if zoom_focused {
                            // Zoom is focused - transition to in-meeting window
                            println!("⏰ Meeting time arrived and Zoom focused - transitioning to in-meeting window");
                            
                            // Close compact window and create new in-meeting window (async)
                            let app_handle_clone = app_handle.clone();
                            tauri::async_runtime::spawn(async move {
                                if let Err(e) = crate::window_mgr::transition_to_meeting_window(app_handle_clone.clone()).await {
                                    println!("❌ Failed to transition to meeting window: {}", e);
                                    // Fallback to just emitting the event
                                    let _ = app_handle_clone.emit(
                                        "meeting-auto-start",
                                        json!({
                                            "reason": "zoom_focused_and_time_arrived",
                                            "state": "in_meeting",
                                            "timestamp": Utc::now().to_rfc3339()
                                        }),
                                    );
                                } else {
                                    println!("✅ Successfully transitioned to in-meeting window with auto-start");
                                }
                            });
                        } else if zoom_running {
                            // Zoom is running but not focused - show waiting state
                            println!("⏰ Meeting time arrived, Zoom running but not focused - showing waiting state");
                            let _ = app_handle.emit(
                                "meeting-waiting",
                                json!({
                                    "reason": "zoom_running_waiting_for_focus",
                                    "state": "waiting_for_meeting",
                                    "message": "Waiting on meeting to start",
                                    "timestamp": Utc::now().to_rfc3339()
                                }),
                            );
                        } else {
                            // Zoom is not running - show start meeting warning
                            println!("⚠️ Meeting time arrived but Zoom not running - showing start meeting warning");
                            let _ = app_handle.emit(
                                "meeting-start-warning",
                                json!({
                                    "reason": "meeting_time_arrived_no_zoom",
                                    "state": "pre_meeting_warning",
                                    "message": "Start meeting!",
                                    "warning": true,
                                    "timestamp": Utc::now().to_rfc3339()
                                }),
                            );
                        }
                    }
                }
            }
        }
    }

    fn should_start_meeting(demo_config: &DemoConfiguration) -> bool {
        use std::fs;
        use chrono::{DateTime, Duration, Utc};

        // Check if meeting is configured
        if demo_config.meeting_start_minutes == 0 {
            return false;
        }

        // Try to read the saved_at time from the demo config file
        let config_time = match fs::read_to_string("demo-data/demo-configs.json") {
            Ok(contents) => {
                match serde_json::from_str::<serde_json::Value>(&contents) {
                    Ok(json) => {
                        if let Some(saved_at_str) = json.get("saved_at").and_then(|v| v.as_str()) {
                            match DateTime::parse_from_rfc3339(saved_at_str) {
                                Ok(parsed_time) => Some(parsed_time.with_timezone(&Utc)),
                                Err(e) => {
                                    println!("⚠️ Failed to parse saved_at time: {}", e);
                                    None
                                }
                            }
                        } else {
                            println!("⚠️ No saved_at field found in demo config");
                            None
                        }
                    }
                    Err(e) => {
                        println!("⚠️ Failed to parse demo config JSON: {}", e);
                        None
                    }
                }
            }
            Err(e) => {
                println!("⚠️ Failed to read demo config file: {}", e);
                None
            }
        };

        // If we can't determine the config time, don't start meeting automatically
        let config_time = match config_time {
            Some(time) => time,
            None => {
                println!("⚠️ Cannot determine demo configuration time, meeting time check failed");
                return false;
            }
        };

        // Calculate the meeting start time
        let meeting_start_time = config_time + Duration::minutes(demo_config.meeting_start_minutes as i64);
        let now = Utc::now();

        let should_start = now >= meeting_start_time;
        
        if should_start {
            println!(
                "⏰ Meeting time reached! Config: {}, Meeting start: {}, Now: {}",
                config_time.format("%H:%M:%S"),
                meeting_start_time.format("%H:%M:%S"),
                now.format("%H:%M:%S")
            );
        } else {
            println!(
                "⏰ Meeting time check: Config: {}, Meeting start: {}, Now: {}, {} minutes remaining",
                config_time.format("%H:%M:%S"),
                meeting_start_time.format("%H:%M:%S"),
                now.format("%H:%M:%S"),
                (meeting_start_time - now).num_minutes()
            );
        }

        should_start
    }

    pub fn get_focused_window_info() -> Option<WindowInfo> {
        unsafe {
            let window_list =
                CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID);

            if window_list.is_null() {
                return None;
            }

            let array: CFArray<core_foundation::base::CFType> =
                CFArray::wrap_under_create_rule(window_list);

            // Find the frontmost (focused) window
            for i in 0..array.len() {
                let cf_type = array.get(i)?;
                let dict: CFDictionary<CFString, core_foundation::base::CFType> =
                    CFDictionary::wrap_under_get_rule(cf_type.as_CFTypeRef() as _);

                // Check if this is a normal window (layer 0)
                let layer_key = CFString::new("kCGWindowLayer");
                if let Some(val) = dict.find(&layer_key) {
                    let tref = val.as_CFTypeRef();
                    if CFGetTypeID(tref) == CFNumber::type_id() {
                        let num = CFNumber::wrap_under_get_rule(tref as _);
                        if let Some(layer) = num.to_i64() {
                            if layer != 0 {
                                continue;
                            } // Skip non-normal windows
                        }
                    }
                }

                // Extract window information
                let owner_key = CFString::new("kCGWindowOwnerName");
                let title_key = CFString::new("kCGWindowName");
                let bounds_key = CFString::new("kCGWindowBounds");

                let app_name = dict
                    .find(&owner_key)
                    .and_then(|v: ItemRef<'_, core_foundation::base::CFType>| {
                        let tref = v.as_CFTypeRef();
                        if CFGetTypeID(tref) == CFString::type_id() {
                            Some(CFString::wrap_under_get_rule(tref as _))
                        } else {
                            None
                        }
                    })
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                let title = dict
                    .find(&title_key)
                    .and_then(|v: ItemRef<'_, core_foundation::base::CFType>| {
                        let tref = v.as_CFTypeRef();
                        if CFGetTypeID(tref) == CFString::type_id() {
                            Some(CFString::wrap_under_get_rule(tref as _))
                        } else {
                            None
                        }
                    })
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                let bounds = dict.find(&bounds_key).and_then(
                    |v: ItemRef<'_, core_foundation::base::CFType>| {
                        let tref = v.as_CFTypeRef();
                        if CFGetTypeID(tref)
                            == CFDictionary::<CFString, core_foundation::base::CFType>::type_id()
                        {
                            Some(CFDictionary::wrap_under_get_rule(tref as _))
                        } else {
                            None
                        }
                    },
                )?;

                let x = extract_number_from_bounds(&bounds, "X")? as i32;
                let y = extract_number_from_bounds(&bounds, "Y")? as i32;
                let width = extract_number_from_bounds(&bounds, "Width")? as i32;
                let height = extract_number_from_bounds(&bounds, "Height")? as i32;

                // Simple fullscreen detection
                let is_fullscreen = width > 1000 && height > 700; // Rough heuristic

                // Return the first normal window (which should be the focused one)
                return Some(WindowInfo {
                    title: if title.is_empty() {
                        app_name.clone()
                    } else {
                        format!("{} - {}", app_name, title)
                    },
                    app_name,
                    x,
                    y,
                    width,
                    height,
                    is_fullscreen,
                    timestamp: Utc::now(),
                });
            }
        }
        None
    }

    fn extract_number_from_bounds(
        bounds: &CFDictionary<CFString, core_foundation::base::CFType>,
        key: &str,
    ) -> Option<i64> {
        unsafe {
            bounds
                .find(&CFString::new(key))
                .and_then(|v: ItemRef<'_, core_foundation::base::CFType>| {
                    let tref = v.as_CFTypeRef();
                    if CFGetTypeID(tref) == CFNumber::type_id() {
                        Some(CFNumber::wrap_under_get_rule(tref as _))
                    } else {
                        None
                    }
                })
                .and_then(|n| n.to_i64())
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::*;

    pub fn start_window_monitor(_app_handle: AppHandle) {
        println!("⚠️ Window monitoring not implemented for this platform");
    }

    pub fn stop_window_monitor() {
        println!("⚠️ Window monitoring not implemented for this platform");
    }
}

// Public API
pub use platform::{start_window_monitor, stop_window_monitor};

// Test function to get current focused window
pub fn get_current_focused_window() -> Option<WindowInfo> {
    #[cfg(target_os = "macos")]
    {
        platform::get_focused_window_info()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}
