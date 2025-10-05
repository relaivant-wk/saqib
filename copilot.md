# Copilot Instructions - Relaivant Demo Flow

## Project Overview
This is a **DEMO-ONLY** implementation of the Relaivant meeting awareness system. We are building a simplified flow using dummy data to demonstrate the core meeting detection and AI assistance features.

**Target Platform: macOS** - All demo functionality designed and tested for macOS environment.

## **🎯 CURRENT STATUS - CHECKPOINT: Pre-rwhisper Migration**

### **Audio Transcription System Status (Oct 1, 2025)**
- ✅ **BlackHole 2ch Setup**: System audio capture working via virtual driver + Multi-Output Device
- ✅ **Dual Audio Streams**: CPAL capturing both microphone (44.1kHz) and system audio (48kHz) 
- ✅ **Smart Speaker Separation**: Advanced echo detection using Pearson correlation + cross-correlation
- ✅ **Real-time Processing**: 0.5-second chunk processing (matching sample app timing)
- ✅ **Noise Filtering**: Dynamic RMS thresholds (0.005 mic, 0.001 system) with 3-second priority windows
- ✅ **Word Confidence Tracking**: Custom `SpeakerWordTracker` with >0.5 confidence filtering
- ✅ **Anti-echo Logic**: Multi-metric similarity detection (threshold: 0.4) prevents mic picking up speakers

### **Current Implementation Details**
- **Whisper Model**: ggml-small-q5_1.bin with whisper-rs crate
- **Audio Processing**: 16kHz mono resampling, 1.5-second transcription windows
- **State Management**: Thread-safe VecDeque chunking with Arc<Mutex> synchronization
- **Duplicate Prevention**: Text similarity checks to avoid transcription spam

### **Known Working Features**
1. **System Audio Priority**: Mic mutes during system audio activity (3-second window)
2. **Audio Similarity Detection**: Prevents microphone echo from speakers
3. **Real-time Transcription**: Continuous 0.5s processing with immediate UI updates
4. **Speaker A/B Labeling**: Accurate microphone vs system audio classification

### **Backup Created**: `audio_capture_backup_pre_rwhisper.rs` - Complete working version before migration

### **Next Phase**: Hybrid rwhisper Integration
- **Goal**: Replace transcription processing with rwhisper streaming while keeping audio capture
- **Benefits**: True streaming, built-in token confidence, cleaner API
- **Preserve**: BlackHole setup, speaker separation logic, CPAL audio capture

## **Quick Reference Commands**

### **Development Workflow (macOS)**
```bash
# Primary development command - builds and runs the complete application
cd /Users/wkhan/Desktop/Development/rel_10_01_25/rel-demo
npm run tauri dev    # Start Tauri app with React frontend and Rust backend

# Alternative commands (if needed):
npm run dev          # Frontend only (for UI development)
cargo run            # Backend only (from src-tauri directory)
```

**⚠️ IMPORTANT:** Always use `npm run tauri dev` from the `/rel-demo` directory for testing the complete application. This command:
- Compiles the Rust backend with all Tauri commands
- Builds the React frontend with Vite
- Opens the desktop application window
- Enables hot reload for both frontend and backend changes
- Provides full access to native macOS APIs and permissions

### **Development Best Practices**
- **Testing:** Use `npm run tauri dev` to test all features including window management, AI integration, and file operations
- **Debugging:** Console logs appear in both the browser dev tools and terminal output
- **Permissions:** Some features (audio, screen recording) require explicit macOS permissions during development
- **Hot Reload:** Frontend changes auto-reload; backend Rust changes trigger automatic recompilation

### **macOS-specific Testing Commands**
```bash
osascript -e 'tell application "Zoom" to activate'  # Test Zoom detection
sudo spctl --master-disable  # If unsigned app issues during development
```

### **macOS Permissions Setup**
```bash
# Grant permissions for demo functionality:
# System Preferences > Security & Privacy > Privacy
# - Microphone: Enable for demo app
# - Screen Recording: Enable for system audio + screenshots  
# - Accessibility: Enable for app process detection
```ion and AI assistance features.

