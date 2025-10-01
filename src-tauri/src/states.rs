// states.rs - Demo State Management
// Following Tauri v2 state management patterns

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Demo application states following the requested flow
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum DemoState {
    DemoConfiguration,      // Initial state - user configures demo parameters
    Default,                // App configured, no meeting activity
    PreMeeting,             // Meeting detected, showing prep view
    InMeeting,              // Meeting active, overlay mode with transcription
    PostMeetingWaitingUser, // Meeting ended, waiting for user to click review
    PostMeetingReview,      // User clicked review, showing full analysis
}

impl Default for DemoState {
    fn default() -> Self {
        DemoState::DemoConfiguration // Start with configuration screen
    }
}

/// Demo configuration settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoConfiguration {
    pub speaker_a_name: String,         // User/participant name
    pub speaker_b_name: String,         // Customer/guest name
    pub website_url: String,            // Customer's website URL for context
    pub our_company_domain: String,     // Our company's website URL
    pub call_scenario: String,          // Call scenario type (Discovery, Cold Call, etc.)
    pub known_information: Vec<String>, // Known information items for Discovery/Cold Call
    pub meeting_start_minutes: u32,     // Minutes from now when meeting starts
    pub include_pre_meeting: bool,      // Include pre-meeting step
    pub include_in_meeting: bool,       // Include in-meeting step
    pub include_post_meeting: bool,     // Include post-meeting step
}

impl Default for DemoConfiguration {
    fn default() -> Self {
        Self {
            speaker_a_name: String::new(),
            speaker_b_name: String::new(),
            website_url: String::new(),             // Default to empty URL
            our_company_domain: String::new(),      // Default to empty company URL
            call_scenario: "Discovery".to_string(), // Default to Discovery
            known_information: Vec::new(),          // Default to empty list
            meeting_start_minutes: 5,               // Default to 5 minutes from now
            include_pre_meeting: true,
            include_in_meeting: true,
            include_post_meeting: true,
        }
    }
}

/// Meeting information for the demo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeetingData {
    pub id: String,
    pub title: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub attendees: Vec<String>,
    pub zoom_detected: bool,
    pub transcript_active: bool,
}

/// Customer context from dummy Salesforce data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerData {
    pub name: String,
    pub company: String,
    pub deal_stage: String,
    pub last_interaction: String,
    pub pain_points: Vec<String>,
    pub budget: Option<String>,
}

/// Real-time transcription data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionData {
    pub speaker_a_text: String,       // Microphone input
    pub speaker_b_text: String,       // System audio
    pub sentiment: String,            // Overall call sentiment
    pub key_topics: Vec<String>,      // AI-detected topics
    pub questions: Vec<String>,       // Customer questions detected
    pub recommendations: Vec<String>, // AI suggestions
}

/// Screenshot capture info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenshotData {
    pub timestamp: DateTime<Utc>,
    pub file_path: String,
    pub context: String, // What was happening when captured
}

/// Main application state container
#[derive(Debug, Default)]
pub struct AppState {
    pub current_state: DemoState,
    pub demo_config: DemoConfiguration,
    pub meeting_data: Option<MeetingData>,
    pub customer_data: Option<CustomerData>,
    pub transcription: Option<TranscriptionData>,
    pub screenshots: Vec<ScreenshotData>,
    pub state_history: Vec<(DemoState, DateTime<Utc>)>, // Track state transitions
}

