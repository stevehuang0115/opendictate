use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionMode {
    #[default]
    Live,
    Batch,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionLanguage {
    #[default]
    English,
    Chinese,
    Spanish,
    Japanese,
    Korean,
    French,
    German,
    Auto,
}

impl TranscriptionLanguage {
    pub fn to_prompt(&self) -> &'static str {
        match self {
            Self::English => "Transcribe this audio in English only. Output only the exact words spoken, nothing else. If there is no clear English speech or just noise/silence, output an empty string.",
            Self::Chinese => "用中文转录这段音频。只输出所说的确切文字，不要添加其他内容。如果没有清晰的中文语音或只是噪音/静音，输出空字符串。",
            Self::Spanish => "Transcribe este audio en español solamente. Solo produce las palabras exactas habladas, nada más. Si no hay habla clara en español o solo ruido/silencio, produce una cadena vacía.",
            Self::Japanese => "この音声を日本語のみで文字起こししてください。話された正確な言葉だけを出力し、それ以外は何も出力しないでください。明確な日本語の音声がない場合や、ノイズ/無音の場合は、空の文字列を出力してください。",
            Self::Korean => "이 오디오를 한국어로만 전사하세요. 말한 정확한 단어만 출력하고 다른 것은 출력하지 마세요. 명확한 한국어 음성이 없거나 소음/무음만 있으면 빈 문자열을 출력하세요.",
            Self::French => "Transcrivez cet audio en français uniquement. N'affichez que les mots exacts prononcés, rien d'autre. S'il n'y a pas de parole française claire ou juste du bruit/silence, affichez une chaîne vide.",
            Self::German => "Transkribieren Sie dieses Audio nur auf Deutsch. Geben Sie nur die genauen gesprochenen Wörter aus, nichts anderes. Wenn keine klare deutsche Sprache oder nur Rauschen/Stille vorhanden ist, geben Sie einen leeren String aus.",
            Self::Auto => "Transcribe this audio exactly as spoken in whatever language is being used. Output only the transcription, nothing else. If there is no speech or just noise/silence, output an empty string.",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub transcription_mode: TranscriptionMode,
    #[serde(default)]
    pub language: TranscriptionLanguage,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            transcription_mode: TranscriptionMode::Live,
            language: TranscriptionLanguage::English,
            api_key: None,
        }
    }
}

fn get_settings_path(app_handle: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    // Ensure directory exists
    fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;

    Ok(app_data_dir.join("settings.json"))
}

pub fn load_settings(app_handle: &AppHandle) -> Settings {
    match get_settings_path(app_handle) {
        Ok(path) => {
            if path.exists() {
                match fs::read_to_string(&path) {
                    Ok(contents) => {
                        match serde_json::from_str(&contents) {
                            Ok(settings) => {
                                println!("Loaded settings from {:?}", path);
                                return settings;
                            }
                            Err(e) => {
                                eprintln!("Failed to parse settings: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to read settings file: {}", e);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to get settings path: {}", e);
        }
    }

    println!("Using default settings");
    Settings::default()
}

pub fn save_settings(app_handle: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = get_settings_path(app_handle)?;

    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;

    fs::write(&path, json)
        .map_err(|e| format!("Failed to write settings file: {}", e))?;

    println!("Saved settings to {:?}", path);
    Ok(())
}

/// Get the API key, preferring settings over environment variable
pub fn get_api_key(app_handle: &AppHandle) -> Option<String> {
    let settings = load_settings(app_handle);

    // First try settings
    if let Some(key) = settings.api_key {
        if !key.is_empty() {
            return Some(key);
        }
    }

    // Fall back to environment variable
    std::env::var("GEMINI_API_KEY").ok()
}
