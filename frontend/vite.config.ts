import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { VitePWA } from 'vite-plugin-pwa'

const backend = process.env.EASYCONNECT_DEV_BACKEND ?? 'http://127.0.0.1:8091'

export default defineConfig({
  plugins: [
    vue(),
    VitePWA({
      registerType: 'autoUpdate',
      manifest: false, // Served dynamically by Rust /manifest.webmanifest (tenant-aware)
      workbox: {
        cleanupOutdatedCaches: true,
        importScripts: ['/push-sw.js'],
        // Strict security rule: NEVER cache API, auth, private files, or exam endpoints
        navigateFallbackDenylist: [/^\/app(?:\?|$)/, /^\/api\//, /^\/auth\//, /^\/reset-password(?:[/?]|$)/, /^\/j\//, /^\/files\//, /^\/resources\//, /^\/metrics/],
        runtimeCaching: [
          {
            urlPattern: ({ url }) => url.pathname.startsWith('/assets/') || url.pathname.startsWith('/images/'),
            handler: 'CacheFirst',
            options: {
              cacheName: 'easyconnect-rust-static-v1',
              expiration: { maxEntries: 100, maxAgeSeconds: 60 * 60 * 24 * 30 }
            }
          }
        ]
      }
    })
  ],
  server: {
    port: 5173,
    proxy: {
      '^/app(?:\\?|$)': backend,
      '/api': backend,
      '/manifest.webmanifest': backend,
      '/health': backend
    }
  }
})
