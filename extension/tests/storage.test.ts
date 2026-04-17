import { describe, it, expect } from 'vitest';
import { getConfig, saveConfig, getCachedDrops, setCachedDrops } from '../src/shared/storage';

describe('storage', () => {
  it('getConfig returns defaults when empty', async () => {
    const config = await getConfig();
    expect(config.serverUrl).toBe('http://localhost:3817');
    expect(config.authToken).toBe('');
  });

  it('saveConfig persists and getConfig retrieves', async () => {
    await saveConfig({ serverUrl: 'http://my-server:3817', authToken: 'tok123' });
    const config = await getConfig();
    expect(config.serverUrl).toBe('http://my-server:3817');
    expect(config.authToken).toBe('tok123');
  });

  it('getCachedDrops returns empty array when no cache', async () => {
    const drops = await getCachedDrops();
    expect(drops).toEqual([]);
  });

  it('setCachedDrops persists and getCachedDrops retrieves', async () => {
    const mockDrops = [
      { id: '1', content: { type: 'text', text: 'test' }, metadata: { source: 'browser', tags: [], relatedFrameworkIds: [] }, createdAt: '', updatedAt: '', status: 'raw' as const },
    ];
    await setCachedDrops(mockDrops);
    const drops = await getCachedDrops();
    expect(drops).toHaveLength(1);
    expect(drops[0].id).toBe('1');
  });
});
