import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import { fileURLToPath, URL } from 'node:url';

export default defineConfig({
  define: {'process.env.NODE_ENV': JSON.stringify('production'), 'process.env.VITE_LOGGER_ENABLED': JSON.stringify('false')},
  plugins: [vue()],
  build: {
    outDir: '../assets/viewer', emptyOutDir: true, cssCodeSplit: false,
    lib: { entry: fileURLToPath(new URL('./src/main.js', import.meta.url)), formats: ['es'], fileName: () => 'viewer.js', cssFileName: 'viewer' },
  },
});