**Target Platform: macOS** - All demo functionality designed and tested for macOS environment.

## ⚠️ CRITICAL DIRECTORY RULES

### ✅ **WORK DIRECTORY (Current Project)**
- **PRIMARY:** `/Users/wkhan/Desktop/Development/rel_10_01_25/rel-demo/` 
- All NEW code and functionality goes here
- This is where we build the demo

### 📚 **REFERENCE DIRECTORY (Do NOT Edit)**
- **REFERENCE ONLY:** `/Users/wkhan/Desktop/Development/rel_09_30_25/relaivant/`
- Use this for understanding existing patterns and functionality
- **NEVER edit files in this directory**
- Copy/adapt code patterns from here to rel-demo

### 📁 **Demo Data Location**
- **Data:** `/Users/wkhan/Desktop/Development/rel_10_01_25/rel-demo/demo-data/`
- All dummy data files stored here (calendar, salesforce, etc.)
- Only live data: audio transcription and calculated analytics

## Demo Flow Implementation

### 🎯 **Core Demo Features**

1. **Demo Configuration & Settings**
   - Interactive configuration form for demo setup
   - AI-powered content generation using Gemini API
   - **"Use Last Settings" Feature:** Automatically saves and loads previous demo configurations and AI content for faster setup
   - Structured JSON output from AI with enhanced discovery call prompts

2. **Pre-Meeting Detection**
   - Dummy Google Calendar data shows upcoming meeting
   - Compact view displays pre-meeting prep
   - Dummy Salesforce data for customer context

3. **Meeting Detection & Overlay**
   - Detect when meeting time starts + Zoom is open
   - Switch to overlay mode (compact window)
   - Real-time audio transcription (2 speakers)

4. **AI Assistant During Meeting**
   - Real-time recommendations & sentiment analysis
   - Auto-answer customer questions using Gemini
   - Clickable links open new compact views/tabs

5. **Meeting Recording**
   - Auto-screenshot content during call
   - Transcription with Speaker A (mic) + Speaker B (system audio)

6. **Post-Meeting Flow**
   - Detect Zoom closure
   - Show post-meeting review link in compact view
   - Click link → full screen view with Figma design

### 🛠 **Technical Architecture**

#### **Platform-Specific Considerations (macOS)**
- **Zoom Detection:** Use macOS process monitoring to detect Zoom.app launch/close
- **Audio Capture:** 
  - **Primary Library:** CPAL (Cross-Platform Audio Library) for both microphone and system audio
  - **Speaker A (Microphone):** CPAL default_input_device() for microphone capture
  - **Speaker B (System Audio):** CPAL virtual audio loopback device (BlackHole/Soundflower required)
  - **Whisper Model:** ggml-small-q5_1.bin (189.49 MB) for real-time transcription
  - **Processing:** 5-second transcription windows with 0.5-second audio chunks
- **Screenshots:** macOS ScreenCaptureKit for auto-capture during meetings
- **Window Management:** macOS-native window positioning and overlay behavior
- **Permissions Required:**
  - Microphone access for transcription
  - Screen recording for system audio + screenshots
  - Accessibility permissions for app detection

#### **Audio Transcription Implementation Details**

**CPAL Device Setup:**
- Uses `cpal::Host::default()` to enumerate available audio devices
- Automatically searches for system audio loopback devices by name patterns:
  - "stereo mix", "loopback", "what u hear", "system audio", "blackhole", "soundflower"
- Falls back to default input device with setup instructions if no loopback device found

**System Audio Requirements for macOS:**
1. Install BlackHole virtual audio driver: https://github.com/ExistentialAudio/BlackHole
2. Create Multi-Output Device in Audio MIDI Setup that includes both speakers and BlackHole
3. Set system output to the Multi-Output Device
4. Application will detect BlackHole as input device for system audio capture

