//! Kalosm transcription with segment timing
//! Using kalosm's ChunkedTranscriptionTask.timestamped() for segment timing
//! Clean restart - October 1, 2025

use kalosm::sound::*;
use kalosm::sound::AsyncSourceTranscribeExt; // Extension trait for .transcribe() on streams
// Additional streaming / VAD extension traits for low-latency chunking
use kalosm::sound::{VoiceActivityDetectorExt, VoiceActivityStreamExt, TranscribeChunkedAudioStreamExt};
use kalosm::sound::rodio::buffer::SamplesBuffer; // For manual windowed fallback
use futures_util::StreamExt; // For .next() on transcription streams
use std::sync::{Arc, Mutex};
use tauri::{command, AppHandle, Emitter};
use serde::Serialize;
use tokio::sync::mpsc;
use chrono;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, SystemTime};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;

// Global state
static APP_HANDLE: Mutex<Option<AppHandle>> = Mutex::new(None);
static WHISPER_MODEL: Mutex<Option<Arc<Whisper>>> = Mutex::new(None);
static SYSTEM_WHISPER_MODEL: Mutex<Option<Arc<Whisper>>> = Mutex::new(None);
static SYSTEM_AUDIO_RECORDING: AtomicBool = AtomicBool::new(false);

// System audio configuration
const SYSTEM_AUDIO_SAMPLE_RATE: u32 = 16000; // Match Whisper requirements
const SYSTEM_AUDIO_CHANNELS: u16 = 1; // Mono

// System audio chunk for combining with microphone
#[derive(Clone, Debug)]
struct SystemAudioChunk {
    samples: Vec<f32>,
    timestamp: SystemTime,
    rms: f32,
}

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

// Preload the Whisper models at startup for fast meeting start
async fn preload_whisper_model() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("🔄 Preloading Whisper Tiny models...");
    
    // Preload microphone model (kalosm)
    let mic_model = Whisper::builder()
        .with_source(WhisperSource::Tiny)
        .with_language(Some(WhisperLanguage::English))
        .build()
        .await?;
    
    *WHISPER_MODEL.lock().unwrap() = Some(Arc::new(mic_model));
    println!("✅ Microphone Whisper model preloaded");
    
    // Preload system audio model
    let system_model = Whisper::builder()
        .with_source(WhisperSource::Tiny)
        .with_language(Some(WhisperLanguage::English))
        .build()
        .await?;
    
    *SYSTEM_WHISPER_MODEL.lock().unwrap() = Some(Arc::new(system_model));
    println!("✅ System audio Whisper model preloaded");
    
    println!("🎯 All Whisper models ready!");
    Ok(())
}

#[command]
pub async fn preload_whisper_model_command() -> Result<String, String> {
    println!("🚀 Starting Whisper model preload...");
    
    // Check if already loaded
    {
        let mic_model = WHISPER_MODEL.lock().unwrap().clone();
        let sys_model = SYSTEM_WHISPER_MODEL.lock().unwrap().clone();
        if mic_model.is_some() && sys_model.is_some() {
            println!("✅ All Whisper models already preloaded");
            return Ok("All Whisper models already preloaded".to_string());
        }
    }
    
    // Preload all models
    match preload_whisper_model().await {
        Ok(()) => {
            println!("🎯 All Whisper models preloaded successfully!");
            Ok("All Whisper models preloaded successfully".to_string())
        }
        Err(e) => {
            println!("❌ Failed to preload Whisper models: {}", e);
            Err(format!("Failed to preload Whisper models: {}", e))
        }
    }
}

// Update the transcription sender to handle segments with timing
static TRANSCRIPTION_SEGMENT_SENDER: Mutex<Option<mpsc::UnboundedSender<(f64, f64, String, String)>>> = Mutex::new(None);

