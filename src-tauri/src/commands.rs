// commands.rs - Tauri commands for demo state management

use crate::ai::{
    analyze_company_website, analyze_prospect_website, find_relevant_success_stories,
    generate_pricing_infographic, ProspectPersona,
};
use crate::states::{
    CustomerData, DemoConfiguration, DemoState, ManagedAppState, MeetingData, ScreenshotData,
    StateInfo, TranscriptionData,
};
use chrono::Utc;
use tauri::State;

/// Configure demo with speaker names, website URL, call scenario, and settings
#[tauri::command]
pub fn configure_demo(
    state: State<'_, ManagedAppState>,
    speaker_a_name: String,
    speaker_b_name: String,
    website_url: String,
    our_company_domain: String,
    call_scenario: String,
    known_information: Vec<String>,
    meeting_start_minutes: u32,
    include_pre_meeting: bool,
    include_in_meeting: bool,
    include_post_meeting: bool,
) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

    // Validate meeting time is not in the past (must be at least current time)
    if meeting_start_minutes == 0 {
        return Err("Meeting start time must be at least 1 minute from now".to_string());
    }

    let config = DemoConfiguration {
        speaker_a_name: speaker_a_name.trim().to_string(),
        speaker_b_name: speaker_b_name.trim().to_string(),
        website_url: website_url.trim().to_string(),
        our_company_domain: our_company_domain.trim().to_string(),
        call_scenario: call_scenario.trim().to_string(),
        known_information,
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
pub fn start_demo(
    state: State<'_, ManagedAppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

    // Complete configuration first (this validates and transitions to Default state)
    app_state.complete_configuration()?;

    // Then set demo state to PreMeeting
    app_state.current_state = DemoState::PreMeeting;

    // Release lock before calling external functions
    drop(app_state);

    // Start window monitoring for Zoom detection
    println!("🚀 Starting window monitoring for Zoom detection");
    crate::window_monitor::start_window_monitor(app.clone());

    // Open compact window (this will also close the main configuration window)
    crate::window_mgr::open_compact_window(app)
        .map_err(|e| format!("Failed to open compact window: {}", e))?;

    Ok(
        "Demo started - compact window opened in pre-meeting state with Zoom monitoring"
            .to_string(),
    )
}

/// Get current demo configuration
#[tauri::command]
pub fn get_demo_configuration(
    state: State<'_, ManagedAppState>,
) -> Result<DemoConfiguration, String> {
    let app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.demo_config.clone())
}

/// Validate demo configuration without saving
#[tauri::command]
pub fn validate_demo_config(
    speaker_a_name: String,
    speaker_b_name: String,
    website_url: String,
    our_company_domain: String,
    call_scenario: String,
    _known_information: Vec<String>,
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

    // Validate website URL
    let url = website_url.trim();
    if url.is_empty() {
        return Err("Website URL cannot be empty".to_string());
    }

    // Basic URL format validation
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("Website URL must start with http:// or https://".to_string());
    }

    // Check for valid domain format (contains at least one dot)
    let domain_part = url.replace("https://", "").replace("http://", "");
    if !domain_part.contains('.') || domain_part.len() < 4 {
        return Err("Please enter a valid website URL (e.g., https://example.com)".to_string());
    }

    // Validate our company domain
    let our_url = our_company_domain.trim();
    if our_url.is_empty() {
        return Err("Our company domain cannot be empty".to_string());
    }

    // Basic URL format validation for our domain
    if !our_url.starts_with("http://") && !our_url.starts_with("https://") {
        return Err("Our company domain must start with http:// or https://".to_string());
    }

    let our_domain_part = our_url.replace("https://", "").replace("http://", "");
    if !our_domain_part.contains('.') || our_domain_part.len() < 4 {
        return Err(
            "Please enter a valid company domain (e.g., https://ourcompany.com)".to_string(),
        );
    }

    // Validate call scenario
    let scenario = call_scenario.trim();
    if scenario.is_empty() {
        return Err("Call scenario must be selected".to_string());
    }

    // Only allow Discovery for now
    if scenario != "Discovery" {
        return Err("Only Discovery scenario is currently enabled".to_string());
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
        return Err(
            "Pre-Meeting and In-Meeting steps are required when Post-Meeting step is selected"
                .to_string(),
        );
    }

    Ok("Configuration is valid".to_string())
}

/// Start new demo configuration
#[tauri::command]
pub fn new_demo_configuration(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.start_new_configuration()?;
    Ok("New demo configuration started".to_string())
}

/// Get current demo state information
#[tauri::command]
pub fn get_demo_state(state: State<'_, ManagedAppState>) -> Result<StateInfo, String> {
    let state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(state.get_state_info())
}

/// Trigger pre-meeting state with dummy data
#[tauri::command]
pub fn start_pre_meeting_demo(
    state: State<'_, ManagedAppState>,
    meeting_title: String,
    customer_name: String,
) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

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
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.start_meeting()?;
    Ok("Meeting started - overlay mode activated".to_string())
}

