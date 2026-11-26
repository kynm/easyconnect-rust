import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { createRequire } from 'node:module'

const require = createRequire(process.env.EASYCONNECT_BROWSER_PACKAGE ??
  'D:/laragon/www/easyconnect/package.json')
const puppeteer = require('puppeteer-core')
const origin = new URL(process.env.EC_E2E_ORIGIN ?? 'http://127.0.0.1:18091').origin
assert.match(origin, /^http:\/\/(127\.0\.0\.1|localhost):\d+$/)
const executablePath = process.env.EASYCONNECT_BROWSER_EXE ??
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe'

assert.equal((await fetch(`${origin}/health/ready`)).status, 200)
const browser = await puppeteer.launch({ executablePath, headless: true })
const failures = []

function monitor(page) {
  page.on('pageerror', (error) => failures.push(error.message))
  page.on('response', (response) => {
    if (response.status() >= 500 && new URL(response.url()).origin === origin) {
      failures.push(`HTTP ${response.status()} ${new URL(response.url()).pathname}`)
    }
  })
}

async function submitForm(page, endpoint, selector) {
  const pending = page.waitForResponse((response) =>
    response.url() === `${origin}${endpoint}` && response.request().method() === 'POST')
  await page.locator(selector).click()
  const response = await pending
  assert.equal(response.status(), 200, endpoint)
  return (await response.json()).data
}

async function verifyVisibleHeading(page, path, title) {
  await page.waitForFunction((expectedPath, expectedTitle) =>
    location.pathname === expectedPath &&
    Array.from(document.querySelectorAll('h1')).some((h) => h.textContent.includes(expectedTitle)),
  {}, path, title)
}

async function login(page, role) {
  const username = `parity_${randomUUID().replaceAll('-', '').slice(0, 14)}`
  const password = `Parity!${randomUUID()}`
  const fixture = await fetch(`${origin}/api/v1/auth/register`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name: `QA ${role}`, username, password, role })
  })
  assert.equal(fixture.status, 200, `create ${role} fixture`)
  await fixture.body?.cancel()
  await page.goto(`${origin}/login`)
  await page.type('#identifier', username)
  await page.type('#password', password)
  await page.click('button[type=submit]')
  const dashboard = `/${role.toLowerCase()}/dashboard`
  await page.waitForFunction((path) => location.pathname === path, {}, dashboard)
  await page.goto(`${origin}/app`)
  await page.waitForFunction((path) => location.pathname === path, {}, dashboard)
}

