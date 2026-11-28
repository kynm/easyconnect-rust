import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { router } from './router'
import { useAuthStore } from './stores/auth'
import './assets/tokens.css'
import './services/install-device'

const app = createApp(App)
const pinia = createPinia()
app.use(pinia)
app.use(router)

const protectedPrefixes = ['/teacher', '/student', '/admin', '/account', '/onboarding']
let redirectingToLogin = false

window.addEventListener('ec:unauthorized', () => {
  const auth = useAuthStore(pinia)
  auth.clearSession()
  const current = router.currentRoute.value
  const isProtected = protectedPrefixes.some(
    (prefix) => current.path === prefix || current.path.startsWith(`${prefix}/`)
  )
  const isLoginRoute = current.path === '/login' || current.path === '/admin/login'
  if (!isProtected || isLoginRoute || redirectingToLogin) return
  redirectingToLogin = true
  const loginPath = current.path.startsWith('/admin') ? '/admin/login' : '/login'
  void router.replace({ path: loginPath, query: { redirect: current.fullPath } }).finally(() => {
    redirectingToLogin = false
  })
})

app.mount('#app')
