interface StatusBarProps {
  status: 'idle' | 'recording' | 'transcribing' | 'sending' | 'error';
  error?: string | null;
}

export function StatusBar({ status, error }: StatusBarProps) {
  const getStatusColor = () => {
    switch (status) {
      case 'recording':
        return 'bg-red-500';
      case 'transcribing':
        return 'bg-yellow-500';
      case 'sending':
        return 'bg-blue-500';
      case 'error':
        return 'bg-red-600';
      default:
        return 'bg-green-500';
    }
  };

  const getStatusText = () => {
    switch (status) {
      case 'recording':
        return 'Recording...';
      case 'transcribing':
        return 'Transcribing...';
      case 'sending':
        return 'Sending to Claude...';
      case 'error':
        return error || 'An error occurred';
      default:
        return 'Ready';
    }
  };

  return (
    <div className="flex items-center gap-2 px-3 py-1.5 bg-slate-800 rounded-full">
      <span
        className={`w-2 h-2 rounded-full ${getStatusColor()} ${
          status === 'recording' || status === 'transcribing' || status === 'sending'
            ? 'animate-pulse'
            : ''
        }`}
      />
      <span className="text-xs text-gray-400 font-medium truncate max-w-[200px]">
        {getStatusText()}
      </span>
    </div>
  );
}
