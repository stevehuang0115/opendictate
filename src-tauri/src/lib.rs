mod audio;
mod claude_cli;
mod gemini;
mod keyboard;
mod settings;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use settings::{Settings, TranscriptionMode};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

static IS_RECORDING: AtomicBool = AtomicBool::new(false);
static TRAY_ICON: Mutex<Option<TrayIcon>> = Mutex::new(None);
static BATCH_AUDIO_BUFFER: Mutex<Vec<u8>> = Mutex::new(Vec::new());

// Recording indicator icon (red filled circle)
fn get_recording_icon() -> Image<'static> {
    let size: usize = 22;
    let mut pixels = vec![0u8; size * size * 4];
    let center = size as f32 / 2.0;
    let radius = 9.0;

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= radius {
                // Bright red color
                pixels[idx] = 255;     // R
                pixels[idx + 1] = 59;  // G
                pixels[idx + 2] = 48;  // B
                pixels[idx + 3] = 255; // A
            }
        }
    }

    Image::new_owned(pixels, size as u32, size as u32)
}

// Idle indicator icon (microphone shape - more visible)
fn get_idle_icon() -> Image<'static> {
    let size: usize = 22;
    let mut pixels = vec![0u8; size * size * 4];

    // Draw a simple microphone shape
    // Main body (oval)
    for y in 4..14 {
        for x in 7..15 {
            let idx = (y * size + x) * 4;
            // White color
            pixels[idx] = 255;     // R
            pixels[idx + 1] = 255; // G
            pixels[idx + 2] = 255; // B
            pixels[idx + 3] = 255; // A
        }
    }

    // Stand (vertical line)
    for y in 14..18 {
        for x in 10..12 {
            let idx = (y * size + x) * 4;
            pixels[idx] = 255;
            pixels[idx + 1] = 255;
            pixels[idx + 2] = 255;
            pixels[idx + 3] = 255;
        }
    }

    // Base (horizontal line)
    for x in 7..15 {
        let y = 18;
        let idx = (y * size + x) * 4;
        pixels[idx] = 255;
        pixels[idx + 1] = 255;
        pixels[idx + 2] = 255;
        pixels[idx + 3] = 255;
    }

    Image::new_owned(pixels, size as u32, size as u32)
}

fn update_tray_status(recording: bool) {
    if let Ok(guard) = TRAY_ICON.lock() {
        if let Some(tray) = guard.as_ref() {
            if recording {
                let _ = tray.set_icon(Some(get_recording_icon()));
                let _ = tray.set_tooltip(Some("OpenDictate - Recording... (⌘⇧D to stop)"));
            } else {
                let _ = tray.set_icon(Some(get_idle_icon()));
                let _ = tray.set_tooltip(Some("OpenDictate - Ready (⌘⇧D to start)"));
            }
        }
    }
}

