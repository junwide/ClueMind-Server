import { ClueMindApi } from '../shared/api';

/** Capture the visible area of the current tab as an image Drop. */
export async function captureFullPage(_tabId: number): Promise<void> {
  const dataUrl = await chrome.tabs.captureVisibleTab(chrome.windows.WINDOW_ID_CURRENT, { format: 'png' });
  const blob = dataUrlToBlob(dataUrl);
  await ClueMindApi.createImageDrop(blob);
}

/** Inject content script for area selection, then capture and crop. */
export async function captureArea(tabId: number): Promise<void> {
  // Inject the selection overlay
  await chrome.scripting.executeScript({
    target: { tabId },
    files: ['content.js'],
  });

  // Send message to content script to start selection
  const response = await chrome.tabs.sendMessage(tabId, { action: 'start-area-select' });

  if (response?.coords) {
    const { x, y, width, height } = response.coords;
    const dataUrl = await chrome.tabs.captureVisibleTab(chrome.windows.WINDOW_ID_CURRENT, { format: 'png' });
    const croppedBlob = await cropImage(dataUrl, x, y, width, height);
    await ClueMindApi.createImageDrop(croppedBlob);
  }
}

function dataUrlToBlob(dataUrl: string): Blob {
  const [header, data] = dataUrl.split(',');
  const mime = header.match(/:(.*?);/)?.[1] ?? 'image/png';
  const binary = atob(data);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return new Blob([bytes], { type: mime });
}

async function cropImage(
  dataUrl: string,
  x: number,
  y: number,
  width: number,
  height: number,
): Promise<Blob> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => {
      const canvas = new OffscreenCanvas(width, height);
      const ctx = canvas.getContext('2d')!;
      ctx.drawImage(img, x, y, width, height, 0, 0, width, height);
      canvas.convertToBlob({ type: 'image/png' }).then(resolve);
    };
    img.src = dataUrl;
  });
}
