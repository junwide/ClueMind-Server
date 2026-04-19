import { build } from 'vite';
import react from '@vitejs/plugin-react';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';
import { readFileSync, writeFileSync, copyFileSync, mkdirSync, rmSync } from 'fs';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = resolve(__dirname, '..');
const dist = resolve(root, 'dist');

// Clean dist
rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });

async function buildEntry(name, entryPath, opts = {}) {
  const { isHtml = false, isIife = false } = opts;

  const outDir = resolve(dist, `_build_${name}`);
  await build({
    root,
    plugins: [react()],
    base: './',
    configFile: false,
    build: {
      outDir,
      emptyOutDir: true,
      modulePreload: { polyfill: false },
      write: true,
      rollupOptions: {
        input: isHtml ? entryPath : { [name]: entryPath },
        output: {
          entryFileNames: '[name].js',
          assetFileNames: '[name].[ext]',
          ...(isIife ? { format: 'iife', inlineDynamicImports: true } : {}),
        },
      },
    },
  });

  return outDir;
}

async function main() {
  // 1. Build popup as IIFE (self-contained, no imports)
  console.log('Building popup (IIFE)...');
  const popupDir = await buildEntry('popup', resolve(root, 'popup.html'), { isHtml: true });

  // 2. Build options as IIFE
  console.log('Building options (IIFE)...');
  const optionsDir = await buildEntry('options', resolve(root, 'options.html'), { isHtml: true });

  // 3. Build background as ES module (no code splitting needed for single entry)
  console.log('Building background (ESM)...');
  const bgDir = await buildEntry('background', resolve(root, 'src/background/index.ts'));

  // 4. Build content script as ES module
  console.log('Building content (ESM)...');
  const contentDir = await buildEntry('content', resolve(root, 'src/content/index.ts'));

  // Copy files to dist root
  function copyToDist(srcDir, files) {
    for (const f of files) {
      const src = resolve(srcDir, f);
      const dst = resolve(dist, f);
      try {
        copyFileSync(src, dst);
      } catch {
        console.warn(`  Skip: ${f} not found in ${srcDir}`);
      }
    }
  }

  // Popup outputs
  copyToDist(popupDir, ['popup.html', 'popup.js', 'popup.css']);
  // Options outputs
  copyToDist(optionsDir, ['options.html', 'options.js', 'options.css']);
  // Background outputs
  copyToDist(bgDir, ['background.js']);
  // Content outputs
  copyToDist(contentDir, ['content.js']);

  // Copy icons
  for (const size of [16, 48, 128]) {
    copyFileSync(resolve(root, 'public', `icon-${size}.png`), resolve(dist, `icon-${size}.png`));
  }

  // Copy manifest
  copyFileSync(resolve(root, 'manifest.json'), resolve(dist, 'manifest.json'));

  // Patch HTML files: remove crossorigin and modulepreload
  for (const htmlFile of ['popup.html', 'options.html']) {
    const filePath = resolve(dist, htmlFile);
    let html = readFileSync(filePath, 'utf-8');
    html = html.replace(/ crossorigin/g, '');
    html = html.replace(/<link rel="modulepreload"[^>]*>\n?/g, '');
    writeFileSync(filePath, html);
  }

  // Clean up temp build dirs
  for (const d of [popupDir, optionsDir, bgDir, contentDir]) {
    rmSync(d, { recursive: true, force: true });
  }

  console.log('\nBuild complete!');
  console.log('Files:');
  const { readdirSync } = await import('fs');
  readdirSync(dist).forEach(f => console.log(`  ${f}`));
}

main().catch(e => {
  console.error('Build failed:', e);
  process.exit(1);
});
