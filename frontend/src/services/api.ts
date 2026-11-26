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

export async function apiResponse<T, M = unknown>(url: string, init: RequestInit = {}): Promise<ApiResponse<T> & { meta?: M }> {
  const res = await fetch(url, {
    credentials: 'same-origin',
    headers: {
      'Content-Type': 'application/json',
      Accept: 'application/json',
      ...(init.headers || {})
    },
    ...init
  })

  const json = await res.json().catch(() => null)
  if (!res.ok) {
    throw new Error(json?.message || `HTTP ${res.status}`)
  }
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
  const res = await fetch(url, {
    method: 'POST',
    credentials: 'same-origin',
    headers: {
      Accept: 'application/json'
    },
    body: formData
  })
  const json = await res.json().catch(() => null)
  if (!res.ok) {
    throw new Error(json?.message || `HTTP ${res.status}`)
  }
  return (json as ApiResponse<T>).data
}
