import preact from '@preact/preset-vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [preact()],
  build: {
    outDir: 'dist',
    assetsDir: 'assets',
    target: ['safari15', 'chrome100'],
    modulePreload: { polyfill: false },
  },
});
