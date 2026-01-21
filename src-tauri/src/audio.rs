use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use tokio::sync::mpsc;

static RECORDING: AtomicBool = AtomicBool::new(false);
static AUDIO_BUFFER: Mutex<Vec<u8>> = Mutex::new(Vec::new());

// Target sample rate for Gemini API
const TARGET_SAMPLE_RATE: u32 = 16000;

pub fn start_capture(audio_sender: mpsc::Sender<Vec<u8>>) -> Result<(), String> {
    if RECORDING.load(Ordering::SeqCst) {
        return Err("Already recording".to_string());
    }

    RECORDING.store(true, Ordering::SeqCst);

    // Spawn audio capture on a dedicated thread
    thread::spawn(move || {
        if let Err(e) = run_capture(audio_sender) {
            eprintln!("Audio capture error: {}", e);
        }
        RECORDING.store(false, Ordering::SeqCst);
    });

    Ok(())
}

pub fn stop_capture() {
    RECORDING.store(false, Ordering::SeqCst);
}

#[allow(dead_code)]
pub fn is_recording() -> bool {
    RECORDING.load(Ordering::SeqCst)
}

// Simple linear interpolation downsampling
fn downsample(samples: &[i16], from_rate: u32, to_rate: u32) -> Vec<i16> {
    if from_rate == to_rate {
        return samples.to_vec();
    }

    let ratio = from_rate as f64 / to_rate as f64;
    let new_len = (samples.len() as f64 / ratio) as usize;
    let mut result = Vec::with_capacity(new_len);

    for i in 0..new_len {
        let src_idx = i as f64 * ratio;
        let idx = src_idx as usize;
        let frac = src_idx - idx as f64;

        if idx + 1 < samples.len() {
            let sample = samples[idx] as f64 * (1.0 - frac) + samples[idx + 1] as f64 * frac;
            result.push(sample as i16);
        } else if idx < samples.len() {
            result.push(samples[idx]);
        }
    }

    result
}

fn run_capture(audio_sender: mpsc::Sender<Vec<u8>>) -> Result<(), String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or("No input device available")?;

    println!("Using input device: {}", device.name().unwrap_or_default());

    // Get default config
    let config = device
        .default_input_config()
        .map_err(|e| format!("Failed to get default config: {}", e))?;

    let sample_format = config.sample_format();
    let stream_config: cpal::StreamConfig = config.into();

    let source_sample_rate = stream_config.sample_rate.0;
    let channels = stream_config.channels as usize;

    println!(
        "Audio config: {} Hz, {} channels, {:?} -> resampling to {} Hz",
        source_sample_rate, channels, sample_format, TARGET_SAMPLE_RATE
    );

    // Collect about 100ms of audio before sending (to reduce overhead)
    let samples_per_chunk = (source_sample_rate as usize) / 10;
    let err_fn = |err| eprintln!("Audio stream error: {}", err);

    let stream = match sample_format {
        SampleFormat::I16 => {
            let mut sample_buffer: Vec<i16> = Vec::with_capacity(samples_per_chunk * 2);
            let audio_sender = audio_sender.clone();

            device.build_input_stream(
                &stream_config,
                move |data: &[i16], _: &_| {
                    if !RECORDING.load(Ordering::SeqCst) {
                        return;
                    }

                    // Convert to mono if needed
                    for chunk in data.chunks(channels) {
                        sample_buffer.push(chunk[0]);
                    }

                    if sample_buffer.len() >= samples_per_chunk {
                        // Downsample to 16kHz
                        let resampled = downsample(&sample_buffer, source_sample_rate, TARGET_SAMPLE_RATE);

                        let bytes: Vec<u8> = resampled
                            .iter()
                            .flat_map(|&s| s.to_le_bytes())
                            .collect();

                        if !bytes.is_empty() {
                            let _ = audio_sender.blocking_send(bytes);
                        }
                        sample_buffer.clear();
                    }
                },
                err_fn,
                None,
            )
        }
        SampleFormat::F32 => {
            let mut sample_buffer: Vec<i16> = Vec::with_capacity(samples_per_chunk * 2);
            let audio_sender = audio_sender.clone();

            device.build_input_stream(
                &stream_config,
                move |data: &[f32], _: &_| {
                    if !RECORDING.load(Ordering::SeqCst) {
                        return;
                    }

                    // Convert to mono and i16 if needed
                    for chunk in data.chunks(channels) {
                        let sample = chunk[0];
                        let sample_i16 = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
                        sample_buffer.push(sample_i16);
                    }

                    if sample_buffer.len() >= samples_per_chunk {
                        // Downsample to 16kHz
                        let resampled = downsample(&sample_buffer, source_sample_rate, TARGET_SAMPLE_RATE);

                        let bytes: Vec<u8> = resampled
                            .iter()
                            .flat_map(|&s| s.to_le_bytes())
                            .collect();

                        if !bytes.is_empty() {
                            let _ = audio_sender.blocking_send(bytes);
                        }
                        sample_buffer.clear();
                    }
                },
                err_fn,
                None,
            )
        }
        _ => return Err(format!("Unsupported sample format: {:?}", sample_format)),
    }
    .map_err(|e| format!("Failed to build input stream: {}", e))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start stream: {}", e))?;

    println!("Audio capture started");

    // Keep the thread alive while recording
    while RECORDING.load(Ordering::SeqCst) {
        thread::sleep(std::time::Duration::from_millis(100));
    }

    println!("Audio capture stopped");
    drop(stream);
    Ok(())
}

