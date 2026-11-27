import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { mkdir } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chromium } from 'playwright-core'

const origin = new URL(process.env.EC_E2E_ORIGIN ?? 'http://127.0.0.1:18091').origin
assert.match(origin, /^http:\/\/(localhost|127\.0\.0\.1):\d+$/)
const output = fileURLToPath(new URL('../../target/migration-qa/playwright-classroom/', import.meta.url))
await mkdir(output, { recursive: true })
const browser = await chromium.launch(process.env.EASYCONNECT_BROWSER_EXE
  ? { executablePath: process.env.EASYCONNECT_BROWSER_EXE }
  : { channel: 'msedge' })

async function register(context, role) {
  const username = `pw_${randomUUID().replaceAll('-', '').slice(0, 20)}`
  const response = await context.request.post('/api/v1/auth/register', {
    data: { name: `QA ${role}`, username, password: `Pw!${randomUUID()}`, role },
  })
  assert.equal(response.status(), 200, `register ${role}`)
  const session = await context.request.get('/api/v1/auth/session')
  assert.equal(session.status(), 200)
  const token = session.headers()['x-csrf-token']
  assert.ok(token)
  return { 'x-csrf-token': token }
}

try {
  const teacher = await browser.newContext({ baseURL: origin })
  const csrf = await register(teacher, 'TEACHER')
  const created = await teacher.request.post('/api/v1/classes', {
    headers: csrf,
    data: { name: 'Lớp kiểm thử bố cục', join_policy: 'AUTO_APPROVE' },
  })
  assert.equal(created.status(), 200)
  const classroom = (await created.json()).data

  const student = await browser.newContext({ baseURL: origin })
  await register(student, 'STUDENT')
  const denied = await student.request.get(`/api/v1/classes/${classroom.public_id}/feed`)
  assert.equal(denied.status(), 403, 'a non-member cannot read the classroom feed')

  const page = await teacher.newPage()
  page.setDefaultTimeout(12000)
  const errors = []
  page.on('pageerror', error => errors.push(error.name))
  page.on('console', message => {
    if (message.type() === 'error') errors.push('console error')
  })
  page.on('response', response => {
    const url = new URL(response.url())
    if (url.origin === origin && response.status() >= 500) {
      errors.push(`${response.status()} ${url.pathname}`)
    }
  })
  await page.goto(`/teacher/classes/${classroom.public_id}`)
  await page.locator('#class-section-manage').click()
  await page.getByRole('button', { name: 'Tạo liên kết mời', exact: true }).click()
  await page.getByRole('img', { name: 'Mã QR của liên kết mời lớp' }).waitFor()
  const invitationPath = `/api/v1/classes/${classroom.public_id}/invite`
  const before = (await (await teacher.request.get(invitationPath)).json()).data.invitation
  await page.getByLabel('Số thành viên tối đa').fill('50')
  await page.getByRole('button', { name: 'Lưu cấu hình' }).click()
  await page.getByText('Đã lưu cấu hình liên kết mời.').waitFor()
  const after = (await (await teacher.request.get(invitationPath)).json()).data.invitation
  assert.equal(after.max_members, 50)
  assert.ok(after.token === before.token, 'saving settings keeps the shared link')
  console.log('PASS invite QR and settings without rotating the link')
  const panels = {
    feed: () => page.getByRole('heading', { name: 'Bài viết trên bảng tin' }),
    roadmap: () => page.getByLabel('Tên giai đoạn'),
    lessons: () => page.getByRole('heading', { name: 'Bài giảng trong lớp' }),
    resources: () => page.getByRole('heading', { name: 'Tài liệu học tập' }),
    assignments: () => page.getByRole('heading', { name: 'Bài tập đã giao' }),
    quizzes: () => page.getByText('Lớp chưa có bài kiểm tra nào.', { exact: true }),
    manage: () => page.getByRole('heading', { name: /^Thành viên lớp/ }),
    gradebook: () => page.getByRole('heading', { name: 'Bảng tổng hợp điểm số' }),
    comments: () => page.getByRole('heading', { name: 'Nhận xét học sinh' }),
  }
  for (const width of [375, 390, 430, 768, 1366]) {
    await page.setViewportSize({ width, height: width < 768 ? 844 : 900 })
    await page.goto(`/teacher/classes/${classroom.public_id}`)
    await page.getByRole('heading', { name: classroom.name, level: 1 }).waitFor()
    for (const [key, panel] of Object.entries(panels)) {
      const tab = page.locator(`#class-section-${key}`)
      await tab.click()
      await panel().waitFor({ state: 'visible' })
      assert.equal(await tab.getAttribute('aria-current'), 'true', `active tab ${key}`)
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, `${key} at ${width}px`)
      if (key === 'feed' || key === 'assignments' || key === 'gradebook') {
        await page.screenshot({ path: join(output, `teacher-${key}-${width}.png`), animations: 'disabled' })
      }
    }
    console.log(`PASS nine classroom tabs at ${width}px`)
  }
  assert.deepEqual(errors, [], 'browser errors and same-origin HTTP 5xx')
} finally {
  await browser.close()
}
