# OpenDictate

A macOS menu bar app for voice-to-text dictation powered by Google's Gemini AI. Speak naturally and watch your words appear wherever your cursor is.

## Features

- **Menu Bar App**: Runs quietly in your menu bar, ready when you need it
- **Global Shortcut**: Press `Cmd+Shift+D` anywhere to start/stop dictation
- **Two Transcription Modes**:
  - **Live Mode**: Real-time streaming transcription as you speak
  - **Batch Mode**: Records audio and transcribes in chunks (more accurate)
- **Multi-Language Support**: English, Chinese, Spanish, Japanese, Korean, French, German, or Auto-detect
- **Universal Input**: Types directly into any focused application

## Installation

### Option 1: Download Release (Recommended)

Download the latest `.dmg` file from the [Releases](https://github.com/stevehuang0115/opendictate/releases) page, open it, and drag OpenDictate to your Applications folder.

### Option 2: Build from Source

#### Prerequisites

- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://rustup.rs/) (latest stable)
- [Xcode Command Line Tools](https://developer.apple.com/xcode/) (`xcode-select --install`)

#### Build Steps

```bash
# Clone the repository
git clone https://github.com/stevehuang0115/opendictate.git
cd opendictate

# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Or build for production
npm run tauri build
```

The built app will be at:
- **App Bundle**: `src-tauri/target/release/bundle/macos/OpenDictate.app`
- **DMG Installer**: `src-tauri/target/release/bundle/dmg/OpenDictate_*.dmg`

## Setup

### 1. Get a Gemini API Key

1. Go to [Google AI Studio](https://aistudio.google.com/apikey)
2. Click "Create API Key"
3. Copy your API key

### 2. Configure OpenDictate

1. Launch OpenDictate (you'll see a microphone icon in your menu bar)
2. Click the menu bar icon and select **Preferences...**
3. Paste your Gemini API key in the "API Key" field
4. Choose your preferred transcription mode and language
5. Close the preferences window (settings are saved automatically)

## Usage

### Starting/Stopping Dictation

- **Keyboard Shortcut**: Press `Cmd+Shift+D` to toggle recording
- **Menu Bar**: Click the microphone icon to toggle, or right-click for menu options

### Recording States

- **Microphone Icon (white)**: Ready - not recording
- **Red Circle**: Recording in progress

### Transcription Modes

| Mode | How it Works | Best For |
|------|--------------|----------|
| **Live** | Streams audio in real-time, transcribes as you speak | Quick notes, seeing words appear immediately |
| **Batch** | Records audio, transcribes every 5 seconds | Longer dictation, better accuracy |

### Tips

- Speak clearly at a natural pace
- In Batch mode, text appears every 5 seconds while recording
- The transcribed text is typed wherever your cursor is focused
- Works with any application (text editors, browsers, chat apps, etc.)

## Permissions

On first launch, macOS will ask for:
- **Microphone Access**: Required for voice input
- **Accessibility Access**: Required to type into other applications

Grant these permissions in **System Preferences > Privacy & Security**.

## Troubleshooting

### "API key not configured" error
Open Preferences and make sure you've entered a valid Gemini API key.

### No text appearing
1. Check that you have microphone permission granted
2. Check that Accessibility permission is granted
3. Make sure a text input field is focused before dictating

### Menu bar icon not visible
The icon may be hidden if your menu bar is crowded. Try closing some menu bar apps or look for the microphone shape.

## Tech Stack

- **Frontend**: React + TypeScript + Vite
- **Backend**: Rust + Tauri 2.0
- **AI**: Google Gemini API (Live API for streaming, REST API for batch)
- **Audio**: cpal (cross-platform audio capture)

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
