import { defineConfig } from 'vite';

export default defineConfig({
    // Project root directory
    root: 'src',
    build: {
        // Relative to the root
        outDir: '../dist',
        emptyOutDir: true,
    },
    // Optimize Tauri packages
    optimizeDeps: {
        include: ['@tauri-apps/api', '@tauri-apps/plugin-store'],
    },
});