#[command]
pub async fn start_audio_recording() -> Result<String, String> {
    println!("🎙️ Starting simple mic transcription with segment timing...");
    
    // Create a channel for segment-based transcription results
    let (segment_tx, mut segment_rx) = mpsc::unbounded_channel::<(f64, f64, String, String)>();
    *TRANSCRIPTION_SEGMENT_SENDER.lock().unwrap() = Some(segment_tx.clone());
    
    // Start the simple transcription task
    let app_handle = APP_HANDLE.lock().unwrap().clone();
    tokio::spawn(async move {
        if let Err(e) = start_simple_transcription_with_timing(segment_tx).await {
            println!("❌ Transcription error: {}", e);
        }
    });
    
    // Start listening for transcription segments with timing
    tokio::spawn(async move {
        let mut segment_counter = 1u32;
        
        println!("📥 Segment receiver started, waiting for timed segments...");
        
        while let Some((start_time, end_time, text, speaker_prefix)) = segment_rx.recv().await {
            println!("📨 Received segment: {:.2}s-{:.2}s: '{}'", start_time, end_time, text);
            
            if !text.trim().is_empty() {
                let current_speaker = if speaker_prefix.starts_with("[SYSTEM]") { 
                    "System".to_string() 
                } else { 
                    "User".to_string() 
                };
                
                // Clean the text (remove [SYSTEM] prefix)
                let clean_text = if speaker_prefix.starts_with("[SYSTEM]") {
                    text.clone() // text is already cleaned in the processing
                } else {
                    text.clone()
                };
                
                // Create segment with real Whisper timing
                let now = chrono::Utc::now();
                let segment = TranscriptSegment {
                    id: segment_counter,
                    speaker: current_speaker.clone(),
                    text: clean_text.clone(),
                    timestamp: now.to_rfc3339(),
                    confidence: 0.9,
                    start_time,
                    end_time,
                };
                
                println!("🎤 New timed segment (ID: {}, {:.2}s-{:.2}s, Speaker: {}): {}", 
                         segment.id, start_time, end_time, segment.speaker, clean_text);
                
                // Emit to frontend
                if let Some(app) = app_handle.as_ref() {
                    println!("📡 Emitting timed transcript-segment to frontend");
                    let _ = app.emit("transcript-segment", &segment);
                } else {
                    println!("⚠️ No app handle available to emit segment");
                }
                
                segment_counter += 1; // Always increment for next segment
            } else {
                println!("🔇 Received empty segment, skipping");
            }
        }
        
        println!("📪 Segment receiver stopped");
    });
    
    // Emit recording started event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-started", ());
    }
    
    Ok("Simple mic transcription started".to_string())
}

#[command]
pub async fn stop_audio_recording() -> Result<String, String> {
    // Close the transcription channels
    *TRANSCRIPTION_SEGMENT_SENDER.lock().unwrap() = None;
    
    // Emit recording stopped event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-stopped", ());
    }
    
    Ok("Simple mic transcription with timing stopped".to_string())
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

