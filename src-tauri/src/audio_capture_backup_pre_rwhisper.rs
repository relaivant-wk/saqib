//! Real-time audio capture and transcription for meeting recordings
//! Captures microphone and system audio in 0.5s chunks, transcribes with Whisper in 5s windows

use std::collections::{VecDeque, HashMap};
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
const TRANSCRIPTION_WINDOW_CHUNKS: usize = 6; // 3 seconds (6 * 0.5s) - shorter window for faster response
const TARGET_SAMPLE_RATE: u32 = 16000; // 16kHz for Whisper
const TARGET_CHANNELS: u16 = 1; // Mono
const TEMP_DIR: &str = "../temp_audio"; // Outside src-tauri to avoid triggering rebuilds

// Smart transcription thresholds
const MICROPHONE_BASE_RMS_THRESHOLD: f32 = 0.005; // Higher threshold for microphone to filter noise
const SYSTEM_AUDIO_RMS_THRESHOLD: f32 = 0.001; // Lower threshold for system audio
const AUDIO_SIMILARITY_THRESHOLD: f32 = 0.4; // Lower threshold = more aggressive similarity detection
const SYSTEM_AUDIO_PRIORITY_WINDOW: u64 = 3000; // 3 seconds - ignore mic when system audio was active recently
const SIMILARITY_CHECK_CHUNKS: usize = 5; // Check against last 5 system audio chunks

// Global state for audio capture
static RECORDING_STATE: Lazy<Mutex<RecordingState>> = Lazy::new(|| Mutex::new(RecordingState::new()));
static APP_HANDLE: Lazy<Mutex<Option<AppHandle>>> = Lazy::new(|| Mutex::new(None));

use once_cell::sync::Lazy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub id: u32,
    pub speaker: String,
    pub text: String,
    pub timestamp: String,
    pub confidence: f64,
    pub start_time: f64,
    pub end_time: f64,
}

// Word confidence tracking for better transcription accuracy
#[derive(Debug, Clone)]
struct WordConfidence {
    word: String,
    confidence: f32,
    timestamp: f64,
    count: u32,
}

// Speaker-specific word tracking
#[derive(Debug)]
struct SpeakerWordTracker {
    words_by_position: HashMap<usize, Vec<WordConfidence>>, // position -> word candidates
    last_update: SystemTime,
}

impl SpeakerWordTracker {
    fn new() -> Self {
        Self {
            words_by_position: HashMap::new(),
            last_update: SystemTime::now(),
        }
    }

    fn add_words(&mut self, words: Vec<(String, f32, f64)>) {
        // Clear old words if it's been too long
        if let Ok(elapsed) = SystemTime::now().duration_since(self.last_update) {
            if elapsed.as_secs() > 10 { // Reset after 10 seconds of inactivity
                self.words_by_position.clear();
            }
        }
        
        for (pos, (word, confidence, timestamp)) in words.into_iter().enumerate() {
            if confidence > 0.5 { // Only accept high-confidence words
                let word_confidence = WordConfidence {
                    word: word.clone(),
                    confidence,
                    timestamp,
                    count: 1,
                };
                
                let position_words = self.words_by_position.entry(pos).or_insert_with(Vec::new);
                
                // Check if this word already exists at this position
                if let Some(existing) = position_words.iter_mut().find(|w| w.word == word) {
                    existing.count += 1;
                    existing.confidence = (existing.confidence + confidence) / 2.0; // Average confidence
                } else {
                    position_words.push(word_confidence);
                }
            }
        }
        
        self.last_update = SystemTime::now();
    }

