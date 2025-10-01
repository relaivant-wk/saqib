//! Real-time audio capture and transcription for meeting recordings
//! Captures microphone and system audio in 0.5s chunks, transcribes with Whisper in 5s windows

use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use hound::{WavSpec, WavWriter};
use serde::{Deserialize, Serialize};
use tauri::{command, AppHandle, Emitter};
use whisper_rs::{WhisperContext, WhisperContextParameters};

// Audio capture configuration
const CHUNK_DURATION_MS: u64 = 500; // 0.5 second chunks
const TRANSCRIPTION_WINDOW_CHUNKS: usize = 10; // 5 seconds (10 * 0.5s)
const TARGET_SAMPLE_RATE: u32 = 16000; // 16kHz for Whisper
const TARGET_CHANNELS: u16 = 1; // Mono
const TEMP_DIR: &str = "../temp_audio"; // Outside src-tauri to avoid triggering rebuilds

// Global state for audio capture
static RECORDING_STATE: Lazy<Mutex<RecordingState>> = Lazy::new(|| Mutex::new(RecordingState::new()));
static APP_HANDLE: Lazy<Mutex<Option<AppHandle>>> = Lazy::new(|| Mutex::new(None));

use once_cell::sync::Lazy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub id: u32,
    pub speaker: String, // "Speaker A" (mic) or "Speaker B" (system)
    pub text: String,
    pub timestamp: String,
    pub confidence: f32,
    pub start_time: f64,
    pub end_time: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioChunk {
    pub id: u32,
    pub source: String, // "microphone" or "system"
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
    whisper_context: Option<WhisperContext>,
}

impl RecordingState {
    fn new() -> Self {
        Self {
            is_recording: Arc::new(AtomicBool::new(false)),
            chunk_counter: Arc::new(AtomicU32::new(0)),
            mic_chunks: Arc::new(Mutex::new(VecDeque::new())),
            system_chunks: Arc::new(Mutex::new(VecDeque::new())),
            transcript_segments: Arc::new(Mutex::new(Vec::new())),
            whisper_context: None,
        }
    }
}

pub fn init_audio_capture(app_handle: AppHandle) {
    *APP_HANDLE.lock().unwrap() = Some(app_handle);
    
    // Create temp directory for audio chunks
    if let Err(e) = fs::create_dir_all(TEMP_DIR) {
        println!("Warning: Failed to create temp audio directory: {}", e);
    }
}

#[command]
pub async fn start_audio_recording() -> Result<String, String> {
    let mut state = RECORDING_STATE.lock().unwrap();
    
    if state.is_recording.load(Ordering::Relaxed) {
        return Err("Recording already in progress".to_string());
    }

    // Initialize Whisper context if not already done
    if state.whisper_context.is_none() {
        // Try to load Whisper model - use relative path from src-tauri directory
        let model_path = "../models/ggml-small-q5_1.bin"; // Path relative to src-tauri working directory
        match load_whisper_model(model_path) {
            Ok(ctx) => state.whisper_context = Some(ctx),
            Err(e) => return Err(format!("Failed to load Whisper model: {}", e)),
        }
    }

    state.is_recording.store(true, Ordering::Relaxed);
    
    // Start microphone capture
    start_microphone_capture(
        state.mic_chunks.clone(),
        state.is_recording.clone(),
        state.chunk_counter.clone(),
    )?;
    
    // Start system audio capture
    start_system_audio_capture(
        state.system_chunks.clone(),
        state.is_recording.clone(),
        state.chunk_counter.clone(),
    )?;
    
    // Start transcription processor
    start_transcription_processor(
        state.mic_chunks.clone(),
        state.system_chunks.clone(),
        state.transcript_segments.clone(),
        state.is_recording.clone(),
    );

    // Emit recording started event
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let _ = app.emit("recording-started", ());
    }

    Ok("Audio recording started".to_string())
}

#[command]
pub async fn stop_audio_recording() -> Result<String, String> {
    let state = RECORDING_STATE.lock().unwrap();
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
    let segments = state.transcript_segments.lock().unwrap();
    Ok(segments.clone())
}

