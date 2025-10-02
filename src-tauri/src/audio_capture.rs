//! Simple microphone transcription using kalosm
//! Based directly on the kalosm transcribe.rs example
//! Clean restart - October 1, 2025

use kalosm::sound::*;
use std::sync::{Arc, Mutex};
use tauri::{command, AppHandle, Emitter};
use serde::Serialize;
use tokio::sync::mpsc;
use chrono;

// Global state
static APP_HANDLE: Mutex<Option<AppHandle>> = Mutex::new(None);
static TRANSCRIPTION_SENDER: Mutex<Option<mpsc::UnboundedSender<String>>> = Mutex::new(None);
static WHISPER_MODEL: Mutex<Option<Arc<Whisper>>> = Mutex::new(None);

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

pub fn init_audio_capture(app_handle: AppHandle) {
    *APP_HANDLE.lock().unwrap() = Some(app_handle.clone());
    println!("🎤 Simple audio capture system initialized");
    println!("💡 Whisper Tiny model will be loaded on first meeting start");
}

// Preload the Whisper model at startup for fast meeting start
async fn preload_whisper_model() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("🔄 Preloading Whisper Tiny model at startup...");
    
    let model = Whisper::builder()
        .with_source(WhisperSource::Tiny)
        .build()
        .await?;
    
    *WHISPER_MODEL.lock().unwrap() = Some(Arc::new(model));
    println!("✅ Whisper Tiny model preloaded and ready!");
    Ok(())
}

#[command]
pub async fn preload_whisper_model_command() -> Result<String, String> {
    println!("🚀 Starting Whisper Tiny model preload...");
    
    // Check if already loaded
    {
        let model_opt = WHISPER_MODEL.lock().unwrap().clone();
        if model_opt.is_some() {
            println!("✅ Whisper model already preloaded");
            return Ok("Whisper model already preloaded".to_string());
        }
    }
    
    // Preload the model
    match preload_whisper_model().await {
        Ok(()) => {
            println!("🎯 Whisper Tiny model preloaded successfully!");
            Ok("Whisper Tiny model preloaded successfully".to_string())
        }
        Err(e) => {
            println!("❌ Failed to preload Whisper model: {}", e);
            Err(format!("Failed to preload Whisper model: {}", e))
        }
    }
}

#[command]
pub async fn start_audio_recording() -> Result<String, String> {
    println!("🎙️ Starting simple mic transcription...");
    
    // Create a channel for transcription results
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    *TRANSCRIPTION_SENDER.lock().unwrap() = Some(tx.clone());
    
    // Start the simple transcription task
    let app_handle = APP_HANDLE.lock().unwrap().clone();
    tokio::spawn(async move {
        if let Err(e) = start_simple_transcription(tx).await {
            println!("❌ Transcription error: {}", e);
        }
    });
    
    // Start listening for transcription results
    tokio::spawn(async move {
        let mut segment_id = 1u32;
        println!("📥 Transcription receiver started, waiting for segments...");
        
        while let Some(text) = rx.recv().await {
            println!("📨 Received transcription from channel: '{}'", text);
            
            if !text.trim().is_empty() {
                let segment = TranscriptSegment {
                    id: segment_id,
                    speaker: "User".to_string(),
                    text: text.clone(),
                    timestamp: chrono::Utc::now().to_rfc3339(),
                    confidence: 0.9,
                    start_time: chrono::Utc::now().timestamp() as f64,
                    end_time: chrono::Utc::now().timestamp() as f64 + 1.0,
                };
                
                println!("🎤 Final transcription output: {}", text);
                
                // Emit to frontend
                if let Some(app) = app_handle.as_ref() {
                    println!("📡 Emitting transcript-segment to frontend");
                    let _ = app.emit("transcript-segment", &segment);
                } else {
                    println!("⚠️ No app handle available to emit segment");
                }
                
                segment_id += 1;
            } else {
                println!("🔇 Received empty text from channel, skipping");
            }
        }
        
        println!("📪 Transcription receiver stopped");
    });
    
    // Emit recording started event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-started", ());
    }
    
    Ok("Simple mic transcription started".to_string())
}

#[command]
pub async fn stop_audio_recording() -> Result<String, String> {
    // Close the transcription channel
    *TRANSCRIPTION_SENDER.lock().unwrap() = None;
    
    // Emit recording stopped event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-stopped", ());
    }
    
    Ok("Simple mic transcription stopped".to_string())
}

#[command]
pub async fn get_transcript() -> Result<Vec<TranscriptSegment>, String> {
    // For now, return empty since we're streaming directly to frontend
    Ok(vec![])
}

#[command]
pub async fn clear_transcript() -> Result<String, String> {
    Ok("Transcript cleared".to_string())
}

#[command]
pub async fn list_audio_devices() -> Result<String, String> {
    Ok("Simple mic input (default device)".to_string())
}

#[command]
pub async fn test_whisper_model() -> Result<String, String> {
    println!("🧪 Testing simple Whisper Tiny model loading...");
    
    match Whisper::builder()
        .with_source(WhisperSource::Tiny)
        .build()
        .await {
        Ok(_model) => {
            println!("✅ Simple Whisper Tiny model loaded successfully");
            Ok("Simple Whisper Tiny model test successful".to_string())
        }
        Err(e) => {
            println!("❌ Simple Whisper Tiny model test failed: {}", e);
            Err(format!("Simple Whisper Tiny model test failed: {}", e))
        }
    }
}

async fn start_simple_transcription(tx: mpsc::UnboundedSender<String>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("🎬 Meeting started - beginning audio capture...");
    
    // Check if model is already preloaded, if not preload it now
    let model = {
        let model_opt = WHISPER_MODEL.lock().unwrap().clone();
        if let Some(model) = model_opt {
            println!("⚡ Using preloaded Whisper model");
            model
        } else {
            println!("🔄 Preloading Whisper Tiny model now...");
            if let Err(e) = preload_whisper_model().await {
                println!("❌ Failed to preload model: {}", e);
                return Err(e);
            }
            // Try to get the model again
            WHISPER_MODEL.lock().unwrap().clone().expect("Model should be loaded")
        }
    };
    
    // Start microphone capture
    println!("🎤 Starting microphone input...");
    let mic = MicInput::default();
    let mic_stream = mic.stream();
    println!("🔊 Microphone stream created");
    
    // For now, just use microphone - we'll add system audio later with proper CPAL integration
    println!("🎤 Using microphone audio only (system audio coming in next iteration)");
    
    // Transcribe the microphone audio stream
    println!("🔄 Starting transcription stream...");
    let mut text_stream = mic_stream.transcribe((*model).clone());
    println!("📝 Transcription stream ready, waiting for audio...");
    
    // Process transcription results
    let mut segment_count = 0;
    while let Some(text) = text_stream.next().await {
        segment_count += 1;
        let transcribed_text = text.text().to_string();
        println!("🎯 Received transcription segment #{}: '{}'", segment_count, transcribed_text);
        
        if !transcribed_text.trim().is_empty() {
            println!("📤 Sending non-empty transcription: '{}'", transcribed_text);
            if let Err(_) = tx.send(transcribed_text) {
                println!("📡 Transcription channel closed, stopping");
                break;
            }
        } else {
            println!("🔇 Empty transcription segment, skipping");
        }
    }
    
    println!("🔚 Audio capture stopped after {} segments", segment_count);
    Ok(())
}