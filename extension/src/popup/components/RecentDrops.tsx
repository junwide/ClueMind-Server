import { useState, useEffect, useCallback } from 'react';
import { ClueMindApi } from '../../shared/api';
import { getCachedDrops, setCachedDrops } from '../../shared/storage';
import type { ServerDrop } from '../../shared/types';

function formatTime(iso: string): string {
  const d = new Date(iso);
  const now = new Date();
  const diffMs = now.getTime() - d.getTime();
  const diffMin = Math.floor(diffMs / 60000);
  if (diffMin < 1) return 'Just now';
  if (diffMin < 60) return `${diffMin}m ago`;
  const diffHr = Math.floor(diffMin / 60);
  if (diffHr < 24) return `${diffHr}h ago`;
  return d.toLocaleDateString();
}

function dropPreview(drop: ServerDrop): string {
  const c = drop.content;
  switch (c.type) {
    case 'text': return c.text.slice(0, 80);
    case 'url': return c.title ?? c.url;
    case 'image': return c.ocrText ?? 'Image';
    case 'file': return c.path.split('/').pop() ?? 'File';
    case 'voice': return c.transcription ?? 'Voice';
  }
}

function typeIcon(type: string): string {
  const icons: Record<string, string> = { text: 'T', url: 'L', image: 'I', file: 'F', voice: 'V' };
  return icons[type] ?? '?';
}

export function RecentDrops({ refreshKey }: { refreshKey: number }) {
  const [drops, setDrops] = useState<ServerDrop[]>([]);

  const fetchDrops = useCallback(async () => {
    try {
      const res = await ClueMindApi.listDrops(20);
      setDrops(res.items);
      await setCachedDrops(res.items);
    } catch {
      const cached = await getCachedDrops();
      setDrops(cached);
    }
  }, []);

  useEffect(() => { fetchDrops(); }, [fetchDrops, refreshKey]);

  if (drops.length === 0) {
    return <p className="text-xs text-gray-400 text-center py-3">No drops yet</p>;
  }

  return (
    <ul className="divide-y divide-gray-100 max-h-60 overflow-y-auto">
      {drops.map((d) => (
        <li key={d.id} className="px-2 py-1.5 flex items-start gap-2">
          <span className="text-xs font-mono text-gray-400 mt-0.5 w-4 text-center flex-shrink-0">
            {typeIcon(d.content.type)}
          </span>
          <div className="min-w-0 flex-1">
            <p className="text-sm text-gray-800 truncate">{dropPreview(d)}</p>
            <p className="text-xs text-gray-400">{formatTime(d.createdAt)}</p>
          </div>
        </li>
      ))}
    </ul>
  );
}