**Transcription Architecture:**
- **File Location:** `src-tauri/src/audio_capture.rs`
- **Key Functions:** 
  - `capture_audio_stream()` - CPAL device initialization and stream setup
  - `start_transcription_processor()` - Real-time transcription with Whisper
  - `perform_whisper_transcription_with_context()` - Shared Whisper context for efficiency
  - `find_system_audio_input_device()` - Automatic device detection with user guidance
- **Temp Files:** Audio chunks saved to `../temp_audio/` to avoid triggering file watchers
- **Auto-Start:** Integrated with window management to start when meeting begins

#### **Frontend Structure**
```
rel-demo/
├── src/
│   ├── components/
│   │   ├── PreMeetingView.tsx    # Step 2: Pre-meeting prep
│   │   ├── MeetingOverlay.tsx    # Step 3-6: During meeting
│   │   ├── PostMeetingView.tsx   # Step 8: Post-meeting link
│   │   └── FullReviewView.tsx    # Step 9: Full screen review
│   ├── services/
│   │   ├── calendarService.ts    # Dummy calendar data
│   │   ├── salesforceService.ts  # Dummy CRM data
│   │   ├── transcriptionService.ts # Real audio processing
│   │   ├── aiService.ts          # Gemini integration
│   │   └── screenshotService.ts  # Auto screenshots
│   └── data/
│       └── demoData.ts           # Centralized dummy data
├── demo-data/
│   ├── calendar.json             # Dummy meeting schedule
│   ├── salesforce.json           # Dummy customer data
│   ├── transcripts/              # Generated transcripts
│   └── screenshots/              # Auto-captured images
└── tauri-src/                    # Rust backend (simplified)
```

#### **Key Technologies**
- **Frontend:** React/TypeScript (basic HTML, no fancy UI)
- **Backend:** Tauri (minimal, copy patterns from reference)
- **Platform:** macOS-specific APIs and integrations
- **AI:** Gemini API for question answering
- **Audio:** CPAL (Cross-Platform Audio Library) + Whisper for dual-speaker transcription
- **Window Management:** Compact views, overlay mode optimized for macOS

### 📋 **Development Workflow**

#### **Phase 1: Setup & Data**
- [ ] Create basic React app structure
- [ ] Set up dummy data files (calendar, salesforce)
- [ ] Basic window management (compact/full views)

#### **Phase 2: Meeting Detection**
- [ ] Calendar parsing for upcoming meetings
- [ ] Zoom detection logic
- [ ] State transitions (pre → during → post meeting)

#### **Phase 3: Real-time Features**
- [ ] Audio transcription setup (2 speakers)
- [ ] AI integration (Gemini API)
- [ ] Screenshot automation

#### **Phase 4: Demo Polish**
- [ ] Connect all components in flow
- [ ] Test complete user journey
- [ ] Ensure smooth state transitions

### 🎨 **UI Guidelines**
- **Keep it simple:** Basic HTML/React components
- **No fancy styling:** Focus on functionality over appearance
- **Button-driven:** Clear actions for each step
- **Responsive:** Support compact and full screen modes

### � **Audio Troubleshooting**

#### **Common System Audio Issues**

**Problem:** "The requested stream type is not supported by the device"
- **Cause:** Trying to use output device with input stream methods
- **Solution:** Use CPAL virtual audio loopback device (BlackHole/Soundflower)

**Problem:** System audio not captured
- **Check 1:** Verify BlackHole is installed and shows up in audio devices
- **Check 2:** System output should route through Multi-Output Device including BlackHole  
- **Check 3:** Application should detect BlackHole as input device for system audio

**Problem:** No virtual audio device detected
- **Install BlackHole:** Download from https://github.com/ExistentialAudio/BlackHole
- **Alternative:** Install Soundflower virtual audio driver
- **Setup:** Create Multi-Output Device in Audio MIDI Setup app
- **Route:** Set system audio output to Multi-Output Device

#### **CPAL Device Debugging**

**List All Devices:**
```rust
// Use test_audio_devices() command to enumerate all available devices
// Check console output for device names and supported configurations
```

