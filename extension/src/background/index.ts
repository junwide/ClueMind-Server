import { registerContextMenus, handleContextMenuClick } from './context-menu';

// Register context menus on install
chrome.runtime.onInstalled.addListener(() => {
  registerContextMenus();
});

// Handle context menu clicks
chrome.contextMenus.onClicked.addListener((info, tab) => {
  handleContextMenuClick(info, tab).catch((err) => {
    console.error('ClueMind context menu error:', err);
  });
});