    fn get_best_transcription(&self) -> String {
        let mut result_words = Vec::new();
        
        // Get words in position order
        let mut positions: Vec<_> = self.words_by_position.keys().collect();
        positions.sort();
        
        for &pos in positions {
            if let Some(candidates) = self.words_by_position.get(pos) {
                // Find the word with highest count, and if tied, highest confidence
                let best_word = candidates.iter()
                    .filter(|w| w.count >= 2) // Only words that appeared at least twice
                    .max_by(|a, b| {
                        a.count.cmp(&b.count)
                            .then(a.confidence.partial_cmp(&b.confidence).unwrap_or(std::cmp::Ordering::Equal))
                    });
                
                if let Some(word) = best_word {
                    result_words.push(word.word.clone());
                }
            }
        }
        
        result_words.join(" ")
    }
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
            whisper_context: None,
            last_system_audio_time: Arc::new(Mutex::new(None)),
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
    last_system_audio_time: Arc<Mutex<Option<SystemTime>>>,
) {
    thread::spawn(move || {
        let mut segment_id = 0u32;
        
        // Word confidence trackers for each speaker
        let speaker_a_tracker = Arc::new(Mutex::new(SpeakerWordTracker::new()));
        let speaker_b_tracker = Arc::new(Mutex::new(SpeakerWordTracker::new()));
        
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
            thread::sleep(Duration::from_millis(CHUNK_DURATION_MS)); // Process every 0.5 seconds
            
            if let Some(ref whisper_context) = context {
                // Process system audio chunks first (priority)
                let _system_audio_active = process_transcription_window_with_context(
                    &system_chunks, 
                    &transcript_segments, 
                    "Speaker B", 
                    &mut segment_id, 
                    whisper_context,
                    &last_system_audio_time,
                    None, // No similarity check for system audio
                    &speaker_b_tracker,
                );
                
                // Process microphone chunks with smart filtering
                process_transcription_window_with_context(
                    &mic_chunks, 
                    &transcript_segments, 
                    "Speaker A", 
                    &mut segment_id, 
                    whisper_context,
                    &last_system_audio_time,
                    Some(&system_chunks), // Pass system chunks for similarity detection
                    &speaker_a_tracker,
                );
                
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
    last_system_audio_time: &Arc<Mutex<Option<SystemTime>>>,
    system_chunks_for_comparison: Option<&Arc<Mutex<VecDeque<AudioChunk>>>>,
    word_tracker: &Arc<Mutex<SpeakerWordTracker>>,
) -> bool {
    let chunks_queue = chunks.lock().unwrap();
    
    // Process with shorter windows for better real-time performance
    // Get the most recent chunk (0.5s) plus some context (total ~1.5s)
    let window_size = 3; // 1.5 seconds (3 * 0.5s chunks)
    
    if chunks_queue.len() >= window_size {
        // Get the most recent chunks for processing
        let window_chunks: Vec<_> = chunks_queue
            .iter()
            .rev()
            .take(window_size)
            .collect();
        
        // Combine audio samples from window
        let mut combined_samples = Vec::new();
        for chunk in &window_chunks {
            combined_samples.extend_from_slice(&chunk.samples);
        }
        
        // Perform real Whisper transcription with shorter windows
        if !combined_samples.is_empty() && combined_samples.len() > 800 { // Lower threshold for faster processing
            // Check if audio has meaningful content (not just silence)
            let rms = calculate_rms(&combined_samples);
            
            // Apply smart filtering based on speaker type
            let should_transcribe = if speaker == "Speaker A" { // Microphone
                // Apply dynamic noise threshold
                if rms < MICROPHONE_BASE_RMS_THRESHOLD {
                    return false;
                }
                
                // Check system audio priority (ignore mic when system audio was recent)
                if let Ok(last_time) = last_system_audio_time.lock() {
                    if let Some(last_time) = *last_time {
                        if let Ok(elapsed) = SystemTime::now().duration_since(last_time) {
                            if elapsed.as_millis() < SYSTEM_AUDIO_PRIORITY_WINDOW as u128 {
                                return false;
                            }
                        }
                    }
                }
                
                // Check for audio similarity (microphone picking up system audio)
                if let Some(system_chunks) = system_chunks_for_comparison {
                    let similarity = check_audio_similarity_to_system(&combined_samples, system_chunks);
                    if similarity > AUDIO_SIMILARITY_THRESHOLD {
                        return false;
                    }
                }
                
                // Additional heuristic: if microphone audio is very loud and system was recently active,
                // it's likely picking up speaker output
                if rms > 0.1 { // Very loud microphone
                    if let Ok(last_time) = last_system_audio_time.lock() {
                        if let Some(last_time) = *last_time {
                            if let Ok(elapsed) = SystemTime::now().duration_since(last_time) {
                                if elapsed.as_millis() < 1000 { // Within 1 second
                                    return false;
                                }
                            }
                        }
                    }
                }
                
                true
            } else { // System audio (Speaker B)
                // Lower threshold for system audio
                if rms > SYSTEM_AUDIO_RMS_THRESHOLD {
                    // Update last system audio time
                    if let Ok(mut last_time) = last_system_audio_time.lock() {
                        *last_time = Some(SystemTime::now());
                    }
                    true
                } else {
                    false
                }
            };
            
            if should_transcribe {
                // Extract word tokens with confidence instead of just transcribing
                match extract_word_tokens_with_confidence(&combined_samples, whisper_context) {
                    Ok(word_tokens) => {
                        if !word_tokens.is_empty() {
                            // Add words to the tracker
                            if let Ok(mut tracker) = word_tracker.lock() {
                                tracker.add_words(word_tokens);
                                
                                // Get the best transcription from accumulated words
                                let best_transcription = tracker.get_best_transcription();
                                
                                if !best_transcription.trim().is_empty() {
                                    let timestamp = SystemTime::now()
                                        .duration_since(UNIX_EPOCH)
                                        .unwrap()
                                        .as_secs();
                                    
                                    // Check if this transcription is significantly different from the last one
                                    let mut should_add = true;
                                    if let Ok(segments) = transcript_segments.lock() {
                                        if let Some(last_segment) = segments.iter().rev().find(|s| s.speaker == speaker) {
                                            let time_diff = timestamp - last_segment.start_time as u64;
                                            let text_similarity = calculate_text_similarity(&best_transcription, &last_segment.text);
                                            
                                            // Only update if significant time has passed or text is very different
                                            if time_diff < 3 && text_similarity > 0.7 {
                                                should_add = false;
                                            }
                                        }
                                    }
                                    
                                    if should_add {
                                        let segment = TranscriptSegment {
                                            id: *segment_id,
                                            speaker: speaker.to_string(),
                                            text: best_transcription.clone(),
                                            timestamp: format!("{}", timestamp),
                                            confidence: 0.85, // We'll calculate this based on word confidences later
                                            start_time: timestamp as f64,
                                            end_time: timestamp as f64 + 1.5,
                                        };
                                        
                                        println!("🎤 {} transcribed (word-tracked): {}", speaker, segment.text);
                                        transcript_segments.lock().unwrap().push(segment);
                                        *segment_id += 1;
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        println!("⚠️ Word token extraction failed for {}: {}", speaker, e);
                    }
                }
            }
        }
    }
    
    false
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

// Extract word-level tokens with confidence from Whisper
fn extract_word_tokens_with_confidence(samples: &[f32], context: &WhisperContext) -> Result<Vec<(String, f32, f64)>, String> {
    let mut state = context.create_state()
        .map_err(|e| format!("Failed to create WhisperState: {}", e))?;

    // Configure transcription parameters to get detailed token information
    let mut params = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(true); // Enable timestamps for token tracking
    params.set_language(Some("en"));
    params.set_n_threads(2);
    params.set_no_context(true);
    params.set_single_segment(true);
    
    // Run transcription
    state.full(params, samples)
        .map_err(|e| format!("Token extraction failed: {}", e))?;

    let mut word_tokens = Vec::new();
    let num_segments = state.full_n_segments();
    
    for i in 0..num_segments {
        if let Some(segment) = state.get_segment(i) {
            let num_tokens = state.full_n_tokens(i);
            
            for j in 0..num_tokens {
                if let Some(token_data) = state.get_token_data(i, j) {
                    let token_text = token_data.text().trim();
                    
                    // Skip special tokens and empty tokens
                    if !token_text.is_empty() 
                        && !token_text.starts_with('[')
                        && !token_text.starts_with('<')
                        && token_text.len() > 1 {
                        
                        let confidence = token_data.p(); // Token probability
                        let timestamp = token_data.t0() as f64 / 100.0; // Convert to seconds
                        
                        word_tokens.push((token_text.to_string(), confidence, timestamp));
                    }
                }
            }
        }
    }
    
    Ok(word_tokens)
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

// Helper function to calculate RMS (Root Mean Square) of audio samples
fn calculate_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    
    let sum: f32 = samples.iter().map(|&x| x * x).sum();
    (sum / samples.len() as f32).sqrt()
}

// Helper function to calculate text similarity between two strings
fn calculate_text_similarity(text1: &str, text2: &str) -> f32 {
    let text1_lower = text1.to_lowercase();
    let text2_lower = text2.to_lowercase();
    let words1: std::collections::HashSet<_> = text1_lower.split_whitespace().collect();
    let words2: std::collections::HashSet<_> = text2_lower.split_whitespace().collect();
    
    if words1.is_empty() && words2.is_empty() {
        return 1.0;
    }
    
    if words1.is_empty() || words2.is_empty() {
        return 0.0;
    }
    
    let intersection = words1.intersection(&words2).count();
    let union = words1.union(&words2).count();
    
    intersection as f32 / union as f32
}

// Helper function to calculate audio similarity between two sample arrays
fn calculate_audio_similarity(samples1: &[f32], samples2: &[f32]) -> f32 {
    if samples1.is_empty() || samples2.is_empty() {
        return 0.0;
    }
    
    let min_len = samples1.len().min(samples2.len());
    let samples1 = &samples1[..min_len];
    let samples2 = &samples2[..min_len];
    
    // Calculate multiple similarity metrics for better detection
    
    // 1. Pearson correlation coefficient
    let mean1: f32 = samples1.iter().sum::<f32>() / samples1.len() as f32;
    let mean2: f32 = samples2.iter().sum::<f32>() / samples2.len() as f32;
    
    let mut numerator = 0.0;
    let mut sum1_sq = 0.0;
    let mut sum2_sq = 0.0;
    
    for i in 0..min_len {
        let diff1 = samples1[i] - mean1;
        let diff2 = samples2[i] - mean2;
        numerator += diff1 * diff2;
        sum1_sq += diff1 * diff1;
        sum2_sq += diff2 * diff2;
    }
    
    let denominator = (sum1_sq * sum2_sq).sqrt();
    let correlation = if denominator == 0.0 {
        0.0
    } else {
        (numerator / denominator).abs()
    };
    
    // 2. Cross-correlation (shifted comparison)
    let mut max_cross_correlation = 0.0;
    let shift_range = (min_len / 10).min(800); // Check shifts up to 10% of length or 800 samples
    
    for shift in 0..shift_range {
        if shift >= min_len { break; }
        
        let shifted_len = min_len - shift;
        let samples1_shifted = &samples1[shift..];
        let samples2_shifted = &samples2[..shifted_len];
        
        let mut cross_corr = 0.0;
        for i in 0..shifted_len {
            cross_corr += samples1_shifted[i] * samples2_shifted[i];
        }
        cross_corr = cross_corr.abs() / shifted_len as f32;
        
        if cross_corr > max_cross_correlation {
            max_cross_correlation = cross_corr;
        }
    }
    
    // 3. RMS ratio similarity (if amplitudes are similar)
    let rms1 = calculate_rms(samples1);
    let rms2 = calculate_rms(samples2);
    let rms_similarity = if rms1 > 0.0 && rms2 > 0.0 {
        1.0 - ((rms1 - rms2).abs() / (rms1 + rms2))
    } else {
        0.0
    };
    
    // Combine metrics - if any metric shows high similarity, consider it a match
    let combined_similarity = correlation.max(max_cross_correlation * 2.0).max(rms_similarity * 0.8);
    
    combined_similarity
}

// Check if microphone audio is similar to recent system audio chunks
fn check_audio_similarity_to_system(
    mic_samples: &[f32],
    system_chunks: &Arc<Mutex<VecDeque<AudioChunk>>>,
) -> f32 {
    if let Ok(sys_queue) = system_chunks.lock() {
        let check_count = SIMILARITY_CHECK_CHUNKS.min(sys_queue.len());
        let mut max_similarity = 0.0;
        
        // Check against the last N system audio chunks
        for chunk in sys_queue.iter().rev().take(check_count) {
            let similarity = calculate_audio_similarity(mic_samples, &chunk.samples);
            if similarity > max_similarity {
                max_similarity = similarity;
            }
            
            // Early exit if we find very high similarity
            if similarity > 0.7 {
                break;
            }
        }
        
        max_similarity
    } else {
        0.0
    }
}
