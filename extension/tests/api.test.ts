import { describe, it, expect, vi, beforeEach } from 'vitest';
import { ClueMindApi } from '../src/shared/api';
import { getConfig, saveConfig } from '../src/shared/storage';

// Mock fetch globally
const mockFetch = vi.fn();
globalThis.fetch = mockFetch;

// Mock storage to return known config
vi.mock('../src/shared/storage', async (importOriginal) => {
  const orig = await importOriginal<typeof import('../src/shared/storage')>();
  return {
    ...orig,
    getConfig: vi.fn(),
    saveConfig: vi.fn(),
  };
});

const mockGetConfig = getConfig as ReturnType<typeof vi.fn>;

describe('ClueMindApi', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockGetConfig.mockResolvedValue({
      serverUrl: 'http://localhost:3817',
      authToken: 'test-token',
    });
  });

  it('healthCheck returns version', async () => {
    mockFetch.mockResolvedValueOnce({
      ok: true,
      json: () => Promise.resolve({ version: '1.0.0' }),
    });
    const version = await ClueMindApi.healthCheck();
    expect(version).toBe('1.0.0');
    expect(mockFetch).toHaveBeenCalledWith(
      'http://localhost:3817/health',
      expect.objectContaining({
        headers: expect.objectContaining({ Authorization: 'Bearer test-token' }),
      }),
    );
  });

  it('healthCheck throws on error', async () => {
    mockFetch.mockResolvedValueOnce({ ok: false, status: 401 });
    await expect(ClueMindApi.healthCheck()).rejects.toThrow('Health check failed: 401');
  });

  it('createTextDrop sends correct body', async () => {
    const mockDrop = { id: '1', content: { type: 'text', text: 'hello' } };
    mockFetch.mockResolvedValueOnce({
      ok: true,
      json: () => Promise.resolve(mockDrop),
    });
    const result = await ClueMindApi.createTextDrop('hello');
    expect(result).toEqual(mockDrop);
    expect(mockFetch).toHaveBeenCalledWith(
      'http://localhost:3817/api/v1/drops/text',
      expect.objectContaining({
        method: 'POST',
        body: JSON.stringify({ text: 'hello' }),
      }),
    );
  });

  it('createUrlDrop sends url and optional title', async () => {
    const mockDrop = { id: '2', content: { type: 'url', url: 'https://example.com' } };
    mockFetch.mockResolvedValueOnce({
      ok: true,
      json: () => Promise.resolve(mockDrop),
    });
    await ClueMindApi.createUrlDrop('https://example.com', 'Example');
    const call = mockFetch.mock.calls[0];
    const body = JSON.parse(call[1].body);
    expect(body).toEqual({ url: 'https://example.com', title: 'Example' });
  });

  it('createImageDrop sends multipart', async () => {
    const mockDrop = { id: '3', content: { type: 'image', path: '/img.png' } };
    mockFetch.mockResolvedValueOnce({
      ok: true,
      json: () => Promise.resolve(mockDrop),
    });
    const blob = new Blob(['fake-image'], { type: 'image/png' });
    await ClueMindApi.createImageDrop(blob, 'ocr text');
    const call = mockFetch.mock.calls[0];
    expect(call[1].body).toBeInstanceOf(FormData);
  });

  it('listDrops sends correct query params', async () => {
    const mockResponse = { items: [], total: 0, limit: 20, offset: 0 };
    mockFetch.mockResolvedValueOnce({
      ok: true,
      json: () => Promise.resolve(mockResponse),
    });
    const result = await ClueMindApi.listDrops(10, 5);
    expect(result).toEqual(mockResponse);
    expect(mockFetch).toHaveBeenCalledWith(
      'http://localhost:3817/api/v1/drops?limit=10&offset=5',
      expect.objectContaining({
        headers: expect.objectContaining({ Authorization: 'Bearer test-token' }),
      }),
    );
  });
});
