import { describe, expect, it } from 'vitest'
import { router } from '../router'

describe('EasyConnect Vue 3 Router & Independence', () => {
  it('registers all 15 public SEO/legal/guide routes plus invitation & app routes', () => {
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
      '/teacher/dashboard',
      '/student/dashboard',
      '/student/assignments',
      '/student/quiz/:publicId',
      '/admin/dashboard'
    ]
    for (const p of expected) {
      expect(paths).toContain(p)
    }
  })

  it('contains zero legacy EasyCheck routes', () => {
    const paths = router.getRoutes().map((r) => r.path)
    for (const forbidden of ['/diem-danh', '/hoc-phi', '/phu-huynh', '/easyconnect-va-easycheck', '/portal']) {
      expect(paths).not.toContain(forbidden)
    }
  })
})