#[command]
pub async fn clear_transcript() -> Result<String, String> {
    let state = RECORDING_STATE.lock().unwrap();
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
    
    result.push_str("🎤 INPUT DEVICES:\n");
    match host.input_devices() {
        Ok(devices) => {
            for (i, device) in devices.enumerate() {
                match device.name() {
                    Ok(name) => {
                        result.push_str(&format!("  {}: {}\n", i, name));
                        // Try to get supported configs
                        if let Ok(configs) = device.supported_input_configs() {
                            for config in configs.take(3) { // Show first 3 configs
                                result.push_str(&format!("    - {:?}\n", config));
                            }
                        }
                    }
                    Err(e) => result.push_str(&format!("  {}: Error getting name: {}\n", i, e)),
                }
            }
        }
        Err(e) => result.push_str(&format!("Error listing input devices: {}\n", e)),
    }
    
    result.push_str("\n🔊 OUTPUT DEVICES:\n");
    match host.output_devices() {
        Ok(devices) => {
            for (i, device) in devices.enumerate() {
                match device.name() {
                    Ok(name) => {
                        result.push_str(&format!("  {}: {}\n", i, name));
                    }
                    Err(e) => result.push_str(&format!("  {}: Error getting name: {}\n", i, e)),
                }
            }
        }
        Err(e) => result.push_str(&format!("Error listing output devices: {}\n", e)),
    }
    
    println!("{}", result);
    Ok(result)
}

#[command]
pub async fn test_model_loading() -> Result<String, String> {
    println!("🧪 Testing Whisper model loading...");
    let model_path = "../models/ggml-small-q5_1.bin";
    match load_whisper_model(model_path) {
        Ok(_) => {
            let msg = "✅ Model loaded successfully!";
            println!("{}", msg);
            Ok(msg.to_string())
        }
        Err(e) => {
            let msg = format!("❌ Failed to load model: {}", e);
            println!("{}", msg);
            Err(msg)
        }
    }
}

fn load_whisper_model(model_path: &str) -> Result<WhisperContext, Box<dyn std::error::Error>> {
    println!("🔍 Attempting to load Whisper model from: {}", model_path);
    
    // Check if file exists and get absolute path for debugging
    let path = std::path::Path::new(model_path);
    if !path.exists() {
        println!("❌ Model file does not exist at: {}", model_path);
        if let Ok(absolute_path) = path.canonicalize() {
            println!("🔍 Absolute path would be: {:?}", absolute_path);
        }
        println!("🔍 Current working directory: {:?}", std::env::current_dir());
        return Err(format!("Model file not found: {}", model_path).into());
    }
    
    println!("✅ Model file found, loading...");
    let ctx_params = WhisperContextParameters::default();
    let ctx = WhisperContext::new_with_params(model_path, ctx_params)?;
    println!("✅ Whisper model loaded successfully");
    Ok(ctx)
}

fn perform_whisper_transcription(samples: &[f32]) -> Result<String, String> {
    println!("🔍 Starting Whisper transcription for {} samples", samples.len());
    
    // Load Whisper model
    let model_path = "../models/ggml-small-q5_1.bin";
    let mut ctx_params = WhisperContextParameters::default();
    ctx_params.use_gpu(false); // Use CPU for stability
    
    let context = WhisperContext::new_with_params(model_path, ctx_params)
        .map_err(|e| format!("Failed to create WhisperContext: {}", e))?;

    let mut state = context.create_state()
        .map_err(|e| format!("Failed to create WhisperState: {}", e))?;

    // Configure transcription parameters for real-time processing
    let mut params = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_language(Some("en"));
    params.set_n_threads(2); // Use 2 threads for faster processing
    params.set_no_context(true); // Don't use previous context for real-time
    params.set_single_segment(true); // Expect single segment for 5s window
    
    // Run transcription
    state.full(params, samples)
        .map_err(|e| format!("Transcription failed: {}", e))?;

    // Extract transcription text
    let num_segments = state.full_n_segments();
    let mut transcription = String::new();
    
    for i in 0..num_segments {
        if let Some(segment) = state.get_segment(i) {
            if let Ok(text) = segment.to_str() {
                let cleaned_text = text.trim();
                // Skip empty, whitespace-only, or special tokens
                if !cleaned_text.is_empty() 
                    && !cleaned_text.chars().all(|c| c.is_whitespace())
                    && !(cleaned_text.starts_with('[') && cleaned_text.ends_with(']'))
                    && cleaned_text.len() > 1 {
                    
                    if !transcription.is_empty() {
                        transcription.push(' ');
                    }
                    transcription.push_str(cleaned_text);
                }
            }
        }
    }
    
    println!("✅ Transcription result: '{}'", transcription);
    Ok(transcription)
}

