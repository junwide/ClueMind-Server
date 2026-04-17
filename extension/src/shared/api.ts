import { getConfig } from './storage';
import type { ServerDrop, ServerDropListResponse } from './types';

export class ClueMindApi {
  static async healthCheck(): Promise<string> {
    const config = await getConfig();
    const res = await fetch(`${config.serverUrl}/health`, {
      headers: { Authorization: `Bearer ${config.authToken}` },
    });
    if (!res.ok) throw new Error(`Health check failed: ${res.status}`);
    const data = await res.json();
    return data.version ?? 'ok';
  }

  static async createTextDrop(text: string): Promise<ServerDrop> {
    const config = await getConfig();
    const res = await fetch(`${config.serverUrl}/api/v1/drops/text`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Authorization: `Bearer ${config.authToken}`,
      },
      body: JSON.stringify({ text }),
    });
    if (!res.ok) throw new Error(`Create text drop failed: ${res.status}`);
    return res.json();
  }

  static async createUrlDrop(url: string, title?: string): Promise<ServerDrop> {
    const config = await getConfig();
    const res = await fetch(`${config.serverUrl}/api/v1/drops/url`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Authorization: `Bearer ${config.authToken}`,
      },
      body: JSON.stringify({ url, title }),
    });
    if (!res.ok) throw new Error(`Create URL drop failed: ${res.status}`);
    return res.json();
  }

  static async createImageDrop(file: Blob, ocrText?: string): Promise<ServerDrop> {
    const config = await getConfig();
    const formData = new FormData();
    formData.append('file', file, 'screenshot.png');
    if (ocrText) formData.append('ocr_text', ocrText);

    const res = await fetch(`${config.serverUrl}/api/v1/drops/image`, {
      method: 'POST',
      headers: { Authorization: `Bearer ${config.authToken}` },
      body: formData,
    });
    if (!res.ok) throw new Error(`Create image drop failed: ${res.status}`);
    return res.json();
  }

  static async listDrops(limit = 20, offset = 0): Promise<ServerDropListResponse> {
    const config = await getConfig();
    const res = await fetch(
      `${config.serverUrl}/api/v1/drops?limit=${limit}&offset=${offset}`,
      { headers: { Authorization: `Bearer ${config.authToken}` } },
    );
    if (!res.ok) throw new Error(`List drops failed: ${res.status}`);
    return res.json();
  }
}
