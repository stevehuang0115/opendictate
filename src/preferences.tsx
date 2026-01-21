import React, { useState, useEffect } from "react";
import ReactDOM from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type TranscriptionMode = "live" | "batch";
type TranscriptionLanguage = "english" | "chinese" | "spanish" | "japanese" | "korean" | "french" | "german" | "auto";

interface Settings {
  transcription_mode: TranscriptionMode;
  language: TranscriptionLanguage;
  api_key?: string | null;
}

const LANGUAGES: { value: TranscriptionLanguage; label: string }[] = [
  { value: "english", label: "English" },
  { value: "chinese", label: "Chinese (中文)" },
  { value: "spanish", label: "Spanish (Español)" },
  { value: "japanese", label: "Japanese (日本語)" },
  { value: "korean", label: "Korean (한국어)" },
  { value: "french", label: "French (Français)" },
  { value: "german", label: "German (Deutsch)" },
  { value: "auto", label: "Auto-detect" },
];

function Preferences() {
  const [settings, setSettings] = useState<Settings>({
    transcription_mode: "live",
    language: "english",
    api_key: null,
  });
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [showApiKey, setShowApiKey] = useState(false);

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const loaded = await invoke<Settings>("get_settings");
      setSettings(loaded);
    } catch (error) {
      console.error("Failed to load settings:", error);
    } finally {
      setLoading(false);
    }
  };

  const saveSettings = async (newSettings: Settings) => {
    setSaving(true);
    try {
      await invoke("save_settings_cmd", { newSettings });
      setSettings(newSettings);
    } catch (error) {
      console.error("Failed to save settings:", error);
    } finally {
      setSaving(false);
    }
  };

  const handleModeChange = (mode: TranscriptionMode) => {
    const newSettings = { ...settings, transcription_mode: mode };
    saveSettings(newSettings);
  };

  const handleApiKeyChange = (apiKey: string) => {
    const newSettings = {
      ...settings,
      api_key: apiKey.trim() || null
    };
    saveSettings(newSettings);
  };

  const handleLanguageChange = (language: TranscriptionLanguage) => {
    const newSettings = { ...settings, language };
    saveSettings(newSettings);
  };

  if (loading) {
    return (
      <div style={styles.container}>
        <div style={styles.loading}>Loading...</div>
      </div>
    );
  }

  return (
    <div style={styles.container}>
      <div style={styles.section}>
        <h2 style={styles.sectionTitle}>General</h2>

        <div style={styles.settingGroup}>
          <label style={styles.label}>Transcription Mode</label>
          <p style={styles.description}>
            Choose how audio is processed and transcribed
          </p>

          <div style={styles.radioGroup}>
            <label style={styles.radioLabel}>
              <input
                type="radio"
                name="mode"
                value="live"
                checked={settings.transcription_mode === "live"}
                onChange={() => handleModeChange("live")}
                style={styles.radio}
              />
              <div style={styles.radioContent}>
                <span style={styles.radioTitle}>Live</span>
                <span style={styles.radioDescription}>
                  Real-time streaming, types as you speak
                </span>
              </div>
            </label>

            <label style={styles.radioLabel}>
              <input
                type="radio"
                name="mode"
                value="batch"
                checked={settings.transcription_mode === "batch"}
                onChange={() => handleModeChange("batch")}
                style={styles.radio}
              />
              <div style={styles.radioContent}>
                <span style={styles.radioTitle}>Batch</span>
                <span style={styles.radioDescription}>
                  Complete transcription after recording stops
                </span>
              </div>
            </label>
          </div>
        </div>

        <div style={styles.divider} />

        <div style={styles.settingGroup}>
          <label style={styles.label}>Language</label>
          <p style={styles.description}>
            Select the language for transcription
          </p>
          <select
            value={settings.language}
            onChange={(e) => handleLanguageChange(e.target.value as TranscriptionLanguage)}
            style={styles.select}
          >
            {LANGUAGES.map((lang) => (
              <option key={lang.value} value={lang.value}>
                {lang.label}
              </option>
            ))}
          </select>
        </div>

        <div style={styles.divider} />

        <div style={styles.settingGroup}>
          <label style={styles.label}>API Key (optional)</label>
          <p style={styles.description}>
            Overrides the GEMINI_API_KEY environment variable
          </p>
          <div style={styles.inputWrapper}>
            <input
              type={showApiKey ? "text" : "password"}
              value={settings.api_key || ""}
              onChange={(e) => handleApiKeyChange(e.target.value)}
              placeholder="Enter Gemini API key"
              style={styles.input}
            />
            <button
              onClick={() => setShowApiKey(!showApiKey)}
              style={styles.showButton}
            >
              {showApiKey ? "Hide" : "Show"}
            </button>
          </div>
        </div>
      </div>

      {saving && (
        <div style={styles.savingIndicator}>Saving...</div>
      )}
    </div>
  );
}

