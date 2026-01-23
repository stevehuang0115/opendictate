use crate::keyboard;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio_tungstenite::{connect_async, tungstenite::Message};

// Setup message for Gemini Live API
#[derive(Serialize)]
struct SetupMessage {
    setup: SetupConfig,
}

#[derive(Serialize)]
struct SetupConfig {
    model: String,
    generation_config: GenerationConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    speech_config: Option<SpeechConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_instruction: Option<SystemInstruction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    input_audio_transcription: Option<InputAudioTranscription>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_audio_transcription: Option<OutputAudioTranscription>,
}

#[derive(Serialize)]
struct SystemInstruction {
    parts: Vec<TextPart>,
}

#[derive(Serialize)]
struct TextPart {
    text: String,
}

#[derive(Serialize)]
struct GenerationConfig {
    response_modalities: Vec<String>,
}

#[derive(Serialize)]
struct InputAudioTranscription {
    // Empty struct signals to enable transcription
}

#[derive(Serialize)]
struct OutputAudioTranscription {
    // Empty struct signals to enable transcription
}

#[derive(Serialize)]
struct SpeechConfig {
    voice_config: VoiceConfig,
}

#[derive(Serialize)]
struct VoiceConfig {
    prebuilt_voice_config: PrebuiltVoiceConfig,
}

#[derive(Serialize)]
struct PrebuiltVoiceConfig {
    voice_name: String,
}

// Audio input message
#[derive(Serialize)]
struct RealtimeInputMessage {
    realtime_input: RealtimeInput,
}

#[derive(Serialize)]
struct RealtimeInput {
    media_chunks: Vec<MediaChunk>,
}

#[derive(Serialize)]
struct MediaChunk {
    mime_type: String,
    data: String,
}

// Response types
#[derive(Deserialize, Debug)]
#[serde(untagged)]
#[allow(dead_code)]
enum GeminiLiveResponse {
    SetupComplete {
        #[serde(rename = "setupComplete")]
        setup_complete: serde_json::Value,
    },
    ServerContent {
        #[serde(rename = "serverContent")]
        server_content: ServerContent,
    },
    Other(serde_json::Value),
}

#[derive(Deserialize, Debug)]
struct ServerContent {
    #[serde(rename = "modelTurn")]
    model_turn: Option<ModelTurn>,
    #[serde(rename = "turnComplete")]
    #[allow(dead_code)]
    turn_complete: Option<bool>,
    #[serde(rename = "inputTranscription")]
    input_transcription: Option<InputTranscriptionResponse>,
}

#[derive(Deserialize, Debug)]
struct InputTranscriptionResponse {
    text: Option<String>,
}

#[derive(Deserialize, Debug)]
struct ModelTurn {
    parts: Vec<ResponsePart>,
}

#[derive(Deserialize, Debug)]
struct ResponsePart {
    text: Option<String>,
}

