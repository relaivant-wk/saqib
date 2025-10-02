//! BACKUP: Complex kalosm transcription attempt before starting fresh
//! This backup contains the complex approach with in-memory WAV creation and rodio decoder
//! Created: October 1, 2025 - Before starting simple mic input approach
/*
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU32, Ordering}};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};
use std::fs;
use tauri::{command, AppHandle};
use serde::Serialize;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SupportedStreamConfig};

// kalosm for streaming transcription with built-in confidence
use kalosm::sound::*;
use rodio;

const CHUNK_DURATION_MS: u64 = 500; // 0.5 seconds
const TARGET_SAMPLE_RATE: u32 = 16000; // 16kHz for Whisper
const TEMP_DIR: &str = "/tmp/audio_chunks";

// Advanced audio processing thresholds 
const MICROPHONE_BASE_RMS_THRESHOLD: f32 = 0.005; // Lower threshold for microphone sensitivity
const SYSTEM_AUDIO_RMS_THRESHOLD: f32 = 0.002; // Lower threshold for system audio
const AUDIO_SIMILARITY_THRESHOLD: f32 = 0.6; // Correlation threshold for detecting echo
const TRANSCRIPTION_WINDOW_CHUNKS: usize = 3; // 1.5 seconds window
const SYSTEM_AUDIO_PRIORITY_WINDOW: u64 = 2000; // 2 seconds priority window

// Global state management
static RECORDING_STATE: Mutex<Option<RecordingState>> = Mutex::new(None);
static APP_HANDLE: Mutex<Option<AppHandle>> = Mutex::new(None);

#[derive(Clone, Debug, Serialize)]
pub struct TranscriptSegment {
    pub id: u32,
    pub speaker: String,
    pub text: String,
    pub timestamp: String,
    pub confidence: f64,
    pub start_time: f64,
    pub end_time: f64,
}

// Word-level confidence tracking for advanced filtering
#[derive(Clone, Debug)]
struct WordConfidence {
    word: String,
    confidence: f32,
    start_time: f32,
    end_time: f32,
}

// Speaker word tracking for intelligent deduplication
#[derive(Clone, Debug)]
struct SpeakerWordTracker {
    speaker_a_words: Vec<(String, f32, SystemTime)>, // (word, confidence, timestamp)
    speaker_b_words: Vec<(String, f32, SystemTime)>,
}

impl SpeakerWordTracker {
    fn new() -> Self {
        Self {
            speaker_a_words: Vec::new(),
            speaker_b_words: Vec::new(),
        }
    }

    fn add_words(&mut self, words: Vec<(String, f32, SystemTime)>, speaker: &str) {
        let target_vec = match speaker {
            "Speaker A" => &mut self.speaker_a_words,
            "Speaker B" => &mut self.speaker_b_words,
            _ => return,
        };

        // Add new words and keep only recent ones (last 30 seconds)
        let current_time = SystemTime::now();
        target_vec.extend(words);
        target_vec.retain(|(_, _, timestamp)| {
            if let Ok(elapsed) = current_time.duration_since(*timestamp) {
                elapsed.as_secs() < 30
            } else {
                false
            }
        });
    }

    fn get_best_transcription(&self) -> String {
        // Combine all recent words from both speakers with confidence weighting
        let mut all_words: Vec<(String, f32, SystemTime, String)> = Vec::new();

        for (word, confidence, timestamp) in &self.speaker_a_words {
            all_words.push((word.clone(), *confidence, *timestamp, "Speaker A".to_string()));
        }

        for (word, confidence, timestamp) in &self.speaker_b_words {
            all_words.push((word.clone(), *confidence, *timestamp, "Speaker B".to_string()));
        }

        // Sort by timestamp and filter by confidence
        all_words.sort_by_key(|(_, _, timestamp, _)| *timestamp);
        
        all_words
            .into_iter()
            .filter(|(_, confidence, _, _)| *confidence > 0.5)
            .map(|(word, _, _, _)| word)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Clone, Debug)]
pub struct AudioChunk {
    pub id: u32,
    pub source: String,
    pub file_path: String,
    pub timestamp: SystemTime,
    pub samples: Vec<f32>,
}

struct RecordingState {
    is_recording: Arc<AtomicBool>,
    chunk_counter: Arc<AtomicU32>,
    mic_chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    system_chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    transcript_segments: Arc<Mutex<Vec<TranscriptSegment>>>,
    whisper_model: Option<Whisper>,
    last_system_audio_time: Arc<Mutex<Option<SystemTime>>>,
}

impl RecordingState {
    fn new() -> Self {
        Self {
            is_recording: Arc::new(AtomicBool::new(false)),
            chunk_counter: Arc::new(AtomicU32::new(0)),
            mic_chunks: Arc::new(Mutex::new(VecDeque::new())),
            system_chunks: Arc::new(Mutex::new(VecDeque::new())),
            transcript_segments: Arc::new(Mutex::new(Vec::new())),
            whisper_model: None,
            last_system_audio_time: Arc::new(Mutex::new(None)),
        }
    }
}

pub fn init_audio_capture(app_handle: AppHandle) {
    *APP_HANDLE.lock().unwrap() = Some(app_handle);
    
    // Create temp directory for audio chunks
    if let Err(e) = fs::create_dir_all(TEMP_DIR) {
        println!("⚠️ Warning: Could not create temp directory: {}", e);
    }
    
    // Initialize recording state
    *RECORDING_STATE.lock().unwrap() = Some(RecordingState::new());
    
    println!("🎤 Audio capture system initialized");
}

#[command]
pub async fn start_audio_recording() -> Result<String, String> {
    println!("🎙️ Starting audio recording...");
    
    // Check if Whisper model needs to be loaded
    {
        let mut state_guard = RECORDING_STATE.lock().unwrap();
        let state = state_guard.as_mut().ok_or("Audio capture not initialized")?;
        
        if state.whisper_model.is_none() {
            drop(state_guard); // Release lock before async operation
            
            let model_path = "../models/ggml-small-q5_1.bin";
            let model = load_whisper_model(model_path).await
                .map_err(|e| format!("Failed to load Whisper model: {}", e))?;
            
            let mut state_guard = RECORDING_STATE.lock().unwrap();
            let state = state_guard.as_mut().ok_or("Audio capture not initialized")?;
            state.whisper_model = Some(model);
        }
    }

    let mut state = RECORDING_STATE.lock().unwrap();
    let state = state.as_mut().ok_or("Audio capture not initialized")?;
    
    if state.is_recording.load(Ordering::Relaxed) {
        return Ok("Recording already in progress".to_string());
    }
    
    state.is_recording.store(true, Ordering::Relaxed);
    
    // Start microphone capture
    if let Err(e) = start_microphone_capture(
        state.mic_chunks.clone(),
        state.is_recording.clone(),
        state.chunk_counter.clone(),
    ) {
        state.is_recording.store(false, Ordering::Relaxed);
        return Err(format!("Failed to start microphone capture: {}", e));
    }
    
    // Start system audio capture (BlackHole)
    if let Err(e) = start_system_capture(
        state.system_chunks.clone(),
        state.is_recording.clone(),
        state.chunk_counter.clone(),
    ) {
        println!("⚠️ Warning: System audio capture failed: {}", e);
        // Continue anyway with just microphone
    }
    
    // Start transcription processor
    start_transcription_processor(
        state.mic_chunks.clone(),
        state.system_chunks.clone(),
        state.transcript_segments.clone(),
        state.is_recording.clone(),
        state.last_system_audio_time.clone(),
    );
    
    // Emit recording started event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-started", ());
    }
    
    Ok("Audio recording started".to_string())
}

#[command]
pub async fn stop_audio_recording() -> Result<String, String> {
    let mut state = RECORDING_STATE.lock().unwrap();
    let state = state.as_mut().ok_or("Audio capture not initialized")?;
    
    state.is_recording.store(false, Ordering::Relaxed);
    
    // Emit recording stopped event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-stopped", ());
    }
    
    Ok("Audio recording stopped".to_string())
}

#[command]
pub async fn get_transcript() -> Result<Vec<TranscriptSegment>, String> {
    let state = RECORDING_STATE.lock().unwrap();
    let state = state.as_ref().ok_or("Audio capture not initialized")?;
    let segments = state.transcript_segments.lock().unwrap();
    Ok(segments.clone())
}

#[command]
pub async fn clear_transcript() -> Result<String, String> {
    let state = RECORDING_STATE.lock().unwrap();
    let state = state.as_ref().ok_or("Audio capture not initialized")?;
    let mut segments = state.transcript_segments.lock().unwrap();
    segments.clear();
    
    // Clear audio chunk buffers
    state.mic_chunks.lock().unwrap().clear();
    state.system_chunks.lock().unwrap().clear();
    
    Ok("Transcript cleared".to_string())
}

#[command]
pub async fn list_audio_devices() -> Result<String, String> {
    let host = cpal::default_host();
    let mut result = String::new();
    
    result.push_str("=== Input Devices ===\n");
    if let Ok(devices) = host.input_devices() {
        for (i, device) in devices.enumerate() {
            if let Ok(name) = device.name() {
                result.push_str(&format!("{}: {}\n", i, name));
            }
        }
    }
    
    result.push_str("\n=== Output Devices ===\n");
    if let Ok(devices) = host.output_devices() {
        for (i, device) in devices.enumerate() {
            if let Ok(name) = device.name() {
                result.push_str(&format!("{}: {}\n", i, name));
            }
        }
    }
    
    Ok(result)
}

#[command]
pub async fn test_whisper_model() -> Result<String, String> {
    println!("🧪 Testing Whisper model loading...");
    let model_path = "../models/ggml-small-q5_1.bin";
    
    match load_whisper_model(model_path).await {
        Ok(_model) => {
            println!("✅ Whisper model loaded successfully");
            Ok("Whisper model test successful".to_string())
        }
        Err(e) => {
            println!("❌ Whisper model test failed: {}", e);
            Err(format!("Whisper model test failed: {}", e))
        }
    }
}

async fn load_whisper_model(_model_path: &str) -> Result<Whisper, Box<dyn std::error::Error + Send + Sync>> {
    println!("🔍 Loading kalosm Whisper model...");
    
    let whisper_model = Whisper::new()
        .await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
    
    println!("✅ kalosm Whisper model loaded successfully");
    Ok(whisper_model)
}

async fn perform_kalosm_transcription(samples: &[f32], _whisper_model: &Whisper) -> Result<String, String> {
    println!("🔍 Kalosm transcription with {} samples from existing audio stream", samples.len());
    
    // Create a new whisper model for transcription
    match Whisper::new().await {
        Ok(model) => {
            // Convert our f32 samples into a rodio Source that kalosm can use
            use rodio::{Decoder, Source};
            use std::io::Cursor;
            
            // Convert samples to i16 PCM data (standard WAV format)
            let pcm_data: Vec<i16> = samples.iter()
                .map(|&sample| (sample * 32767.0).clamp(-32768.0, 32767.0) as i16)
                .collect();
            
            // Create a simple WAV header + data in memory
            let mut wav_data = Vec::new();
            
            // Simple WAV header for 16kHz mono 16-bit PCM
            wav_data.extend_from_slice(b"RIFF");
            wav_data.extend_from_slice(&((pcm_data.len() * 2 + 36) as u32).to_le_bytes());
            wav_data.extend_from_slice(b"WAVE");
            wav_data.extend_from_slice(b"fmt ");
            wav_data.extend_from_slice(&16u32.to_le_bytes()); // format chunk size
            wav_data.extend_from_slice(&1u16.to_le_bytes());  // PCM format
            wav_data.extend_from_slice(&1u16.to_le_bytes());  // mono
            wav_data.extend_from_slice(&(TARGET_SAMPLE_RATE as u32).to_le_bytes()); // sample rate
            wav_data.extend_from_slice(&(TARGET_SAMPLE_RATE as u32 * 2).to_le_bytes()); // byte rate
            wav_data.extend_from_slice(&2u16.to_le_bytes());  // block align
            wav_data.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
            wav_data.extend_from_slice(b"data");
            wav_data.extend_from_slice(&(pcm_data.len() * 2).to_le_bytes());
            
            // Add PCM data
            for sample in pcm_data {
                wav_data.extend_from_slice(&sample.to_le_bytes());
            }
            
            // Create a cursor from our in-memory WAV data
            let cursor = Cursor::new(wav_data);
            
            // Use rodio's Decoder to create a proper Source from the cursor
            match Decoder::new(cursor) {
                Ok(source) => {
                    // Now we have a proper Source that kalosm can use
                    let mut transcription = model.transcribe(source);
                    
                    // Collect the transcription segments
                    let mut result_text = String::new();
                    while let Some(segment) = transcription.next().await {
                        let text = segment.text();
                        if !text.trim().is_empty() {
                            result_text.push_str(text);
                            result_text.push(' ');
                        }
                    }
                    
                    if !result_text.trim().is_empty() {
                        println!("✅ Kalosm stream transcription: {}", result_text.trim());
                        Ok(result_text.trim().to_string())
                    } else {
                        Ok("".to_string())
                    }
                }
                Err(e) => {
                    Err(format!("Failed to decode audio data: {}", e))
                }
            }
        }
        Err(e) => {
            Err(format!("Failed to create whisper model: {}", e))
        }
    }
}

// ... rest of the implementation with all the complex audio processing logic
// (truncated for backup - full implementation exists in working directory)
// --- IGNORE ---
*/