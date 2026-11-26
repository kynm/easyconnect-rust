import { defineStore } from 'pinia'
import { ref } from 'vue'
import { apiRequest, type AuthUser } from '../services/api'

export const useAuthStore = defineStore('auth', () => {
  const user = ref<AuthUser | null>(null)
  const csrfToken = ref<string | null>(null)
  const loaded = ref(false)

  async function fetchSession() {
    try {
      user.value = await apiRequest<AuthUser>('/api/v1/auth/session')
    } catch {
      user.value = null
    } finally {
      loaded.value = true
    }
  }

  async function login(identifier: string, password: string) {
    const res = await apiRequest<{ user: AuthUser; csrf_token: string }>('/api/v1/auth/login', {
      method: 'POST',
      body: JSON.stringify({ identifier, password })
    })
    user.value = res.user
    csrfToken.value = res.csrf_token
    loaded.value = true
    return res.user
  }

  async function register(payload: {
    name: string
    username: string
    email?: string
    password: string
    role: 'TEACHER' | 'STUDENT'
  }) {
    const res = await apiRequest<{ user: AuthUser; csrf_token: string; recovery_code: string }>(
      '/api/v1/auth/register',
      {
        method: 'POST',
        body: JSON.stringify(payload)
      }
    )
    user.value = res.user
    csrfToken.value = res.csrf_token
    loaded.value = true
    return res
  }

  async function logout() {
    await apiRequest('/api/v1/auth/logout', { method: 'POST' }).catch(() => {})
    user.value = null
    csrfToken.value = null
  }

  return { user, csrfToken, loaded, fetchSession, login, register, logout }
})
