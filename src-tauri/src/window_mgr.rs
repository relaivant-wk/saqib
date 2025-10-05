// window_mgr.rs - Window management for demo application

use tauri::{AppHandle, Manager, Emitter};

/// Helper function to get parent window position for sidecar positioning
fn get_parent_window_position(app: &AppHandle) -> (f64, f64) {
    let webview_windows = app.webview_windows();
    
    // Try to get position from in-meeting-compact window first, then compact
    if let Some(window) = webview_windows.get("in-meeting-compact")
        .or_else(|| webview_windows.get("compact")) {
        if let Ok(position) = window.outer_position() {
            return (position.x as f64, position.y as f64);
        }
    }
    
    // Default position if no parent window found
    (100.0, 100.0)
}

/// Open the compact demo window and close the main configuration window
#[tauri::command]
pub fn open_compact_window(app: AppHandle) -> Result<(), String> {
    println!("Opening compact demo window");

    // Create the compact window first
    let compact_window = tauri::WebviewWindowBuilder::new(
        &app,
        "compact",
        tauri::WebviewUrl::App("/compact".into()),
    )
    .title("Demo - Pre-Meeting")
    .inner_size(450.0, 600.0)
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create compact window: {}", e))?;

    // Explicitly focus the new window to ensure it receives mouse events
    // Add small delay to ensure window is fully created
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = compact_window.set_focus() {
        println!("Warning: Failed to focus compact window: {}", e);
    }

    // Bring window to front
    if let Err(e) = compact_window.show() {
        println!("Warning: Failed to show compact window: {}", e);
    }

    // Close the main configuration window
    let webview_windows = app.webview_windows();
    if let Some(main_window) = webview_windows.get("main") {
        println!("Closing main configuration window");
        if let Err(e) = main_window.close() {
            println!("Failed to close main window: {}", e);
            // Don't return error, compact window was created successfully
        }
    } else {
        println!("Main window not found, compact window created successfully");
    }

    Ok(())
}

/// Restore the main configuration window and close compact windows
#[tauri::command]
pub fn restore_main_window(app: AppHandle) -> Result<(), String> {
    println!("Restoring main configuration window");

    // Check if main window already exists
    let webview_windows = app.webview_windows();
    if webview_windows.contains_key("main") {
        println!("Main window already exists, bringing to focus");
        if let Some(main_window) = webview_windows.get("main") {
            main_window
                .set_focus()
                .map_err(|e| format!("Failed to focus main window: {}", e))?;
        }
    } else {
        println!("Creating new main window");
        // Create new main window
        let main_window =
            tauri::WebviewWindowBuilder::new(&app, "main", tauri::WebviewUrl::App("/".into()))
                .title("Demo Configuration")
                .inner_size(1000.0, 800.0)
                .resizable(true)
                .decorations(true)
                .build()
                .map_err(|e| format!("Failed to create main window: {}", e))?;

        // Explicitly focus the new window to ensure it receives mouse events
        // Add small delay to ensure window is fully created
        std::thread::sleep(std::time::Duration::from_millis(100));
        if let Err(e) = main_window.set_focus() {
            println!("Warning: Failed to focus main window: {}", e);
        }

        // Bring window to front
        if let Err(e) = main_window.show() {
            println!("Warning: Failed to show main window: {}", e);
        }
    }

    // Close compact window if it exists
    if let Some(compact_window) = webview_windows.get("compact") {
        println!("Closing compact window");
        if let Err(e) = compact_window.close() {
            println!("Failed to close compact window: {}", e);
        }
    }

    // Close in-meeting compact window if it exists
    if let Some(meeting_window) = webview_windows.get("in-meeting-compact") {
        println!("Closing in-meeting compact window");
        if let Err(e) = meeting_window.close() {
            println!("Failed to close in-meeting compact window: {}", e);
        }
    }

    Ok(())
}

/// Update compact window title based on demo state
#[tauri::command]
pub fn update_compact_window_title(app: AppHandle, title: String) -> Result<(), String> {
    let webview_windows = app.webview_windows();
    if let Some(compact_window) = webview_windows.get("compact") {
        compact_window
            .set_title(&title)
            .map_err(|e| format!("Failed to update window title: {}", e))?;
        println!("Updated compact window title to: {}", title);
    } else {
        return Err("Compact window not found".to_string());
    }
    Ok(())
}