fn start_microphone_capture(
    chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    is_recording: Arc<AtomicBool>,
    chunk_counter: Arc<AtomicU32>,
) -> Result<(), String> {
    thread::spawn(move || {
        if let Err(e) = capture_audio_stream("microphone", chunks, is_recording, chunk_counter) {
            println!("Microphone capture error: {}", e);
        }
    });
    Ok(())
}

fn start_system_audio_capture(
    chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    is_recording: Arc<AtomicBool>,
    chunk_counter: Arc<AtomicU32>,
) -> Result<(), String> {
    thread::spawn(move || {
        match capture_audio_stream("system", chunks, is_recording, chunk_counter) {
            Ok(_) => println!("✅ System audio capture started successfully"),
            Err(e) => {
                println!("⚠️ System audio capture failed: {}", e);
                println!("ℹ️ Continuing with microphone-only. For system audio, you may need:");
                println!("   - BlackHole virtual audio driver");
                println!("   - Soundflower virtual audio device");
                println!("   - Or configure audio routing in System Preferences");
            }
        }
    });
    Ok(())
}

fn capture_audio_stream(
    source_type: &str,
    chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    is_recording: Arc<AtomicBool>,
    chunk_counter: Arc<AtomicU32>,
) -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    
    let (device, config) = match source_type {
        "microphone" => {
            let device = host.default_input_device()
                .ok_or("No default input device available")?;
            let config = device.default_input_config()?;
            (device, config)
        },
        "system" => {
            // Try to find system audio capture device
            println!("🔍 Looking for system audio capture device...");
            
            // First, try the default output device for loopback capability
            if let Some(output_device) = host.default_output_device() {
                if let Ok(name) = output_device.name() {
                    println!("🔍 Checking output device for loopback: {}", name);
                }
                
                // Check if output device supports input (loopback)
                if let Ok(config) = output_device.default_input_config() {
                    println!("✅ Output device supports loopback input");
                    (output_device, config)
                } else {
                    println!("⚠️ Output device doesn't support loopback");
                    find_system_audio_input_device(&host)?
                }
            } else {
                println!("❌ No default output device found");
                find_system_audio_input_device(&host)?
            }
        },
        _ => return Err("Invalid source type".into()),
    };

    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    
    println!("Starting {} capture: {}Hz, {} channels", source_type, sample_rate, channels);

    let samples_per_chunk = (TARGET_SAMPLE_RATE as u64 * CHUNK_DURATION_MS / 1000) as usize;
    let chunk_buffer = Arc::new(Mutex::new(Vec::<f32>::new()));
    
    let chunk_buffer_clone = chunk_buffer.clone();
    let chunks_clone = chunks.clone();
    let is_recording_clone = is_recording.clone();
    let chunk_counter_clone = chunk_counter.clone();
    let source_type_string = source_type.to_string();

    // Create audio processing callback
    let err_fn = |err| eprintln!("Audio stream error: {}", err);
    
    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &config.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                process_audio_samples(
                    data,
                    &chunk_buffer_clone,
                    &chunks_clone,
                    &is_recording_clone,
                    &chunk_counter_clone,
                    &source_type_string,
                    samples_per_chunk,
                    sample_rate,
                    channels,
                );
            },
            err_fn,
            None,
        )?,
        SampleFormat::I16 => device.build_input_stream(
            &config.into(),
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                let float_data: Vec<f32> = data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                process_audio_samples(
                    &float_data,
                    &chunk_buffer_clone,
                    &chunks_clone,
                    &is_recording_clone,
                    &chunk_counter_clone,
                    &source_type_string,
                    samples_per_chunk,
                    sample_rate,
                    channels,
                );
            },
            err_fn,
            None,
        )?,
        _ => return Err("Unsupported sample format".into()),
    };

    stream.play()?;
    
    // Keep stream alive while recording
    while is_recording.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(100));
    }
    
    Ok(())
}

