import { describe, expect, it } from 'vitest'
import { router } from '../router'

describe('EasyConnect Vue 3 Router & Independence', () => {
  it('registers all public, auth, teacher, student, and admin routes', () => {
    const paths = router.getRoutes().map((r) => r.path)
    const expected = [
      '/',
      '/gioi-thieu',
      '/tinh-nang',
      '/hoc-sinh',
      '/trung-tam-giao-duc',
      '/ket-qua-hoc-tap',
      '/huong-dan-cai-dat',
      '/huong-dan',
      '/huong-dan/:role',
      '/huong-dan/:role/:slug',
      '/faq',
      '/bao-mat',
      '/pricing',
      '/support',
      '/privacy-policy',
      '/terms-of-service',
      '/data-deletion',
      '/j/:token',
      '/login',
      '/register',
      '/onboarding',
      '/account/security',
      '/recover-account',
      '/reset-password/:token?',
      '/teacher/dashboard',
      '/teacher/classes',
      '/teacher/classes/:publicId',
      '/teacher/content',
      '/teacher/assignments',
      '/teacher/questions',
      '/teacher/exam-import',
      '/teacher/quizzes',
      '/teacher/quizzes/:publicId/analytics',
      '/teacher/connect-google-drive',
      '/teacher/subscription',
      '/teacher/settings',
      '/student/dashboard',
      '/student/join-class',
      '/student/assignments',
      '/student/account',
      '/student/attempts/:publicId/review',
      '/student/classes/:publicId',
      '/student/quiz/:publicId',
      '/admin/login',
      '/admin/dashboard',
      '/admin/teachers',
      '/admin/tenants',
      '/admin/plans',
      '/admin/subscriptions',
      '/admin/orders',
      '/admin/payments',
      '/admin/revenue',
      '/admin/analytics',
      '/admin/notifications',
      '/admin/audit-logs',
      '/admin/administrators',
      '/admin/system/deployment'
    ]
    for (const p of expected) {
      expect(paths).toContain(p)
    }
  })

  it('contains zero legacy EasyCheck routes', () => {
    const paths = router.getRoutes().map((r) => r.path)
    for (const forbidden of [
      '/diem-danh',
      '/hoc-phi',
      '/phu-huynh',
      '/easyconnect-va-easycheck',
      '/portal'
    ]) {
      expect(paths).not.toContain(forbidden)
    }
  })
})