/// Open transcript window
#[tauri::command]
pub fn open_transcript_window(app: AppHandle) -> Result<(), String> {
    println!("Opening transcript window");

    // Get parent window position for sidecar positioning
    let parent_position = get_parent_window_position(&app);

    let transcript_window = tauri::WebviewWindowBuilder::new(
        &app,
        "transcript",
        tauri::WebviewUrl::App("/in-meeting/transcript".into()),
    )
    .title("Meeting Transcript")
    .inner_size(450.0, 600.0)  // Same size as parent
    .position(parent_position.0 + 460.0, parent_position.1)  // Sidecar positioning
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create transcript window: {}", e))?;

    // Focus the new window
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = transcript_window.set_focus() {
        println!("Warning: Failed to focus transcript window: {}", e);
    }

    Ok(())
}

/// Open recommendation window
#[tauri::command]
pub fn open_recommendation_window(app: AppHandle) -> Result<(), String> {
    println!("Opening recommendation window");

    // Get parent window position for sidecar positioning
    let parent_position = get_parent_window_position(&app);

    let recommendation_window = tauri::WebviewWindowBuilder::new(
        &app,
        "recommendation",
        tauri::WebviewUrl::App("/in-meeting/recommendation".into()),
    )
    .title("AI Recommendations")
    .inner_size(450.0, 600.0)  // Same size as parent
    .position(parent_position.0 + 920.0, parent_position.1)  // Sidecar positioning (further right)
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create recommendation window: {}", e))?;

    // Focus the new window
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = recommendation_window.set_focus() {
        println!("Warning: Failed to focus recommendation window: {}", e);
    }

    Ok(())
}

/// Open analytics window
#[tauri::command]
pub fn open_analytics_window(app: AppHandle) -> Result<(), String> {
    println!("Opening analytics window");

    // Get parent window position for sidecar positioning
    let parent_position = get_parent_window_position(&app);

    let analytics_window = tauri::WebviewWindowBuilder::new(
        &app,
        "analytics",
        tauri::WebviewUrl::App("/in-meeting/analytics".into()),
    )
    .title("Meeting Analytics")
    .inner_size(450.0, 600.0)  // Same size as parent
    .position(parent_position.0 - 460.0, parent_position.1)  // Sidecar positioning (to the left)
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create analytics window: {}", e))?;

    // Focus the new window
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = analytics_window.set_focus() {
        println!("Warning: Failed to focus analytics window: {}", e);
    }

    Ok(())
}

/// Open sentiment window
#[tauri::command]
pub fn open_sentiment_window(app: AppHandle) -> Result<(), String> {
    println!("Opening sentiment window");

    // Get parent window position for sidecar positioning
    let parent_position = get_parent_window_position(&app);

    let sentiment_window = tauri::WebviewWindowBuilder::new(
        &app,
        "sentiment",
        tauri::WebviewUrl::App("/in-meeting/sentiment".into()),
    )
    .title("Sentiment Analysis")
    .inner_size(450.0, 600.0)  // Same size as parent
    .position(parent_position.0 - 920.0, parent_position.1)  // Sidecar positioning (further left)
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create sentiment window: {}", e))?;

    // Focus the new window
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = sentiment_window.set_focus() {
        println!("Warning: Failed to focus sentiment window: {}", e);
    }

    Ok(())
}

