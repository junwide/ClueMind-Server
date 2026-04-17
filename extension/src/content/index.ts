// Content script: area selection overlay for screenshot cropping

interface SelectCoords {
  x: number;
  y: number;
  width: number;
  height: number;
}

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg.action === 'start-area-select') {
    startAreaSelect().then(sendResponse);
    return true; // keep channel open for async response
  }
});

async function startAreaSelect(): Promise<{ coords: SelectCoords | null }> {
  return new Promise((resolve) => {
    const overlay = document.createElement('div');
    overlay.style.cssText = `
      position: fixed; top: 0; left: 0; width: 100vw; height: 100vh;
      z-index: 2147483647; cursor: crosshair; background: rgba(0,0,0,0.15);
    `;

    const box = document.createElement('div');
    box.style.cssText = `
      position: absolute; border: 2px dashed #3b82f6;
      background: rgba(59,130,246,0.1); pointer-events: none;
    `;

    overlay.appendChild(box);
    document.body.appendChild(overlay);

    let startX = 0, startY = 0;

    overlay.addEventListener('mousedown', (e) => {
      startX = e.clientX;
      startY = e.clientY;
      box.style.left = `${startX}px`;
      box.style.top = `${startY}px`;
      box.style.width = '0px';
      box.style.height = '0px';
    });

    overlay.addEventListener('mousemove', (e) => {
      const w = e.clientX - startX;
      const h = e.clientY - startY;
      box.style.width = `${Math.abs(w)}px`;
      box.style.height = `${Math.abs(h)}px`;
      box.style.left = `${Math.min(startX, e.clientX)}px`;
      box.style.top = `${Math.min(startY, e.clientY)}px`;
    });

    overlay.addEventListener('mouseup', (e) => {
      const x = Math.min(startX, e.clientX);
      const y = Math.min(startY, e.clientY);
      const width = Math.abs(e.clientX - startX);
      const height = Math.abs(e.clientY - startY);

      document.body.removeChild(overlay);

      if (width > 10 && height > 10) {
        // Scale for devicePixelRatio
        const dpr = window.devicePixelRatio || 1;
        resolve({
          coords: {
            x: Math.round(x * dpr),
            y: Math.round(y * dpr),
            width: Math.round(width * dpr),
            height: Math.round(height * dpr),
          },
        });
      } else {
        resolve({ coords: null });
      }
    });
  });
}
