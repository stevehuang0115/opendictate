import { useState, useCallback, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

function App() {
  const [isRecording, setIsRecording] = useState(false);
  const [isConnected, setIsConnected] = useState(false);
  const [status, setStatus] = useState('Ready');
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const setupListeners = async () => {
      await listen('gemini-connected', () => {
        console.log('Connected to Gemini');
        setIsConnected(true);
        setStatus('Listening...');
      });

      await listen('gemini-disconnected', () => {
        console.log('Disconnected from Gemini');
        setIsConnected(false);
        setIsRecording(false);
        setStatus('Disconnected');
      });

      await listen<string>('transcript-update', (event) => {
        console.log('Transcript:', event.payload);
      });

      await listen<string>('gemini-error', (event) => {
        console.error('Error:', event.payload);
        setError(event.payload);
        setIsRecording(false);
        setIsConnected(false);
        setStatus('Error');
      });

      // Listen for tray menu events
      await listen('recording-started', () => {
        setIsRecording(true);
        setError(null);
        setStatus('Connecting...');
      });

      await listen('recording-stopped', () => {
        setIsRecording(false);
        setIsConnected(false);
        setStatus('Ready');
        setError(null);
      });
    };

    setupListeners();
  }, []);

  const handleToggle = useCallback(async () => {
    try {
      if (isRecording) {
        setStatus('Stopping...');
        await invoke('stop_recording');
        setIsRecording(false);
        setIsConnected(false);
        setStatus('Ready');
        setError(null);
      } else {
        setError(null);
        setStatus('Connecting...');
        setIsRecording(true);
        await invoke('start_recording');
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setError(msg);
      setStatus('Error');
      setIsRecording(false);
      setIsConnected(false);
    }
  }, [isRecording]);

  return (
    <div style={{
      width: '100%',
      height: '100vh',
      backgroundColor: '#1a1a2e',
      display: 'flex',
      flexDirection: 'column',
      alignItems: 'center',
      justifyContent: 'center',
      fontFamily: 'system-ui, -apple-system, sans-serif',
      color: 'white',
      padding: '20px',
      boxSizing: 'border-box',
    }}>
      {/* Big mic button */}
      <button
        onClick={handleToggle}
        style={{
          width: '100px',
          height: '100px',
          borderRadius: '50%',
          border: 'none',
          backgroundColor: isRecording ? '#ef4444' : '#3b82f6',
          cursor: 'pointer',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          boxShadow: '0 4px 20px rgba(0,0,0,0.3)',
          transition: 'all 0.2s',
        }}
      >
        {isRecording ? (
          <div style={{ width: '30px', height: '30px', backgroundColor: 'white', borderRadius: '4px' }} />
        ) : (
          <svg width="40" height="40" viewBox="0 0 24 24" fill="white">
            <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z" />
            <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z" />
          </svg>
        )}
      </button>

      {/* Status */}
      <div style={{ marginTop: '20px', display: 'flex', alignItems: 'center', gap: '8px' }}>
        <div style={{
          width: '8px',
          height: '8px',
          borderRadius: '50%',
          backgroundColor: isConnected ? '#22c55e' : isRecording ? '#eab308' : '#6b7280',
        }} />
        <span style={{ fontSize: '14px', color: '#9ca3af' }}>{status}</span>
      </div>

      {/* Error */}
      {error && (
        <div style={{
          marginTop: '15px',
          padding: '10px',
          backgroundColor: '#7f1d1d',
          borderRadius: '8px',
          fontSize: '12px',
          maxWidth: '200px',
          textAlign: 'center',
          wordBreak: 'break-word',
        }}>
          {error}
        </div>
      )}

      {/* Instructions */}
      <p style={{ marginTop: '20px', fontSize: '11px', color: '#6b7280', textAlign: 'center' }}>
        {isRecording ? 'Speaking types to focused app' : 'Click to start dictation'}
      </p>
    </div>
  );
}

export default App;
