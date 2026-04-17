import { copyFileSync, mkdirSync, existsSync } from 'fs';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = resolve(__dirname, '..');
const dist = resolve(root, 'dist');

// Copy manifest.json
copyFileSync(resolve(root, 'manifest.json'), resolve(dist, 'manifest.json'));

// Copy icons
const iconsDir = resolve(dist, 'public');
if (!existsSync(iconsDir)) mkdirSync(iconsDir, { recursive: true });
for (const size of [16, 48, 128]) {
  copyFileSync(
    resolve(root, 'public', `icon-${size}.png`),
    resolve(iconsDir, `icon-${size}.png`),
  );
}

console.log('Manifest and icons copied to dist/');