#[tauri::command]
async fn start_recording(app_handle: AppHandle) -> Result<(), String> {
    if IS_RECORDING.load(Ordering::SeqCst) {
        return Ok(());
    }

    let current_settings = settings::load_settings(&app_handle);
    println!("Starting recording in {:?} mode...", current_settings.transcription_mode);

    IS_RECORDING.store(true, Ordering::SeqCst);
    update_tray_status(true);

    // Get API key from settings
    let api_key = settings::get_api_key(&app_handle)
        .ok_or_else(|| "API key not configured. Please set it in Preferences.".to_string())?;

    match current_settings.transcription_mode {
        TranscriptionMode::Live => {
            // Start Gemini live session first
            let tx = gemini::start_live_session(app_handle, api_key).await?;
            // Start audio capture
            audio::start_capture(tx)?;
        }
        TranscriptionMode::Batch => {
            // Clear any previous buffer
            if let Ok(mut buffer) = BATCH_AUDIO_BUFFER.lock() {
                buffer.clear();
            }
            // Start buffered capture
            audio::start_buffered_capture()?;

            // Spawn periodic transcription task (every 5 seconds)
            let app_clone = app_handle.clone();
            let language_prompt = current_settings.language.to_prompt().to_string();
            let api_key_clone = api_key.clone();
            tokio::spawn(async move {
                // Wait initial 5 seconds before first transcription
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

                while IS_RECORDING.load(Ordering::SeqCst) {
                    // Get and clear the audio buffer
                    let audio_data = match audio::take_buffered_audio() {
                        Ok(data) => data,
                        Err(_) => continue,
                    };

                    if audio_data.len() > 3200 {  // At least 0.1 seconds of audio
                        println!("Chunk transcribing {} bytes...", audio_data.len());

                        let audio_base64 = base64::Engine::encode(
                            &base64::engine::general_purpose::STANDARD,
                            &audio_data,
                        );

                        match gemini::transcribe_audio(audio_base64, language_prompt.clone(), api_key_clone.clone()).await {
                            Ok(transcript) => {
                                // Filter out junk (dots, punctuation only, etc.)
                                let cleaned: String = transcript
                                    .chars()
                                    .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '\'' || *c == '-')
                                    .collect::<String>()
                                    .split_whitespace()
                                    .collect::<Vec<&str>>()
                                    .join(" ");

                                // Only type if we have actual words (at least 2 chars)
                                if cleaned.len() >= 2 {
                                    println!("Chunk transcription: {}", cleaned);
                                    keyboard::type_text(&cleaned);
                                    keyboard::type_text(" ");
                                    let _ = app_clone.emit("transcript-update", cleaned);
                                } else {
                                    println!("Skipping empty/junk: {:?}", transcript);
                                }
                            }
                            Err(e) => {
                                eprintln!("Chunk transcription error: {}", e);
                            }
                        }
                    }

                    // Wait before next chunk
                    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                }
            });
        }
    }

    Ok(())
}

#[tauri::command]
async fn stop_recording(app_handle: AppHandle) -> Result<(), String> {
    let current_settings = settings::load_settings(&app_handle);
    println!("Stopping recording...");

    IS_RECORDING.store(false, Ordering::SeqCst);
    update_tray_status(false);
    audio::stop_capture();

    // In batch mode, transcribe the accumulated audio
    if current_settings.transcription_mode == TranscriptionMode::Batch {
        // Get the audio data from the buffer
        let audio_data = audio::get_buffered_audio()?;

        if audio_data.is_empty() {
            println!("No audio data captured");
            return Ok(());
        }

        println!("Transcribing {} bytes of audio...", audio_data.len());
        let _ = app_handle.emit("batch-transcribing", ());

        // Encode to base64 and transcribe
        let audio_base64 = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            &audio_data,
        );

        let language_prompt = current_settings.language.to_prompt().to_string();
        let api_key = settings::get_api_key(&app_handle)
            .ok_or_else(|| "API key not configured. Please set it in Preferences.".to_string())?;
        match gemini::transcribe_audio(audio_base64, language_prompt, api_key).await {
            Ok(transcript) => {
                // Filter out junk for final transcription too
                let cleaned: String = transcript
                    .chars()
                    .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '\'' || *c == '-')
                    .collect::<String>()
                    .split_whitespace()
                    .collect::<Vec<&str>>()
                    .join(" ");

                if cleaned.len() >= 2 {
                    println!("Final transcription: {}", cleaned);
                    keyboard::type_text(&cleaned);
                    let _ = app_handle.emit("transcript-update", cleaned);
                }
            }
            Err(e) => {
                eprintln!("Batch transcription error: {}", e);
                let _ = app_handle.emit("gemini-error", e);
            }
        }
    }

    Ok(())
}

#[tauri::command]
fn is_recording() -> Result<bool, String> {
    Ok(IS_RECORDING.load(Ordering::SeqCst))
}

#[tauri::command]
async fn transcribe_audio(app_handle: AppHandle, audio_base64: String, mime_type: String) -> Result<String, String> {
    let api_key = settings::get_api_key(&app_handle)
        .ok_or_else(|| "API key not configured. Please set it in Preferences.".to_string())?;
    gemini::transcribe_audio(audio_base64, mime_type, api_key).await
}

#[tauri::command]
async fn send_to_claude(text: String) -> Result<String, String> {
    claude_cli::send_to_claude(&text).await
}