try {
  const teacher = await browser.newPage()
  monitor(teacher)
  await teacher.setViewport({ width: 360, height: 800 })
  await teacher.goto(origin)
  await teacher.click('button[aria-controls=public-mobile-navigation]')
  assert.equal(await teacher.$eval('button[aria-controls=public-mobile-navigation]',
    (menu) => menu.getAttribute('aria-expanded')), 'true')
  await teacher.click('#public-mobile-navigation a[href="/hoc-sinh"]')
  await teacher.waitForFunction(() => location.pathname === '/hoc-sinh')

  await teacher.evaluate(() => navigator.serviceWorker.ready.then(() => undefined))
  await teacher.reload()
  await teacher.waitForFunction(() => Boolean(navigator.serviceWorker.controller))
  await teacher.goto(`${origin}/app?source=pwa`)
  await teacher.waitForFunction(() => location.pathname === '/login' &&
    Boolean(document.querySelector('form input[autocomplete="current-password"]')))
  console.log('PASS mobile student navigation and warm Service Worker /app redirect')

  await login(teacher, 'TEACHER')
  await teacher.goto(`${origin}/teacher/classes`)
  await verifyVisibleHeading(teacher, '/teacher/classes', 'Lớp học của tôi')
  await teacher.locator('button ::-p-text(Tạo lớp học mới)').click()
  const className = 'Lớp kiểm thử đối chiếu'
  await teacher.type('form input[required]', className)
  const creating = teacher.waitForResponse((response) =>
    response.url() === `${origin}/api/v1/classes` && response.request().method() === 'POST')
  await teacher.click('form button[type=submit]')
  const created = await creating
  assert.equal(created.status(), 200)
  const { data: classroom } = await created.json()
  assert.equal(classroom.join_policy, 'REQUIRE_APPROVAL')
  await teacher.reload()
  await teacher.waitForSelector(`a[href="/teacher/classes/${classroom.public_id}"]`)
  console.log('PASS teacher login, /app, classroom creation and reload')

  const studentContext = await browser.createBrowserContext()
  const student = await studentContext.newPage()
  monitor(student)
  await student.setViewport({ width: 390, height: 844 })
  await login(student, 'STUDENT')
  await student.goto(`${origin}/student/join-class`)
  await verifyVisibleHeading(student, '/student/join-class', 'Tham gia lớp học')
  await student.type('form input', classroom.class_code.toLowerCase())
  await student.click('form button[type=submit]')
  await student.waitForFunction(() => document.body.innerText.includes('Vui lòng chờ giáo viên duyệt'))
  await teacher.goto(`${origin}/teacher/classes/${classroom.public_id}`)
  await teacher.locator('button ::-p-text(Thành viên & Mời lớp)').click()
  const approving = teacher.waitForResponse((response) =>
    new URL(response.url()).pathname.endsWith('/approve') && response.request().method() === 'POST')
  await teacher.locator('button ::-p-text(Duyệt)').click()
  assert.equal((await approving).status(), 200, 'approve pending student')
  const studentClass = `/student/classes/${classroom.public_id}`
  await student.goto(`${origin}${studentClass}`)
  await verifyVisibleHeading(student, studentClass, className)
  await student.reload()
  await verifyVisibleHeading(student, studentClass, className)
  console.log('PASS student login, /app, join by code, teacher approval and reload')

  await teacher.click('button[aria-controls=workspace-mobile-menu]')
  assert.equal(await teacher.$eval('button[aria-controls=workspace-mobile-menu]',
    (menu) => menu.getAttribute('aria-expanded')), 'true')
  for (const route of ['exam-import', 'quizzes', 'subscription', 'settings']) {
    assert.ok(await teacher.$(`#workspace-mobile-menu a[href="/teacher/${route}"]`))
  }
  await teacher.click('#workspace-mobile-menu a[href="/teacher/assignments"]')
  await verifyVisibleHeading(teacher, '/teacher/assignments', 'Danh mục Bài tập')
  await teacher.locator('button ::-p-text(Tạo bài tập mới)').click()
  const assignmentTitle = 'Bài tập kiểm thử đối chiếu'
  await teacher.type('[aria-label="Tiêu đề bài tập"]', assignmentTitle)
  await teacher.select('[aria-label="Hình thức nộp"]', 'TEXT')
  await teacher.locator('form button[type=submit] ::-p-text(Tạo bài tập)').click()
  await teacher.locator('article button ::-p-text(Giao cho Lớp)').click()
  await teacher.select('dialog select', classroom.public_id)
  await teacher.locator('dialog button ::-p-text(Xác nhận giao bài)').click()
  await teacher.waitForFunction(() => document.body.innerText.includes('Giao bài tập cho lớp thành công.'))

  const loadingAssignments = student.waitForResponse((response) =>
    response.url() === `${origin}/api/v1/learning/assignments`)
  await student.goto(`${origin}/student/assignments`)
  assert.equal((await loadingAssignments).status(), 200, 'student assignment list')
  await verifyVisibleHeading(student, '/student/assignments', 'Bài tập & Đánh giá')
  await student.waitForFunction((title) => document.body.innerText.includes(title), {}, assignmentTitle)
  await student.locator('article button ::-p-text(Làm bài)').click()
  await student.type('article form textarea', 'Bài làm văn bản trên Edge.')
  await student.click('article form button[type=submit]')
  await student.waitForFunction(() => document.body.innerText.includes('Đã nộp bài thành công.'))
  await teacher.locator('article button ::-p-text(Xem bài nộp)').click()
  await teacher.waitForFunction(() => document.body.innerText.includes('Bài làm văn bản trên Edge.'))
  await teacher.locator('article button ::-p-text(Chấm bài)').click()
  await teacher.locator('article form input[type=number]').fill('8.5')
  await teacher.type('article form textarea', 'Đã xác minh trên Edge.')
  await teacher.click('article form button[type=submit]')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã lưu điểm bài nộp.'))
  await student.reload()
  await student.waitForFunction(() => document.body.innerText.includes('8.50') &&
    document.body.innerText.includes('Đã xác minh trên Edge.'))
  for (const page of [teacher, student]) {
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false)
  }
  await teacher.goto(`${origin}/teacher/classes/${classroom.public_id}`)
  await teacher.locator('button ::-p-text(Bảng điểm)').click()
  await teacher.waitForFunction(() => document.querySelector('table')?.innerText.includes('8.50'))
  assert.equal(await teacher.evaluate(() => document.documentElement.scrollWidth > innerWidth), false)
  assert.deepEqual(failures, [])
  console.log('PASS mobile workspace navigation, publish homework, submit text, grade, reopen results and class gradebook')

  await teacher.setViewport({ width: 1366, height: 768 })
  await teacher.goto(`${origin}/teacher/questions`)
  await teacher.type('textarea[placeholder="Nội dung câu hỏi..."]', 'Một cộng một bằng mấy?')
  await teacher.type('[placeholder="Đáp án A"]', 'Hai')
  await teacher.type('[placeholder="Đáp án B"]', 'Ba')
  const question = await submitForm(teacher, '/api/v1/questions', 'button ::-p-text(Lưu câu hỏi)')
  await teacher.goto(`${origin}/teacher/quizzes`)
  const quizTitle = 'Đề kiểm thử xem lại bài làm'
  await teacher.type('[placeholder="Tên đề kiểm tra..."]', quizTitle)
  await teacher.locator(`input[type=checkbox][value="${question.public_id}"]`).click()
  const quiz = await submitForm(teacher, '/api/v1/quizzes', 'button ::-p-text(Tạo đề thi)')
  await teacher.waitForSelector(`form select option[value="${quiz.public_id}"]`)
  await teacher.select('form select:first-of-type', quiz.public_id)
  await teacher.select('form select:nth-of-type(2)', classroom.public_id)
  const test = await submitForm(teacher, '/api/v1/quiz-assignments', 'button ::-p-text(Giao đề ngay)')

  await student.goto(`${origin}/student/quiz/${test.assignment_public_id}`)
  await student.locator('section button ::-p-text(Hai)').click()
  await student.waitForFunction(() => document.body.innerText.includes('Đã lưu lên máy chủ'))
  await student.reload()
  await student.waitForFunction(() => Array.from(document.querySelectorAll('section button')).some((button) =>
    button.innerText.trim() === 'Hai' && button.classList.contains('bg-blue-50')))
  await student.locator('button ::-p-text(Nộp bài)').click()
  await student.locator('a ::-p-text(Xem lại bài làm)').click()
  await student.waitForFunction(() => document.body.innerText.includes('Điểm số: 1.00') &&
    document.body.innerText.includes('Đáp án đúng'))
  assert.equal(await student.evaluate(() => document.documentElement.scrollWidth > innerWidth), false)
  assert.deepEqual(failures, [])
  console.log('PASS teacher creates and assigns quiz; student autosaves, reloads, submits and reviews')
} finally {
  await browser.close()
}
