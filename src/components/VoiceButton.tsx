import { useCallback } from 'react';

interface VoiceButtonProps {
  isRecording: boolean;
  isTranscribing: boolean;
  onStartRecording: () => void;
  onStopRecording: () => void;
}

export function VoiceButton({
  isRecording,
  isTranscribing,
  onStartRecording,
  onStopRecording,
}: VoiceButtonProps) {
  const handleClick = useCallback(() => {
    if (isRecording) {
      onStopRecording();
    } else {
      onStartRecording();
    }
  }, [isRecording, onStartRecording, onStopRecording]);

  return (
    <button
      onClick={handleClick}
      disabled={isTranscribing}
      className={`
        relative w-20 h-20 rounded-full
        flex items-center justify-center
        transition-all duration-300 ease-in-out
        ${isRecording
          ? 'bg-red-500 hover:bg-red-600 scale-110'
          : isTranscribing
            ? 'bg-gray-500 cursor-not-allowed'
            : 'bg-blue-500 hover:bg-blue-600 hover:scale-105'
        }
        ${isRecording ? 'animate-pulse' : ''}
        shadow-lg hover:shadow-xl
        focus:outline-none focus:ring-4 focus:ring-blue-300
      `}
      aria-label={isRecording ? 'Stop recording' : 'Start recording'}
    >
      {isRecording ? (
        // Stop icon
        <div className="w-6 h-6 bg-white rounded-sm" />
      ) : isTranscribing ? (
        // Loading spinner
        <svg className="w-8 h-8 text-white animate-spin" viewBox="0 0 24 24">
          <circle
            className="opacity-25"
            cx="12"
            cy="12"
            r="10"
            stroke="currentColor"
            strokeWidth="4"
            fill="none"
          />
          <path
            className="opacity-75"
            fill="currentColor"
            d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
          />
        </svg>
      ) : (
        // Microphone icon
        <svg className="w-8 h-8 text-white" viewBox="0 0 24 24" fill="currentColor">
          <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z" />
          <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z" />
        </svg>
      )}

      {/* Pulse animation rings */}
      {isRecording && (
        <>
          <span className="absolute w-full h-full rounded-full bg-red-400 opacity-50 animate-ping" />
          <span className="absolute w-[120%] h-[120%] rounded-full border-2 border-red-300 opacity-30 animate-pulse" />
        </>
      )}
    </button>
  );
}
