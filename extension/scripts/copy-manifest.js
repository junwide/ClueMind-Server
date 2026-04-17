import { copyFileSync } from 'fs';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = resolve(__dirname, '..');
const dist = resolve(root, 'dist');

// Copy manifest.json
copyFileSync(resolve(root, 'manifest.json'), resolve(dist, 'manifest.json'));

console.log('Manifest copied to dist/');