async fn start_simple_transcription_with_timing(
    segment_tx: mpsc::UnboundedSender<(f64, f64, String, String)>
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("🎬 Meeting started - beginning audio capture with segment timing...");
    
    // Check if model is already preloaded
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
            WHISPER_MODEL.lock().unwrap().clone().expect("Model should be loaded")
        }
    };
    
    // Start system audio capture (for speaker detection)
    SYSTEM_AUDIO_RECORDING.store(true, Ordering::Relaxed);
    let system_chunks = match start_system_audio_capture_for_timing(segment_tx.clone()) {
        Ok(chunks) => {
            println!("✅ System audio capture for timing started");
            Some(chunks)
        }
        Err(e) => {
            println!("⚠️ System audio unavailable: {}", e);
            println!("🎤 Continuing with microphone-only");
            None
        }
    };
    
    println!("🎤 Starting microphone input (VAD rechunk low-latency mode)...");
    let mic = MicInput::default();

    // Build a voice-activity driven rechunked stream to force small segments (~1.4s max)
    // If any of these extension calls fail to compile due to version differences, we will need a manual window fallback.
    use futures_util::StreamExt;
    use tokio::time::{timeout, Duration};

    // Build streams separately so we can tap into intermediate stages for diagnostics
    let raw_stream = mic.stream();
    println!("🟢 Mic stream created");
    let vad_stage = raw_stream.voice_activity_stream();
    println!("🟢 VAD probability stream created");
    let rechunked = vad_stage.rechunk_voice_activity();
    println!("🟢 VAD rechunker stream created");

    // Wrap rechunk + transcribe + timestamped
    println!("🔄 Starting chunked transcription over VAD stream (timestamped)...");
    let mut chunk_stream = rechunked.transcribe((*model).clone()).timestamped();

    // Fallback timer: if we don't get first segment within 5s, we abort and switch strategy
    let fallback_deadline = Duration::from_secs(5);
    let mut first_segment_obtained = false;

    let mut segment_index: u32 = 0;
    let start_wall = std::time::Instant::now();
    while let Some(seg) = {
        // Apply timeout only until first segment obtained
        if first_segment_obtained {
            chunk_stream.next().await
        } else {
            match timeout(fallback_deadline, chunk_stream.next()).await {
                Ok(item) => item,
                Err(_) => {
                    println!("⛔ No VAD-transcribed segment within {:?}; falling back to manual windowed segmentation", fallback_deadline);
                    return fallback_windowed_manual((*model).clone(), system_chunks, segment_tx).await;
                }
            }
        }
    } {
        let text = seg.text();
        if text.trim().is_empty() { continue; }
        segment_index += 1;
        let start_time = seg.start();
        let end_time = start_time + seg.duration();
        let confidence = seg.confidence();
        if segment_index == 1 {
            let first_latency = start_wall.elapsed();
            println!("⏱️ First segment latency: {:?} (model start {:.2}s to {:.2}s)", first_latency, start_time, end_time);
            first_segment_obtained = true;
        }
        // Emit partial immediately (same as final here because segment is short)
        if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
            let _ = app.emit("transcript-partial", &text.to_string());
        }
        let speaker_prefix = if let Some(ref sys_chunks) = system_chunks {
            if has_recent_system_audio(sys_chunks) { "[SYSTEM]".to_string() } else { "".to_string() }
        } else { "".to_string() };
        println!("📤 VAD segment #{} {:.2}s-{:.2}s (conf {:.2}): '{}'", segment_index, start_time, end_time, confidence, text);
        if let Err(_) = segment_tx.send((start_time, end_time, text.to_string(), speaker_prefix)) {
            println!("📡 Segment channel closed, stopping");
            break;
        }
    }
    println!("🔚 VAD rechunk transcription loop finished ({} segments)", segment_index);
    
    // Stop system audio capture
    SYSTEM_AUDIO_RECORDING.store(false, Ordering::Relaxed);
    println!("🔚 Audio capture with timing stopped after {} segments", segment_index);
    Ok(())
}

// Helper function to check for recent system audio
fn has_recent_system_audio(system_chunks: &Arc<Mutex<VecDeque<SystemAudioChunk>>>) -> bool {
    let chunks_guard = system_chunks.lock().unwrap();
    chunks_guard.iter()
        .rev()
        .take(10)
        .any(|chunk| {
            chunk.rms > 0.005 && 
            SystemTime::now().duration_since(chunk.timestamp).unwrap_or_default().as_secs() < 2
        })
}

// Updated system audio capture function (placeholder for now)
fn start_system_audio_capture_for_timing(
    _segment_tx: mpsc::UnboundedSender<(f64, f64, String, String)>
) -> Result<Arc<Mutex<VecDeque<SystemAudioChunk>>>, String> {
    // For now, use the existing system audio capture
    // In a full implementation, this would be updated to work with segment timing
    let (dummy_tx, _) = mpsc::unbounded_channel::<String>();
    start_system_audio_capture(dummy_tx)
}

