# Audio Framework Testing Application

A simplified Tauri application for testing audio capture functionality on macOS, featuring two distinct approaches to audio handling.

## 📋 Overview

This application provides a clean interface to test and compare two different audio capture methods:

1. **Saqib** - AudioCapture.framework testing
2. **Cpal Rust** - Browser-based microphone recording

## 🚀 Quick Start

### Prerequisites
- **Node.js** (v16 or later)
- **Rust** (latest stable)
- **macOS** (required for AudioCapture.framework)

### Installation
```bash
# Clone the repository
git clone <repository-url>
cd rel-demo

# Install dependencies
npm install

# Install Tauri CLI (if not already installed)
npm install -g @tauri-apps/cli
```

### Development
```bash
# Run in development mode
npm run tauri dev
```

### Production Build
```bash
# Build the application
npm run tauri build

# The built app will be available at:
# src-tauri/target/release/bundle/macos/rel-demo.app
```

## 📱 Application Pages

### 🧪 Saqib (AudioCapture Framework Testing)
Tests the native AudioCapture.framework integration for capturing audio from running applications.

**Features:**
- **Request Audio Permission** - Check/request AudioCapture framework permissions
- **Request Microphone Permission** - Trigger macOS microphone permission via cpal
- **Get Capturable Apps** - List all running applications available for audio capture
- **App Selection** - Click to select a specific app for testing
- **Test Audio Capture** - Test framework functionality with the selected app

**Workflow:**
1. Click "Get Capturable Apps" to load running applications
2. Select an app from the list by clicking on it
3. Click "Test Audio Capture" to test with the selected app
4. View detailed responses about permission status and capture readiness

### 🦀 Cpal Rust (Browser Recording)
Tests direct microphone recording using browser MediaRecorder API.

**Features:**
- **Start Recording** - Begin microphone capture
- **Stop Recording** - End recording session
- **Audio Playback** - Play back recorded audio
- **Recording Info** - View duration, file size, and format details
- **Clear** - Remove current recording

**Workflow:**
1. Click "Start Recording" to begin capture
2. Speak into your microphone
3. Click "Stop Recording" when finished
4. Use the audio player to listen to your recording
5. Click "Clear" to remove and start over

## 🔧 AudioCapture Framework Integration

### Framework Location
The AudioCapture.framework is stored in:
```
src-tauri/AudioCapture.framework/
├── AudioCapture                 # Main binary
├── Info.plist                  # Framework metadata
├── Headers/
│   └── AudioCaptureFFI.h       # C header for FFI
└── Modules/
    └── module.modulemap        # Swift module map
```

### Integration Method
The framework is integrated through several key components:

#### 1. FFI Bindings (`src-tauri/src/audio_capture_ffi.rs`)
```rust
// FFI declarations matching AudioCaptureFFI.h
extern "C" {
    fn request_audio_permission() -> c_int;
    fn list_running_apps() -> *const c_char;
    // ... other framework functions
}
```

#### 2. Tauri Commands (`src-tauri/src/audio_capture_commands.rs`)
```rust
#[command]
pub async fn request_audio_permission() -> Result<String, String> {
    let status = request_permission();
    // Convert C enum to Rust string
}
```

#### 3. Build Configuration (`src-tauri/build.rs`)
```rust
// Link the framework during compilation
println!("cargo:rustc-link-lib=framework=AudioCapture");
println!("cargo:rustc-link-search=framework=AudioCapture.framework");
```

### macOS Permissions Integration

#### Info.plist Configuration
The app includes proper macOS permission declarations:

**File:** `src-tauri/Info.plist`
```xml
<key>NSMicrophoneUsageDescription</key>
<string>This application requires microphone access for audio capture functionality.</string>
```

#### Entitlements Configuration  
**File:** `src-tauri/Entitlements.plist`
```xml
<key>com.apple.security.device.audio-input</key>
<true/>
<key>com.apple.security.device.microphone</key>
<true/>
```

#### Tauri Bundle Configuration
**File:** `src-tauri/tauri.conf.json`
```json
{
  "bundle": {
    "macOS": {
      "frameworks": ["AudioCapture.framework"],
      "entitlements": "Entitlements.plist"
    }
  }
}
```

### Permission Flow
1. **Framework Check** - AudioCapture.framework checks its own permissions
2. **cpal Trigger** - Browser/cpal access triggers system permission dialog  
3. **Info.plist Message** - Custom message appears in permission dialog
4. **Entitlements** - Proper entitlements allow microphone access
5. **Permission Status** - Framework reports current permission state

## 🛠 Technical Architecture

### Frontend (React + TypeScript)
- **App.tsx** - Main application with navigation
- **AudioTestView.tsx** - Saqib page with framework testing
- **AudioRecordingView.tsx** - Cpal Rust page with browser recording
- **TauriService.ts** - Service layer for Tauri command invocation

### Backend (Rust + Tauri)
- **lib.rs** - Main Tauri application setup
- **audio_capture_ffi.rs** - FFI bindings to AudioCapture.framework
- **audio_capture_commands.rs** - Tauri commands for frontend
- **audio_capture.rs** - Basic initialization

### Key Dependencies
- **Frontend:** React 19, TypeScript, Tailwind CSS
- **Backend:** Tauri 2.x, cpal (for microphone access)
- **Framework:** AudioCapture.framework (custom native framework)

## 🚨 Important Notes

### Development vs Production
- **Development mode** may not always trigger macOS permission dialogs
- **Production builds** (.app bundles) properly show permission requests
- Use `npm run tauri build` and test the .app bundle for full permission testing

### macOS Compatibility
- **macOS only** - AudioCapture.framework is macOS-specific
- **Permissions required** - Both microphone and audio input entitlements needed
- **System Preferences** - Users can manually grant permissions in System Preferences → Privacy & Security → Microphone

### Framework Limitations
- **Unknown status** is normal for first-time permission requests
- **Active usage** may be required to trigger permission dialogs
- **Bundle requirements** - Proper Info.plist and entitlements are essential

## 📝 Usage Tips

1. **First run** - Permission status may show "unknown" until actively requested
2. **App selection** - Select apps with active audio for better testing results
3. **Production testing** - Always test permission flows in built .app bundles
4. **System integration** - Check System Preferences if permissions seem denied

## 🔍 Troubleshooting

### Permission Issues
- Build and test the production .app bundle
- Check System Preferences → Privacy & Security → Microphone
- Ensure Info.plist and Entitlements.plist are properly configured

### Framework Loading
- Verify AudioCapture.framework is in the correct directory
- Check that build.rs properly links the framework
- Ensure framework architecture matches your system (Apple Silicon/Intel)

### Audio Capture
- Test with apps that have active audio streams
- Verify the selected app has the necessary audio permissions
- Check that the app isn't using exclusive audio access

---

**Built with ❤️ using Tauri, React, and AudioCapture.framework**