/// Simulate meeting end
#[tauri::command]
pub fn end_meeting_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.end_meeting()?;
    Ok("Meeting ended - waiting for user review".to_string())
}

/// User clicks review link
#[tauri::command]
pub fn show_review_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    app_state.show_review()?;
    Ok("Review mode activated - full screen analysis".to_string())
}

/// Reset demo to default state
#[tauri::command]
pub fn reset_demo(state: State<'_, ManagedAppState>) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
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
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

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
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

    let screenshot = ScreenshotData {
        timestamp: Utc::now(),
        file_path: format!(
            "demo-data/screenshots/screenshot_{}.png",
            Utc::now().timestamp()
        ),
        context,
    };

    app_state.add_screenshot(screenshot);
    Ok("Screenshot captured and stored".to_string())
}

/// Get meeting data for UI
#[tauri::command]
pub fn get_meeting_data(state: State<'_, ManagedAppState>) -> Result<Option<MeetingData>, String> {
    let app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.meeting_data.clone())
}

/// Get customer data for UI
#[tauri::command]
pub fn get_customer_data(
    state: State<'_, ManagedAppState>,
) -> Result<Option<CustomerData>, String> {
    let app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.customer_data.clone())
}

/// Get transcription data for UI
#[tauri::command]
pub fn get_transcription_data(
    state: State<'_, ManagedAppState>,
) -> Result<Option<TranscriptionData>, String> {
    let app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.transcription.clone())
}

/// Get screenshots for UI
#[tauri::command]
pub fn get_screenshots(state: State<'_, ManagedAppState>) -> Result<Vec<ScreenshotData>, String> {
    let app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    Ok(app_state.screenshots.clone())
}

/// Force state transition for testing
#[tauri::command]
pub fn force_demo_state(
    state: State<'_, ManagedAppState>,
    new_state: String,
) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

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

/// AI Analysis Commands

/// Initialize AI models
#[tauri::command]
pub async fn initialize_ai_models() -> Result<String, String> {
    crate::ai::load_models().await?;
    Ok("AI models loaded successfully".to_string())
}

/// Check AI model status
#[tauri::command]
pub async fn check_ai_models() -> Result<String, String> {
    crate::ai::get_models_status()
}

/// Analyze prospect website and create persona
#[tauri::command]
pub async fn analyze_prospect(config: DemoConfiguration) -> Result<String, String> {
    let persona = analyze_prospect_website(&config).await?;
    serde_json::to_string(&persona).map_err(|e| format!("Serialization error: {}", e))
}

/// Analyze our company website for products and solutions
#[tauri::command]
pub async fn analyze_company(company_domain: String) -> Result<String, String> {
    let analysis = analyze_company_website(&company_domain).await?;
    serde_json::to_string(&analysis).map_err(|e| format!("Serialization error: {}", e))
}

/// Find relevant success stories for the prospect
#[tauri::command]
pub async fn find_success_stories(
    company_domain: String,
    prospect_persona_json: String,
) -> Result<String, String> {
    let prospect_persona: ProspectPersona = serde_json::from_str(&prospect_persona_json)
        .map_err(|e| format!("Failed to parse prospect persona: {}", e))?;

    let stories = find_relevant_success_stories(&company_domain, &prospect_persona).await?;
    serde_json::to_string(&stories).map_err(|e| format!("Serialization error: {}", e))
}

/// Generate pricing infographic based on our domain
#[tauri::command]
pub async fn generate_pricing(company_domain: String) -> Result<String, String> {
    let pricing = generate_pricing_infographic(&company_domain).await?;
    serde_json::to_string(&pricing).map_err(|e| format!("Serialization error: {}", e))
}

/// Run complete AI analysis for demo preparation
#[tauri::command]
pub async fn run_complete_analysis(config: DemoConfiguration) -> Result<String, String> {
    // Analyze prospect
    let prospect_persona = analyze_prospect_website(&config).await?;

    // Analyze our company
    let company_analysis = analyze_company_website(&config.our_company_domain).await?;

    // Find success stories
    let success_stories =
        find_relevant_success_stories(&config.our_company_domain, &prospect_persona).await?;

    // Generate pricing
    let pricing_info = generate_pricing_infographic(&config.our_company_domain).await?;

    // Combine all results
    let complete_analysis = serde_json::json!({
        "prospect_persona": prospect_persona,
        "company_analysis": company_analysis,
        "success_stories": success_stories,
        "pricing_info": pricing_info,
        "analysis_complete": true
    });

    serde_json::to_string(&complete_analysis).map_err(|e| format!("Serialization error: {}", e))
}