// Fallback: manual windowed segmentation accumulating raw samples into fixed-duration buffers
async fn fallback_windowed_manual(
    model: Whisper,
    system_chunks: Option<Arc<Mutex<VecDeque<SystemAudioChunk>>>>,
    segment_tx: mpsc::UnboundedSender<(f64, f64, String, String)>
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use futures_util::StreamExt;
    use tokio::time::Instant;
    const SAMPLE_RATE: u32 = 16000; // Target whisper sample rate
    const CHANNELS: u16 = 1;
    const WINDOW_MS: u64 = 900; // <1s windows for faster first output
    let target_samples: usize = (SAMPLE_RATE as u128 * WINDOW_MS as u128 / 1000) as usize;
    println!("🔁 Fallback: starting manual windowed segmentation ({} ms)", WINDOW_MS);
    let mic = MicInput::default();
    let mut stream = mic.stream();
    let mut buffer: Vec<f32> = Vec::with_capacity(target_samples + SAMPLE_RATE as usize);
    let mut index: u32 = 0;
    let start_wall = Instant::now();
    while let Some(sample) = stream.next().await {
        buffer.push(sample);
        if buffer.len() >= target_samples {
            // Build a SamplesBuffer (<rodio::Source>) from collected samples
            let window_samples = std::mem::take(&mut buffer);
            let sbuf = SamplesBuffer::new(CHANNELS, SAMPLE_RATE, window_samples.clone());
            let mut task = sbuf.transcribe(model.clone()).timestamped();
            while let Some(seg) = task.next().await {
                let text = seg.text();
                if text.trim().is_empty() { continue; }
                index += 1;
                let st = seg.start();
                let et = st + seg.duration();
                if index == 1 { println!("⏱️ (fallback-window) first segment latency: {:?} ({:.2}s-{:.2}s)", start_wall.elapsed(), st, et); }
                let speaker_prefix = if let Some(ref sys) = system_chunks {
                    if has_recent_system_audio(sys) { "[SYSTEM]".to_string() } else { "".to_string() }
                } else { "".to_string() };
                println!("📤 (fallback-window) segment #{} {:.2}s-{:.2}s: '{}'", index, st, et, text);
                if let Err(_) = segment_tx.send((st, et, text.to_string(), speaker_prefix)) { break; }
            }
            // Reuse vector memory
            buffer = window_samples; // now empty after take; reuse capacity
            buffer.clear();
        }
    }
    println!("🔚 Fallback manual windowed transcription finished ({} segments)", index);
    Ok(())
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
    
    // Start system audio capture
    SYSTEM_AUDIO_RECORDING.store(true, Ordering::Relaxed);
    let system_chunks = match start_system_audio_capture(tx.clone()) {
        Ok(chunks) => {
            println!("✅ System audio capture with transcription started");
            Some(chunks)
        }
        Err(e) => {
            println!("⚠️ System audio unavailable: {}", e);
            println!("🎤 Continuing with microphone-only");
            None
        }
    };
    
    // Start microphone capture with kalosm
    println!("🎤 Starting microphone input...");
    let mic = MicInput::default();
    let mic_stream = mic.stream();
    println!("🔊 Microphone stream created");
    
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
        
        // Enhance with system audio detection
        let enhanced_text = if let Some(ref sys_chunks) = system_chunks {
            enhance_transcription_with_system_audio(&transcribed_text, sys_chunks)
        } else {
            transcribed_text.clone()
        };
        
        if !enhanced_text.trim().is_empty() {
            println!("📤 Sending transcription: '{}'", enhanced_text);
            if let Err(_) = tx.send(enhanced_text) {
                println!("📡 Transcription channel closed, stopping");
                break;
            }
        } else {
            println!("🔇 Empty transcription segment, skipping");
        }
    }
    
    // Stop system audio capture
    SYSTEM_AUDIO_RECORDING.store(false, Ordering::Relaxed);
    println!("🔚 Audio capture stopped after {} segments", segment_count);
    Ok(())
}

fn enhance_transcription_with_system_audio(
    transcription: &str,
    system_chunks: &Arc<Mutex<VecDeque<SystemAudioChunk>>>,
) -> String {
    // Check if there's recent system audio activity
    let chunks_guard = system_chunks.lock().unwrap();
    let recent_system_audio = chunks_guard.iter()
        .rev()
        .take(10) // Check last 10 chunks
        .any(|chunk| {
            chunk.rms > 0.005 && // Significant system audio
            SystemTime::now().duration_since(chunk.timestamp).unwrap_or_default().as_secs() < 2
        });
    
    if recent_system_audio && !transcription.trim().is_empty() {
        // Add indicator that system audio was detected
        format!("[SYSTEM] {}", transcription)
    } else {
        transcription.to_string()
    }
}

// System audio capture functions
fn start_system_audio_capture(tx: mpsc::UnboundedSender<String>) -> Result<Arc<Mutex<VecDeque<SystemAudioChunk>>>, String> {
    let system_chunks = Arc::new(Mutex::new(VecDeque::<SystemAudioChunk>::new()));
    let chunks_clone = system_chunks.clone();
    let tx_clone = tx.clone();
    
    thread::spawn(move || {
        if let Err(e) = capture_system_audio_stream(chunks_clone, tx_clone) {
            println!("⚠️ System audio capture failed: {}", e);
            println!("ℹ️ Continuing with microphone-only. For system audio:");
            println!("   - Install BlackHole: https://github.com/ExistentialAudio/BlackHole");
            println!("   - Set up Multi-Output Device in Audio MIDI Setup");
        }
    });
    
    Ok(system_chunks)
}

