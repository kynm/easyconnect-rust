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
  has_cover?: boolean
  public_roadmap?: boolean
  allow_student_posts?: boolean
  owner_teacher_name?: string | null
}

export interface SubscriptionSummary {
  package_code: string
  package_name: string
  status: string
  max_active_classes: number | null
  active_classes_count: number
  storage_used_bytes: number
  expires_at: string | null
}

export interface DashboardQuota {
  package_code: string
  package_name: string
  active_classes_count: number
  max_active_classes: number | null
  percent: number
}

export interface DashboardClassItem {
  public_id: string
  name: string
  class_code: string
  subject: string | null
  grade: string | null
  school_year: string | null
  status: string
  member_role: string
  is_owner: boolean
  owner_name: string
  has_cover: boolean
  students_count: number
  assignments_count: number
  schedule_summary: string[]
}

export interface UpcomingLessonItem {
  class_public_id: string
  class_name: string
  schedule_public_id: string
  day_of_week: number
  date: string
  start_time: string
  end_time: string
  starts_at: string
  ends_at: string
  room: string | null
  note: string | null
  status: 'ongoing' | 'today' | 'upcoming'
  days_until: number
}

export interface RecentQuizItem {
  public_id: string
  quiz_title: string
  class_public_id: string
  class_name: string
  duration_minutes: number | null
  close_at: string | null
}

export interface RecentActivityItem {
  action: string
  created_at: string | null
}

export interface TeacherDashboardStats {
  active_classes: number
  owned_active_classes: number
  max_active_classes: number | null
  total_students: number
  unique_students: number
  pending_submissions: number
  pending_join_requests: number
  total_quizzes: number
  total_assignments: number
}

export interface TeacherDashboardPayload {
  role: 'teacher'
  standalone: boolean
  stats: TeacherDashboardStats
  quota: DashboardQuota
  classes: DashboardClassItem[]
  upcoming_lessons: UpcomingLessonItem[]
  recent_quizzes: RecentQuizItem[]
  recent_activities: RecentActivityItem[]
}

export interface StudentDashboardPayload {
  role: 'student'
  standalone: boolean
  stats: Record<string, number>
}

export type DashboardPayload = TeacherDashboardPayload | StudentDashboardPayload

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
  if (sameOriginApi && res.status === 401) {
    csrf = null
    if (!anonymousWrites.has(endpoint.pathname) && endpoint.pathname !== sessionEndpoint) {
      window.dispatchEvent(new CustomEvent('ec:unauthorized'))
    }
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
