import fs from 'node:fs'
import { fileURLToPath, URL } from 'node:url'

import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import vueDevTools from 'vite-plugin-vue-devtools'

function readAppVersion(): string {
  try {
    const raw = fs.readFileSync(new URL('../VERSION', import.meta.url), 'utf-8')
    const cleaned = raw.trim().replace(/^v/i, '')
    if (cleaned) return cleaned
  } catch {
    // Fallback to package.json version below
  }
  try {
    const pkg = JSON.parse(fs.readFileSync(new URL('./package.json', import.meta.url), 'utf-8'))
    if (pkg.version) return String(pkg.version)
  } catch {
    // Ignore
  }
  return '0.0.0'
}

const appVersion = readAppVersion()

// https://vite.dev/config/
export default defineConfig({
  base: '/_padibase/',
  define: {
    __APP_VERSION__: JSON.stringify(appVersion),
  },
  plugins: [
    vue(),
    vueDevTools(),
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  build: {
    outDir: '../src/ui/static',
    emptyOutDir: true,
    target: 'es2022',
    cssCodeSplit: true,
    rollupOptions: {
      treeshake: true,
      output: {
        manualChunks(id) {
          if (id.includes('node_modules/vue/') || id.includes('node_modules/vue-router/') || id.includes('node_modules/pinia/')) {
            return 'vue-vendor'
          }
          if (id.includes('node_modules/buefy/')) {
            return 'buefy'
          }
        },
      },
    },
  },
  server: {
    port: 5173,
    strictPort: true,
    open: '/_padibase/',
    proxy: {
      '/api': {
        target: 'http://127.0.0.1:8085',
        changeOrigin: true,
      },
    },
  },
})
