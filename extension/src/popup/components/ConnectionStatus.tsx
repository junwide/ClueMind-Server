import { useState, useEffect } from 'react';
import { ClueMindApi } from '../../shared/api';

export function ConnectionStatus() {
  const [status, setStatus] = useState<'checking' | 'connected' | 'error'>('checking');

  useEffect(() => {
    ClueMindApi.healthCheck()
      .then(() => setStatus('connected'))
      .catch(() => setStatus('error'));
  }, []);

  const colors = {
    checking: 'bg-gray-300 animate-pulse',
    connected: 'bg-green-400',
    error: 'bg-red-400',
  };

  const labels = {
    checking: 'Checking...',
    connected: 'Connected',
    error: 'Disconnected',
  };

  return (
    <div className="flex items-center gap-1.5 text-xs text-gray-400">
      <span className={`inline-block w-2 h-2 rounded-full ${colors[status]}`} />
      <span>{labels[status]}</span>
    </div>
  );
}
