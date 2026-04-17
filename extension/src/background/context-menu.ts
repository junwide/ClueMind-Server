import { ClueMindApi } from '../shared/api';

export function registerContextMenus() {
  chrome.contextMenus.create({
    id: 'cluemind-save-text',
    title: 'Save selection as Drop',
    contexts: ['selection'],
  });

  chrome.contextMenus.create({
    id: 'cluemind-save-url',
    title: 'Save page URL as Drop',
    contexts: ['page'],
  });

  chrome.contextMenus.create({
    id: 'cluemind-screenshot-full',
    title: 'Capture full page screenshot',
    contexts: ['page'],
  });

  chrome.contextMenus.create({
    id: 'cluemind-screenshot-area',
    title: 'Capture area screenshot',
    contexts: ['page'],
  });
}

export async function handleContextMenuClick(
  info: chrome.contextMenus.OnClickData,
  tab?: chrome.tabs.Tab,
): Promise<void> {
  switch (info.menuItemId) {
    case 'cluemind-save-text': {
      const text = info.selectionText;
      if (text) await ClueMindApi.createTextDrop(text);
      break;
    }
    case 'cluemind-save-url': {
      const url = info.pageUrl;
      const title = tab?.title;
      if (url) await ClueMindApi.createUrlDrop(url, title);
      break;
    }
    case 'cluemind-screenshot-full': {
      if (tab?.id) {
        const { captureFullPage } = await import('./screenshot');
        await captureFullPage(tab.id);
      }
      break;
    }
    case 'cluemind-screenshot-area': {
      if (tab?.id) {
        const { captureArea } = await import('./screenshot');
        await captureArea(tab.id);
      }
      break;
    }
  }
}
