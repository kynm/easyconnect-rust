import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { mkdir } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const origin = new URL(process.env.EC_E2E_ORIGIN ?? 'http://127.0.0.1:18091').origin
assert.match(origin, /^http:\/\/(127\.0\.0\.1|localhost):\d+$/)
const require = createRequire(resolve(process.env.EC_LEGACY_ROOT ?? '../easyconnect', 'package.json'))
const puppeteer = require('puppeteer-core')

const outDir = resolve('docs/evidence/migration-parity')
const viewports = [
  [360, 800],
  [375, 812],
  [390, 844],
  [768, 1024],
  [1024, 768],
  [1366, 900],
  [1440, 900],
]

async function api(page, path, method = 'GET', body) {
  return page.evaluate(
    async ({ path, method, body }) => {
      const headers = { Accept: 'application/json' }
      if (method !== 'GET') {
        const session = await fetch('/api/v1/auth/session', { cache: 'no-store' })
        const csrf = session.headers.get('x-csrf-token')
        if (csrf) headers['x-csrf-token'] = csrf
        headers['Content-Type'] = 'application/json'
      }
      const res = await fetch(path, {
        method,
        headers,
        body: body !== undefined ? JSON.stringify(body) : undefined,
        cache: 'no-store',
      })
      const json = await res.json().catch(() => null)
      return { status: res.status, json, cacheControl: res.headers.get('cache-control') }
    },
    { path, method, body },
  )
}

async function registerUser(context, role, name) {
  const page = await context.newPage()
  const username = `dash_${role.toLowerCase()}_${randomUUID().slice(0, 8)}`
  await page.goto(origin + '/login')
  const res = await page.evaluate(
    async ({ username, role, name }) => {
      const r = await fetch('/api/v1/auth/register', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name, username, password: crypto.randomUUID(), role }),
      })
      return { status: r.status, json: await r.json() }
    },
    { username, role, name },
  )
  assert.equal(res.status, 200, `Register ${role} failed: ${JSON.stringify(res)}`)
  return { page, user: res.json.data.user, username }
}

const browser = await puppeteer.launch({
  executablePath: process.env.BROWSER_BINARY ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  headless: true,
})

const pageErrors = []