/// Start buffered capture for batch transcription mode
/// Audio is accumulated in memory instead of being streamed
pub fn start_buffered_capture() -> Result<(), String> {
    if RECORDING.load(Ordering::SeqCst) {
        return Err("Already recording".to_string());
    }

    // Clear previous buffer
    if let Ok(mut buffer) = AUDIO_BUFFER.lock() {
        buffer.clear();
    }

    RECORDING.store(true, Ordering::SeqCst);

    // Spawn audio capture on a dedicated thread
    thread::spawn(move || {
        if let Err(e) = run_buffered_capture() {
            eprintln!("Buffered audio capture error: {}", e);
        }
        RECORDING.store(false, Ordering::SeqCst);
    });

    Ok(())
}

/// Get a copy of the accumulated audio buffer (doesn't clear)
pub fn get_buffered_audio() -> Result<Vec<u8>, String> {
    let buffer = AUDIO_BUFFER
        .lock()
        .map_err(|e| format!("Failed to lock audio buffer: {}", e))?;
    Ok(buffer.clone())
}

/// Take the accumulated audio buffer and clear it (for chunked processing)
pub fn take_buffered_audio() -> Result<Vec<u8>, String> {
    let mut buffer = AUDIO_BUFFER
        .lock()
        .map_err(|e| format!("Failed to lock audio buffer: {}", e))?;
    let data = std::mem::take(&mut *buffer);
    Ok(data)
}

fn run_buffered_capture() -> Result<(), String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or("No input device available")?;

    println!("Buffered capture using device: {}", device.name().unwrap_or_default());

    let config = device
        .default_input_config()
        .map_err(|e| format!("Failed to get default config: {}", e))?;

    let sample_format = config.sample_format();
    let stream_config: cpal::StreamConfig = config.into();

    let source_sample_rate = stream_config.sample_rate.0;
    let channels = stream_config.channels as usize;

    println!(
        "Buffered audio config: {} Hz, {} channels, {:?} -> resampling to {} Hz",
        source_sample_rate, channels, sample_format, TARGET_SAMPLE_RATE
    );

    // Collect about 100ms of audio before processing
    let samples_per_chunk = (source_sample_rate as usize) / 10;
    let err_fn = |err| eprintln!("Audio stream error: {}", err);

    let stream = match sample_format {
        SampleFormat::I16 => {
            let mut sample_buffer: Vec<i16> = Vec::with_capacity(samples_per_chunk * 2);

            device.build_input_stream(
                &stream_config,
                move |data: &[i16], _: &_| {
                    if !RECORDING.load(Ordering::SeqCst) {
                        return;
                    }

                    // Convert to mono
                    for chunk in data.chunks(channels) {
                        sample_buffer.push(chunk[0]);
                    }

                    if sample_buffer.len() >= samples_per_chunk {
                        // Downsample to 16kHz
                        let resampled = downsample(&sample_buffer, source_sample_rate, TARGET_SAMPLE_RATE);

                        let bytes: Vec<u8> = resampled
                            .iter()
                            .flat_map(|&s| s.to_le_bytes())
                            .collect();

                        // Append to buffer
                        if let Ok(mut buffer) = AUDIO_BUFFER.lock() {
                            buffer.extend_from_slice(&bytes);
                        }
                        sample_buffer.clear();
                    }
                },
                err_fn,
                None,
            )
        }
        SampleFormat::F32 => {
            let mut sample_buffer: Vec<i16> = Vec::with_capacity(samples_per_chunk * 2);

            device.build_input_stream(
                &stream_config,
                move |data: &[f32], _: &_| {
                    if !RECORDING.load(Ordering::SeqCst) {
                        return;
                    }

                    // Convert to mono and i16
                    for chunk in data.chunks(channels) {
                        let sample = chunk[0];
                        let sample_i16 = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
                        sample_buffer.push(sample_i16);
                    }

                    if sample_buffer.len() >= samples_per_chunk {
                        // Downsample to 16kHz
                        let resampled = downsample(&sample_buffer, source_sample_rate, TARGET_SAMPLE_RATE);

                        let bytes: Vec<u8> = resampled
                            .iter()
                            .flat_map(|&s| s.to_le_bytes())
                            .collect();

                        // Append to buffer
                        if let Ok(mut buffer) = AUDIO_BUFFER.lock() {
                            buffer.extend_from_slice(&bytes);
                        }
                        sample_buffer.clear();
                    }
                },
                err_fn,
                None,
            )
        }
        _ => return Err(format!("Unsupported sample format: {:?}", sample_format)),
    }
    .map_err(|e| format!("Failed to build input stream: {}", e))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start stream: {}", e))?;

    println!("Buffered audio capture started");

    // Keep the thread alive while recording
    while RECORDING.load(Ordering::SeqCst) {
        thread::sleep(std::time::Duration::from_millis(100));
    }

    // Log buffer size
    if let Ok(buffer) = AUDIO_BUFFER.lock() {
        println!("Buffered audio capture stopped. Buffer size: {} bytes", buffer.len());
    }

    drop(stream);
    Ok(())
}