pub async fn start_live_session(app_handle: AppHandle, api_key: String) -> Result<tokio::sync::mpsc::Sender<Vec<u8>>, String> {
    if api_key.is_empty() {
        return Err("API key not configured. Please set it in Preferences.".to_string());
    }

    let url = format!(
        "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1alpha.GenerativeService.BidiGenerateContent?key={}",
        api_key
    );

    println!("Connecting to Gemini Live API...");

    let (ws_stream, _) = connect_async(&url)
        .await
        .map_err(|e| format!("Failed to connect to Gemini Live API: {}", e))?;

    println!("WebSocket connected!");

    let (mut write, mut read) = ws_stream.split();

    // Send setup message - request TEXT output only (no voice response)
    let setup = SetupMessage {
        setup: SetupConfig {
            model: "models/gemini-2.5-flash-native-audio-preview-12-2025".to_string(),
            generation_config: GenerationConfig {
                response_modalities: vec!["AUDIO".to_string()],
            },
            speech_config: None,
            system_instruction: None,
            input_audio_transcription: Some(InputAudioTranscription {}),
            output_audio_transcription: None,
        },
    };

    let setup_json = serde_json::to_string(&setup)
        .map_err(|e| format!("Failed to serialize setup: {}", e))?;

    println!("Sending setup message: {}", setup_json);

    write
        .send(Message::Text(setup_json))
        .await
        .map_err(|e| format!("Failed to send setup message: {}", e))?;

    // Create channel for sending audio data
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Vec<u8>>(100);

    // Spawn task to handle incoming messages - TYPE DIRECTLY TO FOCUSED APP
    let app_handle_clone = app_handle.clone();
    tokio::spawn(async move {
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    println!("Received message: {}", &text[..text.len().min(200)]);

                    // Print raw message for debugging
                    println!("RAW MESSAGE: {}", &text[..text.len().min(500)]);

                    if let Ok(response) = serde_json::from_str::<GeminiLiveResponse>(&text) {
                        match response {
                            GeminiLiveResponse::SetupComplete { .. } => {
                                println!("Gemini setup complete!");
                                let _ = app_handle_clone.emit("gemini-connected", ());
                            }
                            GeminiLiveResponse::ServerContent { server_content } => {
                                println!("ServerContent received - checking for transcription...");

                                // Check for input transcription (user's speech transcribed)
                                if let Some(input_transcription) = server_content.input_transcription {
                                    println!("Found input_transcription field");
                                    if let Some(text) = input_transcription.text {
                                        if !text.is_empty() {
                                            println!("Input transcription: {}", text);
                                            // TYPE DIRECTLY TO THE FOCUSED APPLICATION
                                            keyboard::type_text(&text);
                                            // Also emit event for UI feedback
                                            let _ = app_handle_clone.emit("transcript-update", text.clone());
                                        }
                                    }
                                }

                                // Also check model_turn for any text response
                                if let Some(model_turn) = server_content.model_turn {
                                    println!("Found model_turn with {} parts", model_turn.parts.len());
                                    for part in model_turn.parts {
                                        if let Some(text) = part.text {
                                            println!("Model response: {}", text);
                                            // Also emit event for UI feedback (but don't type model responses)
                                            let _ = app_handle_clone.emit("transcript-update", text);
                                        }
                                    }
                                }
                            }
                            GeminiLiveResponse::Other(v) => {
                                println!("Other response: {:?}", v);
                            }
                        }
                    } else {
                        println!("Failed to parse response, raw: {}", &text[..text.len().min(300)]);
                    }
                }
                Ok(Message::Binary(data)) => {
                    println!("Received binary message: {} bytes", data.len());
                    // Try to decode binary as JSON - some APIs send JSON as binary
                    if let Ok(text) = String::from_utf8(data.clone()) {
                        println!("Binary as text: {}", &text[..text.len().min(300)]);
                        // Try to parse as JSON response
                        if let Ok(response) = serde_json::from_str::<GeminiLiveResponse>(&text) {
                            match response {
                                GeminiLiveResponse::SetupComplete { .. } => {
                                    println!("Gemini setup complete (from binary)!");
                                    let _ = app_handle_clone.emit("gemini-connected", ());
                                }
                                GeminiLiveResponse::ServerContent { server_content } => {
                                    if let Some(input_transcription) = server_content.input_transcription {
                                        if let Some(transcript_text) = input_transcription.text {
                                            if !transcript_text.is_empty() {
                                                println!("INPUT TRANSCRIPTION: {}", transcript_text);
                                                keyboard::type_text(&transcript_text);
                                                let _ = app_handle_clone.emit("transcript-update", transcript_text.clone());
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                Ok(Message::Close(frame)) => {
                    println!("WebSocket closed: {:?}", frame);
                    let _ = app_handle_clone.emit("gemini-disconnected", ());
                    break;
                }
                Ok(Message::Ping(_)) => {
                    println!("Received ping");
                }
                Ok(Message::Pong(_)) => {
                    println!("Received pong");
                }
                Err(e) => {
                    println!("WebSocket error: {}", e);
                    let _ = app_handle_clone.emit("gemini-error", e.to_string());
                    break;
                }
                _ => {
                    println!("Received other message type");
                }
            }
        }
    });

    // Spawn task to handle outgoing audio
    tokio::spawn(async move {
        let mut chunk_count = 0;
        while let Some(audio_data) = rx.recv().await {
            chunk_count += 1;
            if chunk_count % 10 == 0 {
                println!("Sent {} audio chunks ({} bytes total this chunk)", chunk_count, audio_data.len());
            }

            let audio_base64 = base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                &audio_data,
            );

            // Use audio/pcm with sample rate specification
            let input_msg = RealtimeInputMessage {
                realtime_input: RealtimeInput {
                    media_chunks: vec![MediaChunk {
                        mime_type: "audio/pcm;rate=16000".to_string(),
                        data: audio_base64,
                    }],
                },
            };

            if let Ok(json) = serde_json::to_string(&input_msg) {
                if write.send(Message::Text(json)).await.is_err() {
                    println!("Failed to send audio chunk");
                    break;
                }
            }
        }
        println!("Audio sender loop ended");
    });

    Ok(tx)
}

// Convert raw PCM to WAV format
fn pcm_to_wav(pcm_data: &[u8], sample_rate: u32, channels: u16, bits_per_sample: u16) -> Vec<u8> {
    let byte_rate = sample_rate * channels as u32 * bits_per_sample as u32 / 8;
    let block_align = channels * bits_per_sample / 8;
    let data_size = pcm_data.len() as u32;
    let file_size = 36 + data_size;

    let mut wav = Vec::with_capacity(44 + pcm_data.len());

    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&file_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // chunk size
    wav.extend_from_slice(&1u16.to_le_bytes());  // audio format (PCM)
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());

    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    wav.extend_from_slice(pcm_data);

    wav
}

// Batch transcription using Gemini REST API
pub async fn transcribe_audio(audio_base64: String, language_prompt: String, api_key: String) -> Result<String, String> {
    if api_key.is_empty() {
        return Err("API key not configured. Please set it in Preferences.".to_string());
    }

    // Decode base64 to get raw PCM, then convert to WAV
    let pcm_data = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &audio_base64)
        .map_err(|e| format!("Failed to decode audio: {}", e))?;

    let wav_data = pcm_to_wav(&pcm_data, 16000, 1, 16);
    let wav_base64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &wav_data);

    println!("Converting {} bytes PCM to {} bytes WAV for transcription", pcm_data.len(), wav_data.len());

    #[derive(Serialize)]
    struct GeminiRequest {
        contents: Vec<Content>,
    }

    #[derive(Serialize)]
    struct Content {
        parts: Vec<Part>,
    }

    #[derive(Serialize)]
    #[serde(untagged)]
    enum Part {
        Text { text: String },
        InlineData { inline_data: InlineData },
    }

    #[derive(Serialize)]
    struct InlineData {
        mime_type: String,
        data: String,
    }

    #[derive(Deserialize, Debug)]
    struct GeminiResponse {
        candidates: Option<Vec<Candidate>>,
        error: Option<GeminiError>,
    }

    #[derive(Deserialize, Debug)]
    struct GeminiError {
        message: String,
    }

    #[derive(Deserialize, Debug)]
    struct Candidate {
        content: CandidateContent,
    }

    #[derive(Deserialize, Debug)]
    struct CandidateContent {
        parts: Vec<BatchResponsePart>,
    }

    #[derive(Deserialize, Debug)]
    struct BatchResponsePart {
        text: Option<String>,
    }

    let request = GeminiRequest {
        contents: vec![Content {
            parts: vec![
                Part::InlineData {
                    inline_data: InlineData {
                        mime_type: "audio/wav".to_string(),
                        data: wav_base64,
                    },
                },
                Part::Text {
                    text: language_prompt,
                },
            ],
        }],
    };

    let client = reqwest::Client::new();
    let response = client
        .post(format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
            api_key
        ))
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Failed to send request to Gemini: {}", e))?;

    let response_text = response
        .text()
        .await
        .map_err(|e| format!("Failed to read response: {}", e))?;

    let gemini_response: GeminiResponse = serde_json::from_str(&response_text)
        .map_err(|e| format!("Failed to parse Gemini response: {}. Response: {}", e, response_text))?;

    if let Some(error) = gemini_response.error {
        return Err(format!("Gemini API error: {}", error.message));
    }

    let transcript = gemini_response
        .candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content.parts.into_iter().next())
        .and_then(|p| p.text)
        .unwrap_or_default();

    Ok(transcript.trim().to_string())
}
