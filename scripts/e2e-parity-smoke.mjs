import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { createRequire } from 'node:module'

const require = createRequire(process.env.EASYCONNECT_BROWSER_PACKAGE ??
  'D:/laragon/www/easyconnect/package.json')
const puppeteer = require('puppeteer-core')
const origin = 'http://127.0.0.1:18091'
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
  await verifyVisibleHeading(teacher, '/login', 'Đăng nhập EasyConnect')
  console.log('PASS mobile student navigation and warm Service Worker /app redirect')

  await login(teacher, 'TEACHER')
  await teacher.goto(`${origin}/teacher/classes`)
  await verifyVisibleHeading(teacher, '/teacher/classes', 'Quản lý lớp học')
  await teacher.locator('button ::-p-text(Tạo lớp học mới)').click()
  const className = 'Lớp kiểm thử đối chiếu'
  await teacher.type('form input[required]', className)
  const creating = teacher.waitForResponse((response) =>
    response.url() === `${origin}/api/v1/classes` && response.request().method() === 'POST')
  await teacher.click('form button[type=submit]')
  const created = await creating
  assert.equal(created.status(), 200)
  const { data: classroom } = await created.json()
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
  const studentClass = `/student/classes/${classroom.public_id}`
  await verifyVisibleHeading(student, studentClass, className)
  await student.reload()
  await verifyVisibleHeading(student, studentClass, className)
  console.log('PASS student login, /app, join by code and reload')

  const loadingAssignments = student.waitForResponse((response) =>
    response.url() === `${origin}/api/v1/assignments`)
  await student.goto(`${origin}/student/assignments`)
  assert.equal((await loadingAssignments).status(), 200, 'student assignment list')
  await verifyVisibleHeading(student, '/student/assignments', 'Bài tập & Đánh giá')
  assert.deepEqual(failures, [])
  console.log('PASS student assignments load without an API error')
} finally {
  await browser.close()
}