/// Navigate the existing compact window to the in-meeting page (reusing existing approach)
/// Transition from compact to in-meeting window (following same pattern as open_compact_window)
#[tauri::command]
pub async fn transition_to_meeting_window(app: AppHandle) -> Result<(), String> {
    println!("Transitioning to in-meeting window");

    // Update the app state to InMeeting to prevent further window monitoring events
    if let Some(state) = app.try_state::<crate::states::ManagedAppState>() {
        if let Ok(mut app_state) = state.try_lock() {
            println!("🔄 Updating app state from {:?} to InMeeting", app_state.current_state);
            if let Err(e) = app_state.transition_to(crate::states::DemoState::InMeeting) {
                println!("⚠️ Failed to transition state to InMeeting: {}", e);
            } else {
                println!("✅ Successfully transitioned to InMeeting state");
            }
        }
    }

    // Create the in-meeting window first (following exact pattern of open_compact_window)
    let meeting_window = tauri::WebviewWindowBuilder::new(
        &app,
        "in-meeting-compact",
        tauri::WebviewUrl::App("/in-meeting".into()),
    )
    .title("Demo - In Meeting")
    .inner_size(450.0, 600.0)
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create in-meeting window: {}", e))?;

    // Explicitly focus the new window to ensure it receives mouse events
    // Add small delay to ensure window is fully created
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = meeting_window.set_focus() {
        println!("Warning: Failed to focus in-meeting window: {}", e);
    }

    // Bring window to front
    if let Err(e) = meeting_window.show() {
        println!("Warning: Failed to show in-meeting window: {}", e);
    }

    // Auto-start audio recording when transitioning to meeting
    println!("🎤 Auto-starting audio recording for meeting...");
    match crate::audio_capture::start_audio_recording().await {
        Ok(msg) => {
            println!("✅ Audio recording started: {}", msg);
            let _ = app.emit("audio-recording-started", serde_json::json!({
                "message": msg,
                "auto_started": true,
                "timestamp": chrono::Utc::now().to_rfc3339()
            }));
        }
        Err(e) => {
            println!("⚠️ Failed to auto-start audio recording: {}", e);
            let _ = app.emit("audio-recording-error", serde_json::json!({
                "error": e,
                "auto_start_failed": true,
                "timestamp": chrono::Utc::now().to_rfc3339()
            }));
        }
    }

    // Close the compact window (following exact pattern of open_compact_window)
    let webview_windows = app.webview_windows();
    if let Some(compact_window) = webview_windows.get("compact") {
        println!("Closing compact window");
        if let Err(e) = compact_window.close() {
            println!("Failed to close compact window: {}", e);
            // Don't return error, in-meeting window was created successfully
        }
    } else {
        println!("Compact window not found, in-meeting window created successfully");
    }

    Ok(())
}

/// End meeting and transition to post-meeting state
#[tauri::command]
pub async fn end_meeting_transition(app: AppHandle) -> Result<(), String> {
    println!("Ending meeting and transitioning to post-meeting state");

    // Update demo state to PostMeeting
    if let Err(e) = crate::states::transition_to_post_meeting(&app).await {
        println!("Warning: Failed to update state: {}", e);
    }

    // Stop audio recording if active
    println!("🛑 Stopping audio recording...");
    if let Err(e) = crate::audio_capture::stop_audio_recording().await {
        println!("⚠️ Failed to stop audio recording: {}", e);
    } else {
        println!("✅ Audio recording stopped");
    }

    // Create a new compact window for post-meeting state
    let compact_window = tauri::WebviewWindowBuilder::new(
        &app,
        "compact-post-meeting",
        tauri::WebviewUrl::App("/compact".into()),
    )
    .title("Demo - Post-Meeting")
    .inner_size(450.0, 600.0)
    .resizable(true)
    .decorations(true)
    .always_on_top(true)
    .build()
    .map_err(|e| format!("Failed to create compact window: {}", e))?;

    // Focus the new compact window
    std::thread::sleep(std::time::Duration::from_millis(100));
    if let Err(e) = compact_window.set_focus() {
        println!("Warning: Failed to focus compact window: {}", e);
    }

    if let Err(e) = compact_window.show() {
        println!("Warning: Failed to show compact window: {}", e);
    }

    // Close all meeting-related windows
    let webview_windows = app.webview_windows();
    
    // Close in-meeting window
    if let Some(meeting_window) = webview_windows.get("in-meeting-compact") {
        println!("Closing in-meeting window");
        if let Err(e) = meeting_window.close() {
            println!("Failed to close in-meeting window: {}", e);
        }
    }

    // Close any sidecar windows
    let sidecar_windows = vec!["transcript", "recommendation", "analytics", "sentiment"];
    for window_label in sidecar_windows {
        if let Some(window) = webview_windows.get(window_label) {
            println!("Closing {} window", window_label);
            if let Err(e) = window.close() {
                println!("Failed to close {} window: {}", window_label, e);
            }
        }
    }

    println!("✅ Meeting ended successfully, transitioned to post-meeting state");
    Ok(())
}

/// Resize compact window for expand/collapse functionality
#[tauri::command]
pub fn resize_compact_window(app: AppHandle, width: f64, height: f64) -> Result<(), String> {
    println!("Resizing compact window to {}x{}", width, height);

    let webview_windows = app.webview_windows();
    
    // Try to find the active compact window
    let window = webview_windows.get("compact-post-meeting")
        .or_else(|| webview_windows.get("compact"))
        .ok_or_else(|| "No compact window found".to_string())?;

    window
        .set_size(tauri::Size::Physical(tauri::PhysicalSize { width: width as u32, height: height as u32 }))
        .map_err(|e| format!("Failed to resize window: {}", e))?;

    println!("✅ Window resized successfully");
    Ok(())
}