const styles: Record<string, React.CSSProperties> = {
  container: {
    padding: "20px",
    height: "100vh",
    boxSizing: "border-box",
    backgroundColor: "#f5f5f7",
    overflowY: "auto",
  },
  loading: {
    display: "flex",
    alignItems: "center",
    justifyContent: "center",
    height: "100%",
    color: "#86868b",
    fontSize: "14px",
  },
  section: {
    backgroundColor: "#ffffff",
    borderRadius: "10px",
    padding: "16px 20px",
    boxShadow: "0 1px 3px rgba(0,0,0,0.1)",
  },
  sectionTitle: {
    margin: "0 0 16px 0",
    fontSize: "13px",
    fontWeight: 600,
    color: "#1d1d1f",
    textTransform: "uppercase",
    letterSpacing: "0.5px",
  },
  settingGroup: {
    marginBottom: "16px",
  },
  label: {
    display: "block",
    fontSize: "13px",
    fontWeight: 500,
    color: "#1d1d1f",
    marginBottom: "4px",
  },
  description: {
    fontSize: "12px",
    color: "#86868b",
    margin: "0 0 12px 0",
  },
  radioGroup: {
    display: "flex",
    flexDirection: "column",
    gap: "8px",
  },
  radioLabel: {
    display: "flex",
    alignItems: "flex-start",
    gap: "10px",
    padding: "12px",
    backgroundColor: "#f5f5f7",
    borderRadius: "8px",
    cursor: "pointer",
    transition: "background-color 0.15s ease",
  },
  radio: {
    marginTop: "2px",
    accentColor: "#0071e3",
  },
  radioContent: {
    display: "flex",
    flexDirection: "column",
    gap: "2px",
  },
  radioTitle: {
    fontSize: "13px",
    fontWeight: 500,
    color: "#1d1d1f",
  },
  radioDescription: {
    fontSize: "11px",
    color: "#86868b",
  },
  divider: {
    height: "1px",
    backgroundColor: "#e5e5e7",
    margin: "16px 0",
  },
  inputWrapper: {
    display: "flex",
    gap: "8px",
  },
  input: {
    flex: 1,
    padding: "8px 12px",
    fontSize: "13px",
    border: "1px solid #d2d2d7",
    borderRadius: "6px",
    backgroundColor: "#ffffff",
    outline: "none",
    fontFamily: "inherit",
  },
  select: {
    width: "100%",
    padding: "8px 12px",
    fontSize: "13px",
    border: "1px solid #d2d2d7",
    borderRadius: "6px",
    backgroundColor: "#ffffff",
    outline: "none",
    fontFamily: "inherit",
    cursor: "pointer",
  },
  showButton: {
    padding: "8px 12px",
    fontSize: "12px",
    fontWeight: 500,
    color: "#0071e3",
    backgroundColor: "transparent",
    border: "1px solid #0071e3",
    borderRadius: "6px",
    cursor: "pointer",
    transition: "all 0.15s ease",
  },
  savingIndicator: {
    position: "fixed",
    bottom: "20px",
    right: "20px",
    padding: "8px 16px",
    fontSize: "12px",
    color: "#1d1d1f",
    backgroundColor: "#ffffff",
    borderRadius: "6px",
    boxShadow: "0 2px 8px rgba(0,0,0,0.15)",
  },
};

export default Preferences;

// Entry point rendering
ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Preferences />
  </React.StrictMode>,
);
