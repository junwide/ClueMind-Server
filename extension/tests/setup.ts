import '@testing-library/jest-dom'

// Mock chrome.storage API
const storageStore: Record<string, string> = {};
const localStorageStore: Record<string, string> = {};

Object.defineProperty(globalThis, 'chrome', {
  value: {
    storage: {
      sync: {
        get: vi.fn((keys: string | string[]) => {
          const keyList = Array.isArray(keys) ? keys : [keys];
          const result: Record<string, string> = {};
          for (const k of keyList) {
            if (k in storageStore) result[k] = storageStore[k];
          }
          return Promise.resolve(result);
        }),
        set: vi.fn((items: Record<string, string>) => {
          Object.assign(storageStore, items);
          return Promise.resolve();
        }),
      },
      local: {
        get: vi.fn((key: string) => {
          return Promise.resolve(key in localStorageStore ? { [key]: localStorageStore[key] } : {});
        }),
        set: vi.fn((items: Record<string, string>) => {
          Object.assign(localStorageStore, items);
          return Promise.resolve();
        }),
      },
    },
    contextMenus: {
      create: vi.fn(),
      onClicked: { addListener: vi.fn() },
    },
    runtime: {
      onInstalled: { addListener: vi.fn() },
    },
    tabs: {
      query: vi.fn(),
      captureVisibleTab: vi.fn(),
    },
    scripting: {
      executeScript: vi.fn(),
    },
  },
  writable: true,
});