fn capture_system_audio_stream(
    chunks: Arc<Mutex<VecDeque<SystemAudioChunk>>>,
    tx: mpsc::UnboundedSender<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    
    println!("🔍 Looking for system audio capture device...");
    let (device, config) = find_system_audio_input_device(&host)?;
    
    let device_name = device.name().unwrap_or_else(|_| "Unknown".to_string());
    println!("🎵 Using system audio device: {}", device_name);
    
    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    
    println!("📊 System audio config: {}Hz, {} channels", sample_rate, channels);
    
    // Start system audio transcription task
    let chunks_clone = chunks.clone();
    let tx_clone = tx.clone();
    thread::spawn(move || {
        if let Err(e) = process_system_audio_transcription(chunks_clone, tx_clone) {
            println!("❌ System audio transcription error: {}", e);
        }
    });
    
    let err_fn = |err| {
        println!("❌ System audio stream error: {}", err);
    };
    
    let chunks_clone = chunks.clone();
    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &config.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                process_system_audio_samples(data, sample_rate, channels, &chunks_clone);
            },
            err_fn,
            None,
        )?,
        SampleFormat::I16 => device.build_input_stream(
            &config.into(),
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                let float_data: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                process_system_audio_samples(&float_data, sample_rate, channels, &chunks_clone);
            },
            err_fn,
            None,
        )?,
        SampleFormat::U16 => device.build_input_stream(
            &config.into(),
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
                let float_data: Vec<f32> = data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0).collect();
                process_system_audio_samples(&float_data, sample_rate, channels, &chunks_clone);
            },
            err_fn,
            None,
        )?,
        sample_format => return Err(format!("Unsupported sample format: {}", sample_format).into()),
    };
    
    stream.play()?;
    println!("✅ System audio capture stream started");
    
    // Keep the stream alive while recording
    while SYSTEM_AUDIO_RECORDING.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("🔚 System audio capture stopped");
    Ok(())
}

fn process_system_audio_samples(
    data: &[f32],
    sample_rate: u32,
    channels: u16,
    chunks: &Arc<Mutex<VecDeque<SystemAudioChunk>>>,
) {
    if data.is_empty() {
        return;
    }
    
    // Convert to mono if necessary
    let mono_samples: Vec<f32> = if channels == 1 {
        data.to_vec()
    } else {
        // Convert stereo to mono by averaging channels
        data.chunks(channels as usize)
            .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
            .collect()
    };
    
    // Resample to 16kHz if necessary
    let resampled_samples = if sample_rate != SYSTEM_AUDIO_SAMPLE_RATE {
        resample_audio(&mono_samples, sample_rate, SYSTEM_AUDIO_SAMPLE_RATE)
    } else {
        mono_samples
    };
    
    // Calculate RMS for volume detection
    let rms = calculate_rms(&resampled_samples);
    
    // Only process if there's actual audio content
    if rms > 0.001 { // Threshold for system audio
        let chunk = SystemAudioChunk {
            samples: resampled_samples,
            timestamp: SystemTime::now(),
            rms,
        };
        
        let mut chunks_guard = chunks.lock().unwrap();
        chunks_guard.push_back(chunk);
        
        // Keep only recent chunks (last 5 seconds)
        let max_chunks = (SYSTEM_AUDIO_SAMPLE_RATE as f32 / 1024.0 * 5.0) as usize;
        while chunks_guard.len() > max_chunks {
            chunks_guard.pop_front();
        }
    }
}

fn find_system_audio_input_device(host: &cpal::Host) -> Result<(cpal::Device, cpal::SupportedStreamConfig), Box<dyn std::error::Error>> {
    println!("🔍 Searching input devices for system audio loopback...");
    
    let input_devices: Vec<_> = host.input_devices()?.collect();
    println!("📱 Available input devices: {}", input_devices.len());
    
    for (i, device) in input_devices.iter().enumerate() {
        if let Ok(name) = device.name() {
            println!("  Device {}: {}", i, name);
            let name_lower = name.to_lowercase();
            
            // Look for devices that typically handle system audio loopback
            if name_lower.contains("stereo mix") || 
               name_lower.contains("loopback") ||
               name_lower.contains("what u hear") ||
               name_lower.contains("system audio") ||
               name_lower.contains("blackhole") ||
               name_lower.contains("soundflower") {
                println!("✅ Found potential system audio device: {}", name);
                if let Ok(config) = device.default_input_config() {
                    return Ok((device.clone(), config));
                }
            }
        }
    }
    
    // Last resort: use default input device with warning
    println!("⚠️ No dedicated system audio device found");
    println!("ℹ️ To capture system audio on macOS:");
    println!("   1. Install BlackHole: https://github.com/ExistentialAudio/BlackHole");
    println!("   2. Set up Multi-Output Device in Audio MIDI Setup");
    println!("   3. Route system audio through BlackHole");
    
    let device = host.default_input_device()
        .ok_or("No fallback input device available")?;
    let config = device.default_input_config()?;
    Ok((device, config))
}