/// Save demo configuration and AI content to demo-configs.json
#[tauri::command]
pub fn save_demo_settings(
    demo_config: DemoConfiguration,
    prospect_data: CustomerData,
    success_stories: Vec<serde_json::Value>,
    pricing_data: serde_json::Value,
) -> Result<String, String> {
    // Create the demo settings structure
    let demo_settings = serde_json::json!({
        "demo_config": demo_config,
        "prospect_data": prospect_data,
        "success_stories": success_stories,
        "pricing_data": pricing_data,
        "saved_at": chrono::Utc::now().to_rfc3339()
    });
    
    // Ensure demo-data directory exists
    let demo_data_dir = std::path::Path::new("demo-data");
    if !demo_data_dir.exists() {
        std::fs::create_dir_all(&demo_data_dir)
            .map_err(|e| format!("Failed to create demo-data directory: {}", e))?;
    }
    
    // Write to demo-configs.json
    let file_path = demo_data_dir.join("demo-configs.json");
    let json_content = serde_json::to_string_pretty(&demo_settings)
        .map_err(|e| format!("Failed to serialize demo settings: {}", e))?;
    
    std::fs::write(&file_path, json_content)
        .map_err(|e| format!("Failed to save demo settings to {:?}: {}", file_path, e))?;
    
    println!("💾 Demo settings saved to: {:?}", file_path);
    
    Ok("Demo settings saved successfully".to_string())
}

/// Load demo configuration and AI content from demo-configs.json
#[tauri::command]
pub fn load_demo_settings() -> Result<String, String> {
    let file_path = std::path::Path::new("demo-data").join("demo-configs.json");

    // Check if file exists
    if !file_path.exists() {
        return Err("No saved demo settings found".to_string());
    }

    // Read and parse the file
    let content = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Failed to read demo settings: {}", e))?;

    if content.trim().is_empty() {
        return Err("Demo settings file is empty".to_string());
    }

    // Validate JSON
    let _: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Invalid JSON in demo settings: {}", e))?;

    println!(
        "📖 Demo settings loaded successfully from: {:?} ({} bytes)",
        file_path,
        content.len()
    );
    Ok(content)
}

/// Check if demo settings file exists and has content
#[tauri::command]
pub fn check_demo_settings_exists() -> Result<bool, String> {
    let file_path = std::path::Path::new("demo-data").join("demo-configs.json");

    if !file_path.exists() {
        println!("🔍 Demo settings file does not exist: {:?}", file_path);
        return Ok(false);
    }

    let content = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Failed to read demo settings: {}", e))?;

    let has_content = !content.trim().is_empty();
    println!(
        "🔍 Demo settings file exists: {:?} - has content: {} (size: {} bytes)",
        file_path,
        has_content,
        content.len()
    );

    Ok(has_content)
}

// ==================== WINDOW MONITORING COMMANDS ====================

/// Start window monitoring for Zoom detection
#[tauri::command]
pub fn start_window_monitoring(app_handle: tauri::AppHandle) -> Result<String, String> {
    println!("🚀 Starting window monitoring for Zoom detection");
    crate::window_monitor::start_window_monitor(app_handle);
    Ok("Window monitoring started".to_string())
}

/// Stop window monitoring
#[tauri::command]
pub fn stop_window_monitoring() -> Result<String, String> {
    println!("🛑 Stopping window monitoring");
    crate::window_monitor::stop_window_monitor();
    Ok("Window monitoring stopped".to_string())
}

/// Get current focused window information
#[tauri::command]
pub fn get_focused_window() -> Result<Option<crate::window_monitor::WindowInfo>, String> {
    Ok(crate::window_monitor::get_current_focused_window())
}

/// Transition from pre-meeting to in-meeting state (triggered by automatic detection)
#[tauri::command]
pub fn transition_to_meeting(
    state: State<'_, ManagedAppState>,
    app_handle: tauri::AppHandle,
) -> Result<String, String> {
    let mut app_state = state
        .lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;

    // Only allow transition from PreMeeting to InMeeting
    match app_state.current_state {
        DemoState::PreMeeting => {
            println!("🔄 Transitioning from PreMeeting to InMeeting");
            app_state.current_state = DemoState::InMeeting;

            // Create in-meeting data
            let meeting_data = MeetingData {
                id: format!("meeting-{}", chrono::Utc::now().timestamp()),
                title: format!("Meeting with {}", app_state.demo_config.speaker_b_name),
                start_time: chrono::Utc::now(),
                end_time: chrono::Utc::now() + chrono::Duration::hours(1),
                attendees: vec![
                    app_state.demo_config.speaker_a_name.clone(),
                    app_state.demo_config.speaker_b_name.clone(),
                ],
                zoom_detected: true,
                transcript_active: false,
            };

            app_state.meeting_data = Some(meeting_data);

            // Close pre-meeting window and open in-meeting compact window
            drop(app_state); // Release lock before calling window management

            let _ = crate::window_mgr::open_compact_window(app_handle);

            Ok("Successfully transitioned to in-meeting state".to_string())
        }
        _ => Err(format!(
            "Cannot transition to meeting from state: {:?}",
            app_state.current_state
        )),
    }
}
