import { copyFileSync, readFileSync, writeFileSync } from 'fs';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = resolve(__dirname, '..');
const dist = resolve(root, 'dist');

// Copy manifest.json
copyFileSync(resolve(root, 'manifest.json'), resolve(dist, 'manifest.json'));

// Fix HTML files: remove crossorigin and modulepreload for Chrome extension compatibility
for (const htmlFile of ['popup.html', 'options.html']) {
  const filePath = resolve(dist, htmlFile);
  let html = readFileSync(filePath, 'utf-8');

  // Remove crossorigin attributes
  html = html.replace(/ crossorigin/g, '');

  // Remove modulepreload link tags (unnecessary in Chrome extensions)
  html = html.replace(/<link rel="modulepreload"[^>]*>\n?/g, '');

  writeFileSync(filePath, html);
}

console.log('Manifest copied and HTML files patched');