try {
  await mkdir(outDir, { recursive: true })

  // 1. Empty teacher (0 classes, 0 schedules)
  const emptyCtx = await browser.createBrowserContext()
  const emptyTeacher = await registerUser(emptyCtx, 'TEACHER', 'Cô Minh An')
  emptyTeacher.page.on('pageerror', (e) => pageErrors.push(e.message))
  await emptyTeacher.page.setViewport({ width: 1366, height: 900 })
  await emptyTeacher.page.goto(origin + '/teacher/dashboard')
  await emptyTeacher.page.waitForSelector('#teacher-greeting', { visible: true })
  await emptyTeacher.page.waitForFunction(() => document.body.innerText.includes('Chưa có lớp học nào đang hoạt động'))
  const emptyText = await emptyTeacher.page.evaluate(() => document.body.innerText)
  assert.ok(emptyText.includes('Chưa có lịch dạy trong 7 ngày tới'), 'Empty schedule state missing')
  assert.ok(emptyText.includes('Lớp đang dạy'), 'Missing active classes card')
  assert.ok(emptyText.includes('Tổng học sinh'), 'Missing total students card')
  assert.ok(emptyText.includes('Bài cần chấm'), 'Missing pending submissions card')
  assert.ok(emptyText.includes('Lời mời chờ duyệt'), 'Missing pending join requests card')
  assert.ok(emptyText.includes('Đề kiểm tra'), 'Missing quizzes card')
  assert.ok(emptyText.includes('Bài tập'), 'Missing assignments card')
  await emptyCtx.close()

  // 2. Owner teacher with 2 classes (one with schedule, one without), students, pending join request, pending submission
  const ownerCtx = await browser.createBrowserContext()
  const owner = await registerUser(ownerCtx, 'TEACHER', 'Thầy Nguyễn Hoàng Nam')
  owner.page.on('pageerror', (e) => pageErrors.push(e.message))

  const c1Res = await api(owner.page, '/api/v1/classes', 'POST', {
    name: 'Toán 12A1 - Ôn thi THPT',
    subject: 'Toán học',
    grade: 'Khối 12',
    join_policy: 'OPEN',
  })
  assert.equal(c1Res.status, 200)
  const c1 = c1Res.json.data

  const c2Res = await api(owner.page, '/api/v1/classes', 'POST', {
    name: 'Toán 11B2 - Chuyên đề Hình học',
    subject: 'Toán học',
    grade: 'Khối 11',
    join_policy: 'REQUIRE_APPROVAL',
  })
  assert.equal(c2Res.status, 200)
  const c2 = c2Res.json.data

  // Add weekly schedules to c1 (all days 2..8 so at least 2 upcoming lessons always exist within 7 days)
  const schedRes = await api(owner.page, `/api/v1/classes/${c1.public_id}/schedules`, 'PATCH', {
    schedules: [
      { day_of_week: 2, start_time: '18:00', end_time: '19:30', room: 'Phòng A201' },
      { day_of_week: 4, start_time: '18:00', end_time: '19:30', room: 'Phòng A201' },
      { day_of_week: 6, start_time: '19:30', end_time: '21:00', room: 'Online Zoom' },
    ],
  })
  assert.equal(schedRes.status, 200)

  // Create homework and publish to c1
  const asgRes = await api(owner.page, '/api/v1/assignments', 'POST', {
    title: 'Bài tập Chương 1: Khảo sát hàm số',
    description: 'Làm đầy đủ 5 câu tự luận.',
    max_score: '10.00',
    submission_type: 'BOTH',
  })
  assert.equal(asgRes.status, 200)
  const pubRes = await api(owner.page, `/api/v1/assignments/${asgRes.json.data.public_id}/publications`, 'POST', {
    class_public_id: c1.public_id,
    allow_late: true,
    allow_resubmit: true,
  })
  assert.equal(pubRes.status, 200)
  const pubId = pubRes.json.data.public_id

  // Student 1 joins c1 (OPEN -> ACTIVE) and c2 (REQUIRE_APPROVAL -> PENDING) and submits homework
  const stu1Ctx = await browser.createBrowserContext()
  const stu1 = await registerUser(stu1Ctx, 'STUDENT', 'Trần Bảo Ngọc')
  assert.equal((await api(stu1.page, '/api/v1/classes/join', 'POST', { class_code: c1.class_code })).status, 200)
  assert.equal((await api(stu1.page, '/api/v1/classes/join', 'POST', { class_code: c2.class_code })).status, 200)
  const subRes = await api(stu1.page, `/api/v1/submissions/${pubId}`, 'POST', {
    content: 'Em đã hoàn thành bài tập chương 1.',
  })
  assert.equal(subRes.status, 200)
  const submissionId = subRes.json.data.public_id
  await stu1Ctx.close()

  // Student 2 joins c1 (OPEN -> ACTIVE)
  const stu2Ctx = await browser.createBrowserContext()
  const stu2 = await registerUser(stu2Ctx, 'STUDENT', 'Lê Minh Khôi')
  assert.equal((await api(stu2.page, '/api/v1/classes/join', 'POST', { class_code: c1.class_code })).status, 200)
  await stu2Ctx.close()

  // Verify owner /api/v1/dashboard payload & Cache-Control
  const dashApi = await api(owner.page, '/api/v1/dashboard')
  assert.equal(dashApi.status, 200)
  assert.match(dashApi.cacheControl ?? '', /no-store/i)
  const d = dashApi.json.data
  assert.equal(d.stats.active_classes, 2)
  assert.equal(d.stats.owned_active_classes, 2)
  assert.equal(d.stats.total_students, 2)
  assert.equal(d.stats.unique_students, 2)
  assert.equal(d.stats.pending_submissions, 1)
  assert.equal(d.stats.pending_join_requests, 1)
  assert.equal(d.stats.total_assignments, 1)
  assert.ok(d.upcoming_lessons.length >= 2, 'Expected upcoming lessons in next 7 days')

  // Verify responsive UI across all required viewports + no raw enums + screenshots
  for (const [width, height] of viewports) {
    await owner.page.setViewport({ width, height })
    await owner.page.goto(origin + '/teacher/dashboard')
    await owner.page.waitForSelector('#teacher-greeting', { visible: true })
    await owner.page.waitForFunction(() => document.body.innerText.includes('Toán 12A1 - Ôn thi THPT'))
    await owner.page.evaluate(() => document.fonts.ready)
    const overflow = await owner.page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth)
    assert.equal(overflow, false, `Horizontal overflow at ${width}x${height}`)

    if (width === 1366) {
      const text = await owner.page.evaluate(() => document.body.innerText)
      assert.ok(text.includes('Chủ nhiệm'), 'Missing Vietnamese role badge Chủ nhiệm')
      assert.ok(text.includes('Chủ sở hữu: Bạn'), 'Missing owner label')
      assert.ok(text.includes('Chưa có lịch học'), 'Missing empty schedule label on c2')
      assert.ok(text.includes('Vào lớp'), 'Missing Vào lớp button')
      assert.ok(!text.includes('ACTIVE · OWNER'), 'Raw technical enums leaked to UI')
      await owner.page.screenshot({ path: resolve(outDir, 'teacher-dashboard-restored-1366.png'), fullPage: true })
    }
    if (width === 390) {
      await owner.page.screenshot({ path: resolve(outDir, 'teacher-dashboard-restored-390.png'), fullPage: true })
    }
  }

  // Grade the pending submission and verify pending_submissions drops from 1 to 0
  const gradeRes = await api(owner.page, `/api/v1/submissions/${submissionId}/grade`, 'POST', {
    score: '9.50',
    feedback: 'Làm bài tốt!',
  })
  assert.equal(gradeRes.status, 200)
  const afterGrade = await api(owner.page, '/api/v1/dashboard')
  assert.equal(afterGrade.json.data.stats.pending_submissions, 0, 'Pending submissions did not update after grading')

  await ownerCtx.close()

  assert.deepEqual(pageErrors, [], `Unexpected page errors: ${pageErrors.join('; ')}`)
  console.log('PASS teacher-dashboard-parity: empty, multi-class, schedules, join requests, grading update, and 7 viewports verified')
} finally {
  await browser.close()
}