fn process_audio_samples(
    data: &[f32],
    chunk_buffer: &Arc<Mutex<Vec<f32>>>,
    chunks: &Arc<Mutex<VecDeque<AudioChunk>>>,
    is_recording: &Arc<AtomicBool>,
    chunk_counter: &Arc<AtomicU32>,
    source_type: &str,
    samples_per_chunk: usize,
    original_sample_rate: u32,
    original_channels: u16,
) {
    if !is_recording.load(Ordering::Relaxed) {
        return;
    }

    let mut buffer = chunk_buffer.lock().unwrap();
    
    // Convert to mono and resample to 16kHz
    let mono_data = convert_to_mono(data, original_channels);
    let resampled_data = resample_audio(&mono_data, original_sample_rate, TARGET_SAMPLE_RATE);
    
    buffer.extend_from_slice(&resampled_data);
    
    // Check if we have enough samples for a chunk
    while buffer.len() >= samples_per_chunk {
        let chunk_samples: Vec<f32> = buffer.drain(..samples_per_chunk).collect();
        
        // Normalize audio
        let normalized_samples = normalize_audio(chunk_samples);
        
        // Save chunk to WAV file
        let chunk_id = chunk_counter.fetch_add(1, Ordering::Relaxed);
        let file_path = format!("{}/{}_{}.wav", TEMP_DIR, source_type, chunk_id);
        
        if let Ok(_) = save_wav_chunk(&normalized_samples, &file_path) {
            let chunk = AudioChunk {
                id: chunk_id,
                source: source_type.to_string(),
                file_path,
                timestamp: SystemTime::now(),
                samples: normalized_samples,
            };
            
            let mut chunks_queue = chunks.lock().unwrap();
            chunks_queue.push_back(chunk);
            
            // Keep only recent chunks to prevent memory issues
            while chunks_queue.len() > TRANSCRIPTION_WINDOW_CHUNKS * 2 {
                if let Some(old_chunk) = chunks_queue.pop_front() {
                    // Delete old WAV file
                    let _ = fs::remove_file(&old_chunk.file_path);
                }
            }
        }
    }
}

fn convert_to_mono(data: &[f32], channels: u16) -> Vec<f32> {
    if channels == 1 {
        return data.to_vec();
    }
    
    let mut mono_data = Vec::with_capacity(data.len() / channels as usize);
    for chunk in data.chunks(channels as usize) {
        let sum: f32 = chunk.iter().sum();
        mono_data.push(sum / channels as f32);
    }
    mono_data
}

fn resample_audio(data: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if from_rate == to_rate {
        return data.to_vec();
    }
    
    // Simple linear interpolation resampling
    let ratio = from_rate as f64 / to_rate as f64;
    let output_len = (data.len() as f64 / ratio) as usize;
    let mut output = Vec::with_capacity(output_len);
    
    for i in 0..output_len {
        let src_index = i as f64 * ratio;
        let src_index_floor = src_index.floor() as usize;
        let src_index_ceil = (src_index.ceil() as usize).min(data.len() - 1);
        
        if src_index_floor == src_index_ceil {
            output.push(data[src_index_floor]);
        } else {
            let fraction = src_index - src_index_floor as f64;
            let interpolated = data[src_index_floor] * (1.0 - fraction as f32) + 
                             data[src_index_ceil] * fraction as f32;
            output.push(interpolated);
        }
    }
    
    output
}

