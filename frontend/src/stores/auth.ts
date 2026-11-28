import { defineStore } from 'pinia'
import { ref } from 'vue'
import { apiRequest, type AuthUser, type WorkspaceItem } from '../services/api'

export const useAuthStore = defineStore('auth', () => {
  const user = ref<AuthUser | null>(null)
  const csrfToken = ref<string | null>(null)
  const workspaces = ref<WorkspaceItem[]>([])
  const unreadCount = ref(0)
  const loaded = ref(false)

  async function fetchSession() {
    try {
      user.value = await apiRequest<AuthUser>('/api/v1/auth/session')
      await Promise.all([fetchWorkspaces(), fetchUnreadCount()])
    } catch {
      user.value = null
      workspaces.value = []
      unreadCount.value = 0
    } finally {
      loaded.value = true
    }
  }

  async function fetchWorkspaces() {
    if (!user.value) return
    try {
      workspaces.value = await apiRequest<WorkspaceItem[]>('/api/v1/workspaces')
    } catch {
      workspaces.value = []
    }
  }

  async function fetchUnreadCount() {
    if (!user.value) return
    try {
      const res = await apiRequest<{ unread_count: number }>('/api/v1/notifications/unread-count')
      unreadCount.value = res.unread_count
    } catch {
      unreadCount.value = 0
    }
  }

  async function switchWorkspace(publicId: string) {
    const updated = await apiRequest<AuthUser>(
      `/api/v1/workspaces/${encodeURIComponent(publicId)}/switch`,
      { method: 'POST', body: '{}' }
    )
    user.value = updated
    return updated
  }

  async function switchRole(publicId: string, role: string) {
    const updated = await apiRequest<AuthUser>(
      `/api/v1/workspaces/${encodeURIComponent(publicId)}/role`,
      { method: 'POST', body: JSON.stringify({ role }) }
    )
    user.value = updated
    return updated
  }

  async function login(identifier: string, password: string, admin = false, remember = false) {
    const endpoint = admin ? '/api/v1/admin/login' : '/api/v1/auth/login'
    const res = await apiRequest<{ user: AuthUser; csrf_token: string }>(endpoint, {
      method: 'POST',
      body: JSON.stringify({ identifier, password, remember })
    })
    user.value = res.user
    csrfToken.value = res.csrf_token
    loaded.value = true
    await Promise.all([fetchWorkspaces(), fetchUnreadCount()])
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
    await Promise.all([fetchWorkspaces(), fetchUnreadCount()])
    return res
  }

  function clearSession() {
    user.value = null
    csrfToken.value = null
    workspaces.value = []
    unreadCount.value = 0
  }

  async function logout() {
    await apiRequest('/api/v1/auth/logout', { method: 'POST' }).catch(() => {})
    clearSession()
  }

  return {
    user,
    csrfToken,
    workspaces,
    unreadCount,
    loaded,
    fetchSession,
    fetchWorkspaces,
    fetchUnreadCount,
    switchWorkspace,
    switchRole,
    login,
    register,
    clearSession,
    logout
  }
})
