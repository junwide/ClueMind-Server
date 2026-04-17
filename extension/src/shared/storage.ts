import { STORAGE_KEYS, DEFAULT_SERVER_URL } from './constants';
import type { ServerDrop } from './types';

export interface SyncConfig {
  serverUrl: string;
  authToken: string;
}

export async function getConfig(): Promise<SyncConfig> {
  const result = await chrome.storage.sync.get([
    STORAGE_KEYS.SERVER_URL,
    STORAGE_KEYS.AUTH_TOKEN,
  ]);
  return {
    serverUrl: result[STORAGE_KEYS.SERVER_URL] || DEFAULT_SERVER_URL,
    authToken: result[STORAGE_KEYS.AUTH_TOKEN] || '',
  };
}

export async function saveConfig(config: SyncConfig): Promise<void> {
  await chrome.storage.sync.set({
    [STORAGE_KEYS.SERVER_URL]: config.serverUrl,
    [STORAGE_KEYS.AUTH_TOKEN]: config.authToken,
  });
}

export async function getCachedDrops(): Promise<ServerDrop[]> {
  const result = await chrome.storage.local.get(STORAGE_KEYS.CACHED_DROPS);
  return result[STORAGE_KEYS.CACHED_DROPS] || [];
}

export async function setCachedDrops(drops: ServerDrop[]): Promise<void> {
  await chrome.storage.local.set({ [STORAGE_KEYS.CACHED_DROPS]: drops });
}