fn normalize_audio(mut samples: Vec<f32>) -> Vec<f32> {
    if samples.is_empty() {
        return samples;
    }
    
    // Find peak amplitude
    let peak = samples.iter().map(|&s| s.abs()).fold(0.0, f32::max);
    
    // Apply normalization if needed
    if peak > 0.001 && peak < 0.8 {
        let gain = 0.8 / peak;
        for sample in &mut samples {
            *sample *= gain;
        }
    }
    
    samples
}

fn save_wav_chunk(samples: &[f32], file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let spec = WavSpec {
        channels: TARGET_CHANNELS,
        sample_rate: TARGET_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    
    let mut writer = WavWriter::create(file_path, spec)?;
    
    for &sample in samples {
        let sample_i16 = (sample * i16::MAX as f32) as i16;
        writer.write_sample(sample_i16)?;
    }
    
    writer.finalize()?;
    Ok(())
}

fn start_transcription_processor(
    mic_chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    system_chunks: Arc<Mutex<VecDeque<AudioChunk>>>,
    transcript_segments: Arc<Mutex<Vec<TranscriptSegment>>>,
    is_recording: Arc<AtomicBool>,
) {
    thread::spawn(move || {
        let mut segment_id = 0u32;
        
        // Load Whisper model once for this processor thread
        let model_path = "../models/ggml-small-q5_1.bin";
        let mut ctx_params = WhisperContextParameters::default();
        ctx_params.use_gpu(false);
        
        let context = match WhisperContext::new_with_params(model_path, ctx_params) {
            Ok(ctx) => {
                println!("✅ Transcription processor: Whisper model loaded");
                Some(ctx)
            }
            Err(e) => {
                println!("❌ Transcription processor: Failed to load Whisper model: {}", e);
                None
            }
        };
        
        while is_recording.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(CHUNK_DURATION_MS * 10)); // Process every 5 seconds
            
            if let Some(ref whisper_context) = context {
                // Process microphone chunks
                process_transcription_window_with_context(&mic_chunks, &transcript_segments, "Speaker A", &mut segment_id, whisper_context);
                
                // Process system audio chunks  
                process_transcription_window_with_context(&system_chunks, &transcript_segments, "Speaker B", &mut segment_id, whisper_context);
                
                // Emit transcript update event
                if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
                    if let Ok(segments) = transcript_segments.lock() {
                        let _ = app.emit("transcript-updated", segments.clone());
                    }
                }
            } else {
                // Fallback to placeholder if Whisper fails
                thread::sleep(Duration::from_millis(5000));
            }
        }
        
        println!("🔚 Transcription processor stopped");
    });
}

fn process_transcription_window(
    chunks: &Arc<Mutex<VecDeque<AudioChunk>>>,
    transcript_segments: &Arc<Mutex<Vec<TranscriptSegment>>>,
    speaker: &str,
    segment_id: &mut u32,
) {
    let chunks_queue = chunks.lock().unwrap();
    
    if chunks_queue.len() >= TRANSCRIPTION_WINDOW_CHUNKS {
        // Get the last 10 chunks (5 seconds)
        let window_chunks: Vec<_> = chunks_queue
            .iter()
            .rev()
            .take(TRANSCRIPTION_WINDOW_CHUNKS)
            .collect();
        
        // Combine audio samples from window
        let mut combined_samples = Vec::new();
        for chunk in &window_chunks {
            combined_samples.extend_from_slice(&chunk.samples);
        }
        
        // Perform real Whisper transcription
        if !combined_samples.is_empty() && combined_samples.len() > 1600 { // Minimum samples for transcription
            match perform_whisper_transcription(&combined_samples) {
                Ok(transcription_text) => {
                    if !transcription_text.trim().is_empty() {
                        let timestamp = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap()
                            .as_secs();
                        
                        let segment = TranscriptSegment {
                            id: *segment_id,
                            speaker: speaker.to_string(),
                            text: transcription_text,
                            timestamp: format!("{}", timestamp),
                            confidence: 0.85, // Whisper doesn't provide confidence, using default
                            start_time: timestamp as f64,
                            end_time: timestamp as f64 + 5.0,
                        };
                        
                        println!("🎤 {} transcribed: {}", speaker, segment.text);
                        transcript_segments.lock().unwrap().push(segment);
                        *segment_id += 1;
                    }
                }
                Err(e) => {
                    println!("⚠️ Transcription failed for {}: {}", speaker, e);
                }
            }
        }
    }
}

