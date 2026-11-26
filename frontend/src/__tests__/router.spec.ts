import { describe, expect, it } from 'vitest'
import { router } from '../router'

describe('EasyConnect Vue 3 Router & Independence', () => {
  it('registers all core independent routes', () => {
    const paths = router.getRoutes().map((r) => r.path)
    expect(paths).toContain('/')
    expect(paths).toContain('/pricing')
    expect(paths).toContain('/login')
    expect(paths).toContain('/register')
    expect(paths).toContain('/teacher/dashboard')
    expect(paths).toContain('/student/dashboard')
    expect(paths).toContain('/student/assignments')
    expect(paths).toContain('/student/quiz/:publicId')
    expect(paths).toContain('/admin/dashboard')
  })

  it('contains zero legacy EasyCheck routes', () => {
    const paths = router.getRoutes().map((r) => r.path)
    for (const forbidden of ['/diem-danh', '/hoc-phi', '/phu-huynh', '/easyconnect-va-easycheck', '/portal']) {
      expect(paths).not.toContain(forbidden)
    }
  })
})
