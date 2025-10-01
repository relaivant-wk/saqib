// commands.rs - Tauri commands for demo state management

use tauri::{Manager, State, Window};
use crate::states::{ManagedAppState, DemoState, DemoConfiguration, MeetingData, CustomerData, TranscriptionData, ScreenshotData, StateInfo};
use chrono::{Utc, Duration};

/// Configure demo with speaker names and settings
#[tauri::command]
pub fn configure_demo(
    state: State<'_, ManagedAppState>,
    speaker_a_name: String,
    speaker_b_name: String,
    meeting_start_minutes: u32,
    include_pre_meeting: bool,
    include_in_meeting: bool,
    include_post_meeting: bool,
) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    
    // Validate meeting time is not in the past (must be at least current time)
    if meeting_start_minutes == 0 {
        return Err("Meeting start time must be at least 1 minute from now".to_string());
    }
    
    let config = DemoConfiguration {
        speaker_a_name: speaker_a_name.trim().to_string(),
        speaker_b_name: speaker_b_name.trim().to_string(),
        meeting_start_minutes,
        include_pre_meeting,
        include_in_meeting,
        include_post_meeting,
    };
    
    app_state.configure_demo(config)?;
    Ok("Demo configuration saved successfully".to_string())
}

/// Complete configuration and start demo
#[tauri::command]
pub fn start_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.complete_configuration()?;
    Ok("Demo started - ready for meeting detection".to_string())
}

/// Get current demo configuration
#[tauri::command]
pub fn get_demo_configuration(state: State<'_, ManagedAppState>) -> Result<DemoConfiguration, String> {
    let app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.demo_config.clone())
}

/// Validate demo configuration without saving
#[tauri::command]
pub fn validate_demo_config(
    speaker_a_name: String,
    speaker_b_name: String,
    meeting_start_minutes: u32,
    include_pre_meeting: bool,
    include_in_meeting: bool,
    include_post_meeting: bool,
) -> Result<String, String> {
    // Validate speaker names
    if speaker_a_name.trim().is_empty() {
        return Err("Speaker A name cannot be empty".to_string());
    }
    
    if speaker_b_name.trim().is_empty() {
        return Err("Speaker B name cannot be empty".to_string());
    }
    
    // Validate meeting time
    if meeting_start_minutes == 0 {
        return Err("Meeting start time must be at least 1 minute from now".to_string());
    }
    
    // Validate step dependencies
    if include_in_meeting && !include_pre_meeting {
        return Err("Pre-Meeting step is required when In-Meeting step is selected".to_string());
    }
    
    if include_post_meeting && (!include_pre_meeting || !include_in_meeting) {
        return Err("Pre-Meeting and In-Meeting steps are required when Post-Meeting step is selected".to_string());
    }
    
    Ok("Configuration is valid".to_string())
}

/// Start new demo configuration
#[tauri::command]
pub fn new_demo_configuration(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.start_new_configuration()?;
    Ok("New demo configuration started".to_string())
}

/// Get current demo state information
#[tauri::command]
pub fn get_demo_state(state: State<'_, ManagedAppState>) -> Result<StateInfo, String> {
    let state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(state.get_state_info())
}

/// Trigger pre-meeting state with dummy data
#[tauri::command]
pub fn start_pre_meeting_demo(
    state: State<'_, ManagedAppState>,
    meeting_title: String,
    customer_name: String,
) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    
    // Create dummy meeting data
    let meeting = MeetingData {
        id: "demo-meeting-1".to_string(),
        title: meeting_title,
        start_time: Utc::now(),
        end_time: Utc::now() + chrono::Duration::hours(1),
        attendees: vec![customer_name.clone(), "You".to_string()],
        zoom_detected: false,
        transcript_active: false,
    };
    
    // Create dummy customer data
    let customer = CustomerData {
        name: customer_name,
        company: "Demo Corp".to_string(),
        deal_stage: "Negotiation".to_string(),
        last_interaction: "Email - 2 days ago".to_string(),
        pain_points: vec![
            "Manual data entry".to_string(),
            "Integration challenges".to_string(),
            "Scaling operations".to_string(),
        ],
        budget: Some("$50k - $100k".to_string()),
    };
    
    app_state.start_pre_meeting(meeting, customer)?;
    Ok("Pre-meeting state activated with demo data".to_string())
}