fn process_transcription_window_with_context(
    chunks: &Arc<Mutex<VecDeque<AudioChunk>>>,
    transcript_segments: &Arc<Mutex<Vec<TranscriptSegment>>>,
    speaker: &str,
    segment_id: &mut u32,
    whisper_context: &WhisperContext,
) {
    let chunks_queue = chunks.lock().unwrap();
    
    if chunks_queue.len() >= TRANSCRIPTION_WINDOW_CHUNKS {
        // Get the last 10 chunks (5 seconds)
        let window_chunks: Vec<_> = chunks_queue
            .iter()
            .rev()
            .take(TRANSCRIPTION_WINDOW_CHUNKS)
            .collect();
        
        // Combine audio samples from window
        let mut combined_samples = Vec::new();
        for chunk in &window_chunks {
            combined_samples.extend_from_slice(&chunk.samples);
        }
        
        // Perform real Whisper transcription with provided context
        if !combined_samples.is_empty() && combined_samples.len() > 1600 { // Minimum samples for transcription
            match perform_whisper_transcription_with_context(&combined_samples, whisper_context) {
                Ok(transcription_text) => {
                    if !transcription_text.trim().is_empty() {
                        let timestamp = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap()
                            .as_secs();
                        
                        let segment = TranscriptSegment {
                            id: *segment_id,
                            speaker: speaker.to_string(),
                            text: transcription_text,
                            timestamp: format!("{}", timestamp),
                            confidence: 0.85,
                            start_time: timestamp as f64,
                            end_time: timestamp as f64 + 5.0,
                        };
                        
                        println!("🎤 {} transcribed: {}", speaker, segment.text);
                        transcript_segments.lock().unwrap().push(segment);
                        *segment_id += 1;
                    }
                }
                Err(e) => {
                    println!("⚠️ Transcription failed for {}: {}", speaker, e);
                }
            }
        }
    }
}

fn perform_whisper_transcription_with_context(samples: &[f32], context: &WhisperContext) -> Result<String, String> {
    println!("🔍 Starting Whisper transcription for {} samples (with shared context)", samples.len());
    
    let mut state = context.create_state()
        .map_err(|e| format!("Failed to create WhisperState: {}", e))?;

    // Configure transcription parameters for real-time processing
    let mut params = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_language(Some("en"));
    params.set_n_threads(2);
    params.set_no_context(true);
    params.set_single_segment(true);
    
    // Run transcription
    state.full(params, samples)
        .map_err(|e| format!("Transcription failed: {}", e))?;

    // Extract transcription text
    let num_segments = state.full_n_segments();
    let mut transcription = String::new();
    
    for i in 0..num_segments {
        if let Some(segment) = state.get_segment(i) {
            if let Ok(text) = segment.to_str() {
                let cleaned_text = text.trim();
                // Skip empty, whitespace-only, or special tokens
                if !cleaned_text.is_empty() 
                    && !cleaned_text.chars().all(|c| c.is_whitespace())
                    && !(cleaned_text.starts_with('[') && cleaned_text.ends_with(']'))
                    && cleaned_text.len() > 1 {
                    
                    if !transcription.is_empty() {
                        transcription.push(' ');
                    }
                    transcription.push_str(cleaned_text);
                }
            }
        }
    }
    
    println!("✅ Transcription result: '{}'", transcription);
    Ok(transcription)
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
    println!("   2. Or install Soundflower virtual audio driver");
    println!("   3. Set up Multi-Output Device in Audio MIDI Setup");
    println!("   4. Route system audio through the virtual device");
    
    let device = host.default_input_device()
        .ok_or("No fallback input device available")?;
    let config = device.default_input_config()?;
    Ok((device, config))
}