#[tauri::command]
async fn send_to_claude_interactive(text: String) -> Result<(), String> {
    claude_cli::send_to_claude_interactive(&text).await
}

#[tauri::command]
fn type_to_focused_app(text: String) -> Result<(), String> {
    keyboard::type_text(&text);
    Ok(())
}

#[tauri::command]
fn get_settings(app_handle: AppHandle) -> Settings {
    settings::load_settings(&app_handle)
}

#[tauri::command]
fn save_settings_cmd(app_handle: AppHandle, new_settings: Settings) -> Result<(), String> {
    settings::save_settings(&app_handle, &new_settings)
}

fn open_preferences_window(app: &AppHandle) {
    // Check if preferences window already exists
    if let Some(window) = app.get_webview_window("preferences") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    // Create preferences window
    let _ = WebviewWindowBuilder::new(
        app,
        "preferences",
        WebviewUrl::App("preferences.html".into()),
    )
    .title("OpenDictate Preferences")
    .inner_size(450.0, 480.0)
    .min_inner_size(400.0, 300.0)
    .resizable(true)
    .center()
    .build();
}

async fn toggle_recording(app: &AppHandle) {
    let is_recording = IS_RECORDING.load(Ordering::SeqCst);
    println!("Toggle recording: currently recording = {}", is_recording);

    if is_recording {
        let _ = stop_recording(app.clone()).await;
        let _ = app.emit("recording-stopped", ());
    } else {
        match start_recording(app.clone()).await {
            Ok(()) => {
                let _ = app.emit("recording-started", ());
            }
            Err(e) => {
                eprintln!("Failed to start recording: {}", e);
                IS_RECORDING.store(false, Ordering::SeqCst);
                update_tray_status(false);
                let _ = app.emit("gemini-error", e);
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load .env file
    let _ = dotenvy::dotenv();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Create tray menu
            let toggle_item = MenuItem::with_id(app, "toggle", "Toggle Recording", true, Some("CmdOrCtrl+Shift+D"))?;
            let separator1 = PredefinedMenuItem::separator(app)?;
            let preferences_item = MenuItem::with_id(app, "preferences", "Preferences...", true, Some("CmdOrCtrl+,"))?;
            let separator2 = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit OpenDictate", true, Some("CmdOrCtrl+Q"))?;

            let menu = Menu::with_items(app, &[
                &toggle_item,
                &separator1,
                &preferences_item,
                &separator2,
                &quit_item
            ])?;

            // Build tray icon with idle state
            let tray = TrayIconBuilder::new()
                .icon(get_idle_icon())
                .tooltip("OpenDictate - Ready (⌘⇧D to start)")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| {
                    match event.id.as_ref() {
                        "quit" => {
                            app.exit(0);
                        }
                        "preferences" => {
                            open_preferences_window(app);
                        }
                        "toggle" => {
                            let app_clone = app.clone();
                            tauri::async_runtime::spawn(async move {
                                toggle_recording(&app_clone).await;
                            });
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        // Toggle recording on left click
                        let app_clone = app.clone();
                        tauri::async_runtime::spawn(async move {
                            toggle_recording(&app_clone).await;
                        });
                    }
                })
                .build(app)?;

            // Store tray reference for status updates
            if let Ok(mut guard) = TRAY_ICON.lock() {
                *guard = Some(tray);
            }

            // Register global shortcut: Cmd+Shift+D to toggle recording
            let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyD);
            let app_handle = app.handle().clone();

            app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, event| {
                // Only trigger on key press, not release
                if event.state == ShortcutState::Pressed {
                    println!("Global shortcut triggered: Cmd+Shift+D");
                    let app_clone = app_handle.clone();
                    tauri::async_runtime::spawn(async move {
                        toggle_recording(&app_clone).await;
                    });
                }
            })?;

            println!("Global shortcut registered: Cmd+Shift+D to toggle dictation");
            println!("Click the menu bar icon or press ⌘⇧D to start/stop");

            // Hide the main window by default - use menu bar only
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.hide();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_recording,
            stop_recording,
            is_recording,
            transcribe_audio,
            send_to_claude,
            send_to_claude_interactive,
            type_to_focused_app,
            get_settings,
            save_settings_cmd
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
