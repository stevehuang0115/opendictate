import { useState, useCallback } from 'react';

interface TranscriptProps {
  text: string;
  onChange: (text: string) => void;
  onClear: () => void;
  onSendToClaude: () => void;
  isSending: boolean;
}

export function Transcript({
  text,
  onChange,
  onClear,
  onSendToClaude,
  isSending,
}: TranscriptProps) {
  const [copied, setCopied] = useState(false);

  const handleCopy = useCallback(async () => {
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (err) {
      console.error('Failed to copy:', err);
    }
  }, [text]);

  return (
    <div className="flex flex-col gap-3 w-full">
      <textarea
        value={text}
        onChange={(e) => onChange(e.target.value)}
        placeholder="Transcribed text will appear here..."
        className="
          w-full h-32 p-3
          bg-slate-800 text-gray-100
          rounded-lg border border-slate-600
          resize-none
          placeholder-gray-500
          focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent
          text-sm leading-relaxed
        "
      />

      <div className="flex gap-2">
        <button
          onClick={handleCopy}
          disabled={!text}
          className="
            flex-1 py-2 px-3
            bg-slate-700 hover:bg-slate-600
            disabled:bg-slate-800 disabled:text-gray-600 disabled:cursor-not-allowed
            text-gray-200 text-sm font-medium
            rounded-lg
            transition-colors duration-200
            flex items-center justify-center gap-2
          "
        >
          {copied ? (
            <>
              <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <path d="M20 6L9 17l-5-5" />
              </svg>
              Copied!
            </>
          ) : (
            <>
              <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <rect x="9" y="9" width="13" height="13" rx="2" />
                <path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1" />
              </svg>
              Copy
            </>
          )}
        </button>

        <button
          onClick={onClear}
          disabled={!text}
          className="
            py-2 px-3
            bg-slate-700 hover:bg-slate-600
            disabled:bg-slate-800 disabled:text-gray-600 disabled:cursor-not-allowed
            text-gray-200 text-sm font-medium
            rounded-lg
            transition-colors duration-200
          "
        >
          <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M18 6L6 18M6 6l12 12" />
          </svg>
        </button>

        <button
          onClick={onSendToClaude}
          disabled={!text || isSending}
          className="
            flex-1 py-2 px-3
            bg-blue-600 hover:bg-blue-500
            disabled:bg-slate-800 disabled:text-gray-600 disabled:cursor-not-allowed
            text-white text-sm font-medium
            rounded-lg
            transition-colors duration-200
            flex items-center justify-center gap-2
          "
        >
          {isSending ? (
            <>
              <svg className="w-4 h-4 animate-spin" viewBox="0 0 24 24">
                <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
                <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" />
              </svg>
              Sending...
            </>
          ) : (
            <>
              <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <path d="M22 2L11 13M22 2l-7 20-4-9-9-4 20-7z" />
              </svg>
              Send to Claude
            </>
          )}
        </button>
      </div>
    </div>
  );
}