**Device Selection Logic:**
```rust
// Searches for devices with these name patterns:
// - "stereo mix", "loopback", "what u hear" 
// - "system audio", "blackhole", "soundflower"
// Falls back to default input device with setup instructions
```

**Stream Configuration:**
```rust
// Uses device.default_input_config() for stream setup
// Supports common sample rates: 44100Hz, 48000Hz
// Automatically handles format conversion for Whisper (f32 samples)
```

### �📊 **Data Strategy**

#### **Dummy Data Sources**
- `demo-data/calendar.json` - Meeting schedules, attendees
- `demo-data/salesforce.json` - Customer profiles, deal context
- Static responses for common scenarios

#### **Live Data Sources**  
- Audio transcription (real microphone + system audio)
- AI-generated recommendations (Gemini API)
- Auto-captured screenshots during meetings
- Calculated sentiment/analytics from transcripts

### 🔧 **Code Patterns**

#### **Tauri State Management (v2 Patterns)**
Based on [Tauri v2 State Management](https://v2.tauri.app/develop/state-management/):

```rust
use std::sync::Mutex;
use tauri::{Builder, Manager, State};

// Define state structure
#[derive(Default)]
struct AppState {
    demo_state: DemoState,
    meeting_data: Option<MeetingData>,
}

// Type alias for cleaner usage
type ManagedAppState = Mutex<AppState>;

// Setup in main
fn main() {
    Builder::default()
        .setup(|app| {
            app.manage(ManagedAppState::default());
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap();
}

// Access in commands
#[tauri::command]
fn get_demo_state(state: State<'_, ManagedAppState>) -> DemoState {
    let state = state.lock().unwrap();
    state.demo_state.clone()
}

// Access with Manager trait (for threads/events)
fn on_window_event(window: &Window, _event: &WindowEvent) {
    let app_handle = window.app_handle();
    let state = app_handle.state::<ManagedAppState>();
    let mut state = state.lock().unwrap();
    // Modify state...
}
```

**Key Points:**
- Use `Mutex<T>` for interior mutability (not `Arc<Mutex<T>>` - Tauri handles Arc)
- Type aliases prevent mismatching types (`State<AppState>` vs `State<Mutex<AppState>>`)
- Use `Manager::state()` for access outside commands
- Standard library `Mutex` is preferred over async `Mutex` unless holding across await points

#### **Reference Integration**
When adapting code from `/relaivant/`:
1. Copy function structure and logic
2. Simplify authentication (skip for demo)
3. Replace Supabase calls with dummy data
4. Maintain same state management patterns

#### **Component Structure**
```typescript
// Example component pattern
interface DemoComponentProps {
  demoData: DemoDataType;
  onAction: (action: string) => void;
}

export const DemoComponent: React.FC<DemoComponentProps> = ({ demoData, onAction }) => {
  // Simple, functional implementation
  return (
    <div>
      <h2>{demoData.title}</h2>
      <button onClick={() => onAction('next')}>Next Step</button>
    </div>
  );
};
```

### 🚀 **Success Criteria**
- Complete user journey from pre-meeting → post-meeting
- Real audio transcription with 2-speaker detection
- AI recommendations during live meeting
- Smooth window transitions (compact ↔ full screen)
- Auto-screenshot functionality working
- Post-meeting review integration

---

## Quick Reference Commands

### **Development**
```bash
cd /Users/wkhan/Desktop/Development/rel_10_01_25/rel-demo
npm run dev          # Start demo app
npm run tauri dev    # Start with Tauri backend
```

### **Key Demo Actions**
1. `startMeetingPrep()` - Trigger pre-meeting view
2. `detectZoomStart()` - macOS process detection for Zoom.app launch
3. `startTranscription()` - Begin dual-channel audio (mic + system audio via ScreenCaptureKit)
4. `generateAIResponse()` - Get Gemini recommendations
5. `captureScreenshot()` - Auto-screenshot via macOS ScreenCaptureKit
6. `showPostMeeting()` - Display review link
7. `openFullReview()` - Launch full screen analysis

### **macOS-Specific Demo Features**
- **Native Window Behavior:** Proper macOS window management and overlay positioning
- **System Integration:** Native process monitoring for Zoom detection
- **Audio Separation:** Distinct capture of microphone vs system audio streams
- **Permission Handling:** Graceful handling of macOS privacy permissions

---

## 🆕 **Recent Feature Implementations**

### **Window Transition System for In-Meeting State (Latest)**
Implemented intelligent window management that creates separate views for different meeting states:

#### **Backend Implementation (Rust)**
- `transition_to_meeting_window()` - Closes current compact window and creates new in-meeting window with different content
- Enhanced `window_monitor.rs` - Updated meeting detection logic to trigger window transitions instead of just emitting events
- Window URL routing to `/in-meeting` when Zoom becomes focused during meeting time

#### **Frontend Implementation (React)**
- `InMeetingView.tsx` - New component with dashboard view containing hyperlinks for:
  - **Transcript**: Real-time conversation transcript with speaker identification
  - **Recommendation**: AI-powered meeting suggestions and action items
  - **Analytics**: Meeting performance metrics, speaking time, word counts
  - **Sentiment**: Real-time emotional intelligence and mood tracking
- Integrated routing system that handles `/in-meeting` and sub-routes like `/in-meeting/transcript`
- Enhanced `App.tsx` routing to support in-meeting view navigation

#### **Enhanced Meeting Detection Logic**
- **Window Transition on Zoom Focus**: When meeting time arrives and Zoom is focused, system now:
  1. Closes existing pre-meeting compact window
  2. Creates new compact window pointing to `/in-meeting` route
  3. Displays navigation dashboard with four main tools
- **Fallback Handling**: If window transition fails, falls back to previous event emission system
- **Seamless User Experience**: No manual intervention required - automatic transition based on meeting state

#### **User Interface Features**
- **Navigation Dashboard**: Clean grid layout with four main tools (Transcript, Recommendation, Analytics, Sentiment)
- **Sub-page Views**: Each tool has dedicated view with back navigation to main dashboard
- **Real-time Data Display**: Live timestamps, meeting duration, participant information
- **Visual Indicators**: Status indicators, progress bars, color-coded metrics
- **Responsive Design**: Optimized for 450x600px compact window dimensions

### **"Use Last Settings" Feature**
Implemented automated demo configuration saving/loading for improved user experience:

#### **Backend Implementation (Rust)**
- `save_demo_settings()` - Saves configuration and AI content to `demo-data/demo-configs.json`
- `load_demo_settings()` - Loads previously saved settings
- `check_demo_settings_exists()` - Checks for existing saved configurations

#### **Frontend Implementation (React)**
- Checkbox UI at top of configuration page (appears only when previous settings exist)
- Automatic configuration and AI content loading when checkbox is selected
- Auto-save functionality when starting demo
- Seamless integration with existing state management

#### **File Structure**
```json
// demo-data/demo-configs.json
{
  "demo_configuration": { /* DemoConfiguration object */ },
  "ai_content": { /* Generated AI analysis */ },
  "saved_at": "2025-10-01T10:30:00Z"
}
```

### **Enhanced AI Integration**
- **Structured JSON Output:** Gemini API configured with `response_mime_type: "application/json"`
- **Response Schema:** Enforced JSON structure for consistent AI responses
- **Fallback Parsing:** `extract_json_from_response()` helper for markdown-wrapped JSON
- **Enhanced Prompts:** Discovery call logic with public information source attribution

### **Window Management System**
- **Compact Window Functionality:** 450x600px always-on-top windows for demo mode
- **Window Transitions:** Seamless flow from main config window to compact demo window
- **State Management:** Proper handling of window state transitions and demo flow

### **Error Resolution**
- Fixed "Not in configuration state" error by correcting command execution order in `start_demo`
- Improved error handling throughout the demo workflow
- Enhanced logging and debugging capabilities

---
**Remember:** This is a demo to showcase capabilities. Focus on the complete user experience flow rather than production-ready code.