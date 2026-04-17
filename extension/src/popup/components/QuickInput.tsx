import { useState, useCallback } from 'react';
import { ClueMindApi } from '../../shared/api';

interface Props {
  onCreated?: () => void;
}

export function QuickInput({ onCreated }: Props) {
  const [text, setText] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);

  const handleSubmit = useCallback(async () => {
    if (!text.trim()) return;
    setSubmitting(true);
    setMessage(null);
    try {
      await ClueMindApi.createTextDrop(text.trim());
      setText('');
      setMessage({ ok: true, text: 'Saved!' });
      onCreated?.();
      setTimeout(() => setMessage(null), 1500);
    } catch (err) {
      setMessage({ ok: false, text: String(err) });
    } finally {
      setSubmitting(false);
    }
  }, [text, onCreated]);

  return (
    <div className="flex gap-2">
      <input
        type="text"
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => e.key === 'Enter' && handleSubmit()}
        placeholder="Quick capture..."
        className="flex-1 px-3 py-1.5 text-sm border border-gray-300 rounded-lg focus:ring-1 focus:ring-blue-500 focus:border-blue-500"
        autoFocus
      />
      <button
        onClick={handleSubmit}
        disabled={submitting || !text.trim()}
        className="px-3 py-1.5 text-sm bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50"
      >
        {submitting ? '...' : 'Drop'}
      </button>
      {message && (
        <span className={`text-xs self-center ${message.ok ? 'text-green-600' : 'text-red-600'}`}>
          {message.text}
        </span>
      )}
    </div>
  );
}