fn calculate_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|&x| x * x).sum();
    (sum / samples.len() as f32).sqrt()
}

fn resample_audio(input: &[f32], input_rate: u32, output_rate: u32) -> Vec<f32> {
    if input_rate == output_rate {
        return input.to_vec();
    }
    
    let ratio = input_rate as f64 / output_rate as f64;
    let output_len = (input.len() as f64 / ratio) as usize;
    let mut output = Vec::with_capacity(output_len);
    
    for i in 0..output_len {
        let source_index = (i as f64 * ratio) as usize;
        if source_index < input.len() {
            output.push(input[source_index]);
        }
    }
    
    output
}

// System audio transcription processing
fn process_system_audio_transcription(
    chunks: Arc<Mutex<VecDeque<SystemAudioChunk>>>,
    tx: mpsc::UnboundedSender<String>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("🔄 Starting system audio transcription processor...");
    
    // Get the preloaded system audio model
    let model = {
        loop {
            if let Some(model) = SYSTEM_WHISPER_MODEL.lock().unwrap().clone() {
                println!("⚡ Using preloaded system audio Whisper model");
                break model;
            }
            // Wait for model to be preloaded
            thread::sleep(Duration::from_millis(500));
            if !SYSTEM_AUDIO_RECORDING.load(Ordering::Relaxed) {
                return Ok(());
            }
        }
    };
    
    let mut accumulated_samples = Vec::new();
    let target_samples = SYSTEM_AUDIO_SAMPLE_RATE as usize * 3; // 3 seconds of audio
    let mut last_transcription = SystemTime::now();
    
    while SYSTEM_AUDIO_RECORDING.load(Ordering::Relaxed) {
        // Collect audio chunks
        {
            let mut chunks_guard = chunks.lock().unwrap();
            while let Some(chunk) = chunks_guard.pop_front() {
                accumulated_samples.extend(chunk.samples);
            }
        }
        
        // Process when we have enough audio (3 seconds) or every 5 seconds
        let should_transcribe = accumulated_samples.len() >= target_samples ||
            SystemTime::now().duration_since(last_transcription).unwrap_or_default().as_secs() >= 5;
        
        if should_transcribe && !accumulated_samples.is_empty() {
            // Only transcribe if there's significant audio content
            let rms = calculate_rms(&accumulated_samples);
            if rms > 0.005 { // Higher threshold for system audio
                println!("🎵 Transcribing system audio chunk ({} samples, RMS: {:.4})", 
                         accumulated_samples.len(), rms);
                
                // Create audio input for Whisper - this is a simplified approach
                // In a real implementation, you'd need to convert samples to the format expected by the model
                if let Ok(transcription) = transcribe_audio_samples(&accumulated_samples, &model) {
                    if !transcription.trim().is_empty() {
                        let tagged_transcription = format!("[SYSTEM] {}", transcription);
                        println!("🔊 System audio transcription: {}", tagged_transcription);
                        
                        // Send to the same channel as microphone
                        if let Err(_) = tx.send(tagged_transcription) {
                            println!("📡 System transcription channel closed");
                            break;
                        }
                    }
                }
                
                last_transcription = SystemTime::now();
            }
            
            // Clear accumulated samples
            accumulated_samples.clear();
        }
        
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("🔚 System audio transcription processor stopped");
    Ok(())
}

// Simplified audio transcription for system audio chunks
// Note: This is a placeholder - actual implementation would need proper audio format conversion
fn transcribe_audio_samples(
    _samples: &[f32], 
    _model: &Arc<Whisper>
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // For now, skip system audio transcription until we implement proper audio format conversion
    // This prevents the placeholder text from appearing
    Err("System audio transcription not yet implemented".into())
}