// Type alias for cleaner usage (prevents State<AppState> vs State<Mutex<AppState>> mistakes)
pub type ManagedAppState = Mutex<AppState>;

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Transition to a new demo state with validation
    pub fn transition_to(&mut self, new_state: DemoState) -> Result<(), String> {
        if !self.can_transition_to(new_state) {
            return Err(format!(
                "Invalid state transition from {:?} to {:?}",
                self.current_state, new_state
            ));
        }

        let old_state = self.current_state;
        self.current_state = new_state;
        self.state_history.push((new_state, Utc::now()));

        println!(
            "🔄 Demo state transition: {:?} → {:?}",
            old_state, new_state
        );
        Ok(())
    }

    /// Check if state transition is valid
    pub fn can_transition_to(&self, new_state: DemoState) -> bool {
        use DemoState::*;

        match (self.current_state, new_state) {
            // From DemoConfiguration: can go to Default when configuration is complete
            (DemoConfiguration, Default) => true,

            // From Default: can go to PreMeeting when meeting detected
            (Default, PreMeeting) => true,

            // From PreMeeting: can go to InMeeting when Zoom starts, or back to Default
            (PreMeeting, InMeeting) => true,
            (PreMeeting, Default) => true,

            // From InMeeting: can go to PostMeetingWaitingUser when meeting ends, or back to Default
            (InMeeting, PostMeetingWaitingUser) => true,
            (InMeeting, Default) => true,

            // From PostMeetingWaitingUser: can go to PostMeetingReview when user clicks, or back to Default
            (PostMeetingWaitingUser, PostMeetingReview) => true,
            (PostMeetingWaitingUser, Default) => true,

            // From PostMeetingReview: can go back to Default or DemoConfiguration for new demo
            (PostMeetingReview, Default) => true,
            (PostMeetingReview, DemoConfiguration) => true,

            // Allow staying in same state (idempotent)
            (state, new_state) if state == new_state => true,

            // All other transitions invalid
            _ => false,
        }
    }

    /// Set demo configuration and validate settings
    pub fn configure_demo(&mut self, config: DemoConfiguration) -> Result<(), String> {
        // Validate configuration
        if config.speaker_a_name.trim().is_empty() {
            return Err("Speaker A name cannot be empty".to_string());
        }

        if config.speaker_b_name.trim().is_empty() {
            return Err("Speaker B name cannot be empty".to_string());
        }

        if config.meeting_start_minutes == 0 {
            return Err("Meeting start time must be at least 1 minute from now".to_string());
        }

        // Validate step dependencies
        if config.include_in_meeting && !config.include_pre_meeting {
            return Err(
                "Pre-Meeting step is required when In-Meeting step is selected".to_string(),
            );
        }

        if config.include_post_meeting
            && (!config.include_pre_meeting || !config.include_in_meeting)
        {
            return Err(
                "Pre-Meeting and In-Meeting steps are required when Post-Meeting step is selected"
                    .to_string(),
            );
        }

        self.demo_config = config;
        println!(
            "✅ Demo configuration set: {} speakers, {} minutes, steps: pre={}, in={}, post={}",
            self.demo_config.speaker_a_name,
            self.demo_config.meeting_start_minutes,
            self.demo_config.include_pre_meeting,
            self.demo_config.include_in_meeting,
            self.demo_config.include_post_meeting
        );

        Ok(())
    }

    /// Complete configuration and move to default state
    pub fn complete_configuration(&mut self) -> Result<(), String> {
        if self.current_state != DemoState::DemoConfiguration {
            return Err("Not in configuration state".to_string());
        }

        // Validate configuration is complete
        if self.demo_config.speaker_a_name.trim().is_empty()
            || self.demo_config.speaker_b_name.trim().is_empty()
        {
            return Err("Demo configuration is incomplete".to_string());
        }

        self.transition_to(DemoState::Default)
    }

    /// Start new demo configuration
    pub fn start_new_configuration(&mut self) -> Result<(), String> {
        self.demo_config = DemoConfiguration::default();
        self.meeting_data = None;
        self.customer_data = None;
        self.transcription = None;
        self.screenshots.clear();
        self.transition_to(DemoState::DemoConfiguration)
    }

    /// Set meeting data and transition to PreMeeting state
    pub fn start_pre_meeting(
        &mut self,
        meeting: MeetingData,
        customer: CustomerData,
    ) -> Result<(), String> {
        self.meeting_data = Some(meeting);
        self.customer_data = Some(customer);
        self.transition_to(DemoState::PreMeeting)
    }

    /// Start meeting mode with Zoom detection
    pub fn start_meeting(&mut self) -> Result<(), String> {
        if let Some(ref mut meeting) = self.meeting_data {
            meeting.zoom_detected = true;
            meeting.transcript_active = true;
        }
        self.transition_to(DemoState::InMeeting)
    }

    /// End meeting and wait for user action
    pub fn end_meeting(&mut self) -> Result<(), String> {
        if let Some(ref mut meeting) = self.meeting_data {
            meeting.transcript_active = false;
        }
        self.transition_to(DemoState::PostMeetingWaitingUser)
    }

    /// User clicked review link - show full analysis
    pub fn show_review(&mut self) -> Result<(), String> {
        self.transition_to(DemoState::PostMeetingReview)
    }

    /// Reset to default state
    pub fn reset(&mut self) -> Result<(), String> {
        self.meeting_data = None;
        self.customer_data = None;
        self.transcription = None;
        self.screenshots.clear();
        self.transition_to(DemoState::Default)
    }

    /// Update transcription data
    pub fn update_transcription(&mut self, transcription: TranscriptionData) {
        self.transcription = Some(transcription);
    }

    /// Add screenshot
    pub fn add_screenshot(&mut self, screenshot: ScreenshotData) {
        self.screenshots.push(screenshot);
    }

    /// Get current state info for UI
    pub fn get_state_info(&self) -> StateInfo {
        StateInfo {
            current_state: self.current_state,
            demo_configured: !self.demo_config.speaker_a_name.is_empty()
                && !self.demo_config.speaker_b_name.is_empty(),
            meeting_active: self.meeting_data.is_some(),
            transcript_active: self
                .meeting_data
                .as_ref()
                .map_or(false, |m| m.transcript_active),
            zoom_detected: self
                .meeting_data
                .as_ref()
                .map_or(false, |m| m.zoom_detected),
            screenshot_count: self.screenshots.len(),
        }
    }
}

/// Simplified state info for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateInfo {
    pub current_state: DemoState,
    pub demo_configured: bool,
    pub meeting_active: bool,
    pub transcript_active: bool,
    pub zoom_detected: bool,
    pub screenshot_count: usize,
}
