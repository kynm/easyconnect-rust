export interface ApiResponse<T> {
  status: 'success' | 'error'
  data: T
  code?: string
  message?: string
}

export interface AuthUser {
  public_id: string
  name: string
  username: string | null
  email: string | null
  default_role: string | null
  active_workspace_public_id: string | null
  active_workspace_role: string | null
  is_admin: boolean
}

export interface WorkspaceItem {
  public_id: string
  name: string
  role: string
}

export interface NotificationItem {
  public_id: string
  title: string
  body: string
  notification_type: string
  priority: string
  action_url: string | null
  read_at: string | null
  created_at: string | null
}

export interface ClassItem {
  public_id: string
  name: string
  subject: string | null
  grade: string | null
  school_year: string | null
  description: string | null
  class_code: string
  join_policy: string
  status: string
  member_role: string
}

const anonymousWrites = new Set([
  '/api/v1/auth/login',
  '/api/v1/admin/login',
  '/api/v1/auth/register',
  '/api/v1/auth/forgot-password',
  '/api/v1/auth/reset-password',
  '/api/v1/auth/google/callback',
  '/api/v1/auth/recover-account'
])
const sessionEndpoint = '/api/v1/auth/session'
const csrfHeader = 'x-csrf-token'
let csrf: string | null = null

async function refreshCsrf() {
  const session = await fetch(sessionEndpoint, { credentials: 'same-origin', cache: 'no-store' })
  csrf = session.ok ? session.headers.get(csrfHeader) : null
  await session.body?.cancel()
}

async function request(url: string, init: RequestInit, headers: Headers) {
  const method = init.method?.toUpperCase() ?? 'GET'
  const endpoint = new URL(url, window.location.href)
  const sameOriginApi = endpoint.origin === window.location.origin && endpoint.pathname.startsWith('/api/')
  const needsCsrf = sameOriginApi && ['POST', 'PUT', 'PATCH', 'DELETE'].includes(method)
    && !anonymousWrites.has(endpoint.pathname)
  const fetchOptions: RequestInit = { credentials: 'same-origin', ...init, headers }
  if (needsCsrf) {
    if (!csrf) await refreshCsrf()
    if (csrf) headers.set(csrfHeader, csrf)
  }
  let res = await fetch(url, fetchOptions)
  if (needsCsrf && res.status === 403 && (await res.clone().json().catch(() => null))?.code === 'INVALID_CSRF_TOKEN') {
    await res.body?.cancel()
    await refreshCsrf()
    if (csrf) headers.set(csrfHeader, csrf)
    else headers.delete(csrfHeader)
    res = await fetch(url, fetchOptions)
  }
  if (sameOriginApi && endpoint.pathname === sessionEndpoint) {
    csrf = res.ok ? res.headers.get(csrfHeader) : null
  }
  return res
}

export async function apiResponse<T, M = unknown>(url: string, init: RequestInit = {}): Promise<ApiResponse<T> & { meta?: M }> {
  const headers = new Headers(init.headers)
  if (!headers.has('Content-Type')) headers.set('Content-Type', 'application/json')
  if (!headers.has('Accept')) headers.set('Accept', 'application/json')
  const res = await request(url, init, headers)
  const json = await res.json().catch(() => null)
  if (!res.ok) {
    throw new Error(json?.message || `HTTP ${res.status}`)
  }
  if (typeof json?.data?.csrf_token === 'string' && anonymousWrites.has(url)) csrf = json.data.csrf_token
  if (url === '/api/v1/auth/logout') csrf = null
  return json as ApiResponse<T> & { meta?: M }
}

export async function apiRequest<T>(url: string, init: RequestInit = {}): Promise<T> {
  return (await apiResponse<T>(url, init)).data
}

export async function beginGoogleLogin() {
  const { authorization_url } = await apiRequest<{ authorization_url: string }>('/api/v1/auth/google/url')
  window.location.assign(authorization_url)
}

export async function apiUpload<T>(url: string, formData: FormData): Promise<T> {
  const res = await request(url, { method: 'POST', body: formData }, new Headers({ Accept: 'application/json' }))
  const json = await res.json().catch(() => null)
  if (!res.ok) {
    throw new Error(json?.message || `HTTP ${res.status}`)
  }
  return (json as ApiResponse<T>).data
}
