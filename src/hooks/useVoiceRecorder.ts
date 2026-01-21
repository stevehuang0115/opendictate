import { useState, useCallback, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen, UnlistenFn } from '@tauri-apps/api/event';

interface UseVoiceRecorderReturn {
  isRecording: boolean;
  isConnected: boolean;
  startRecording: () => Promise<void>;
  stopRecording: () => Promise<void>;
  error: string | null;
}

export function useVoiceRecorder(): UseVoiceRecorderReturn {
  const [isRecording, setIsRecording] = useState(false);
  const [isConnected, setIsConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const unlistenersRef = useRef<UnlistenFn[]>([]);

  // Set up event listeners for Gemini status
  useEffect(() => {
    const setupListeners = async () => {
      const unlistenConnected = await listen('gemini-connected', () => {
        console.log('Gemini connected');
        setIsConnected(true);
      });

      const unlistenDisconnected = await listen('gemini-disconnected', () => {
        console.log('Gemini disconnected');
        setIsConnected(false);
        setIsRecording(false);
      });

      const unlistenTranscript = await listen<string>('transcript-update', (event) => {
        console.log('Transcript:', event.payload);
      });

      const unlistenError = await listen<string>('gemini-error', (event) => {
        console.error('Gemini error:', event.payload);
        setError(event.payload);
        setIsRecording(false);
        setIsConnected(false);
      });

      unlistenersRef.current = [
        unlistenConnected,
        unlistenDisconnected,
        unlistenTranscript,
        unlistenError,
      ];
    };

    setupListeners();

    return () => {
      unlistenersRef.current.forEach(unlisten => unlisten());
    };
  }, []);

  const startRecording = useCallback(async () => {
    try {
      setError(null);
      setIsRecording(true);

      // Call Rust to start recording (handles both Gemini connection and audio capture)
      await invoke('start_recording');
    } catch (err) {
      const errorMsg = err instanceof Error ? err.message : String(err);
      setError(errorMsg);
      setIsRecording(false);
      setIsConnected(false);
      console.error('Error starting recording:', err);
    }
  }, []);

  const stopRecording = useCallback(async () => {
    try {
      // Call Rust to stop recording
      await invoke('stop_recording');
      setIsRecording(false);
      setIsConnected(false);
    } catch (err) {
      const errorMsg = err instanceof Error ? err.message : String(err);
      setError(errorMsg);
      console.error('Error stopping recording:', err);
    }
  }, []);

  return {
    isRecording,
    isConnected,
    startRecording,
    stopRecording,
    error,
  };
}