/// Simulate Zoom detection and start meeting
#[tauri::command]
pub fn start_meeting_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.start_meeting()?;
    Ok("Meeting started - overlay mode activated".to_string())
}

/// Simulate meeting end
#[tauri::command]
pub fn end_meeting_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.end_meeting()?;
    Ok("Meeting ended - waiting for user review".to_string())
}

/// User clicks review link
#[tauri::command]
pub fn show_review_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.show_review()?;
    Ok("Review mode activated - full screen analysis".to_string())
}

/// Reset demo to default state
#[tauri::command]
pub fn reset_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.reset()?;
    Ok("Demo reset to default state".to_string())
}

/// Update transcription with dummy data (for demo)
#[tauri::command]
pub fn update_transcription_demo(
    state: State<'_, ManagedAppState>,
    speaker_a: String,
    speaker_b: String,
) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let transcription = TranscriptionData {
        speaker_a_text: speaker_a,
        speaker_b_text: speaker_b,
        sentiment: "Positive".to_string(),
        key_topics: vec![
            "Product features".to_string(),
            "Pricing discussion".to_string(),
            "Implementation timeline".to_string(),
        ],
        questions: vec![
            "How long is the implementation?".to_string(),
            "What integrations are available?".to_string(),
        ],
        recommendations: vec![
            "Emphasize quick setup time".to_string(),
            "Show integration demo".to_string(),
            "Discuss flexible pricing".to_string(),
        ],
    };
    
    app_state.update_transcription(transcription);
    Ok("Transcription updated with AI analysis".to_string())
}

/// Simulate screenshot capture
#[tauri::command]
pub fn capture_screenshot_demo(
    state: State<'_, ManagedAppState>,
    context: String,
) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let screenshot = ScreenshotData {
        timestamp: Utc::now(),
        file_path: format!("demo-data/screenshots/screenshot_{}.png", Utc::now().timestamp()),
        context,
    };
    
    app_state.add_screenshot(screenshot);
    Ok("Screenshot captured and stored".to_string())
}

/// Get meeting data for UI
#[tauri::command]
pub fn get_meeting_data(state: State<'_, ManagedAppState>) -> Result<Option<MeetingData>, String> {
    let app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.meeting_data.clone())
}

/// Get customer data for UI
#[tauri::command]
pub fn get_customer_data(state: State<'_, ManagedAppState>) -> Result<Option<CustomerData>, String> {
    let app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.customer_data.clone())
}

/// Get transcription data for UI
#[tauri::command]
pub fn get_transcription_data(state: State<'_, ManagedAppState>) -> Result<Option<TranscriptionData>, String> {
    let app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.transcription.clone())
}

/// Get screenshots for UI
#[tauri::command]
pub fn get_screenshots(state: State<'_, ManagedAppState>) -> Result<Vec<ScreenshotData>, String> {
    let app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.screenshots.clone())
}

/// Force state transition for testing
#[tauri::command]
pub fn force_demo_state(
    state: State<'_, ManagedAppState>,
    new_state: String,
) -> Result<String, String> {
    let mut app_state = state.lock().map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let demo_state = match new_state.as_str() {
        "demo-configuration" => DemoState::DemoConfiguration,
        "default" => DemoState::Default,
        "pre-meeting" => DemoState::PreMeeting,
        "in-meeting" => DemoState::InMeeting,
        "post-meeting-waiting" => DemoState::PostMeetingWaitingUser,
        "post-meeting-review" => DemoState::PostMeetingReview,
        _ => return Err(format!("Invalid state: {}", new_state)),
    };
    
    app_state.transition_to(demo_state)?;
    Ok(format!("State forced to: {:?}", demo_state))
}