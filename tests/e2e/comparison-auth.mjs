import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { mkdir } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const origin = 'https://connectrust.easycheck.io.vn'
const require = createRequire(resolve(process.env.EC_LEGACY_ROOT ?? '../easyconnect', 'package.json'))
const puppeteer = require('puppeteer-core')
const browser = await puppeteer.launch({
  executablePath: process.env.BROWSER_BINARY ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  headless: true
})
const out = resolve('target/migration-qa/comparison-auth')
const username = `parity_${randomUUID().replaceAll('-', '').slice(0, 14)}`
const password = randomUUID()
const errors = []
const accountResponses = []
const page = await browser.newPage()
page.setDefaultTimeout(12000)
page.on('pageerror', error => errors.push(error.name))
page.on('response', response => {
  const url = new URL(response.url())
  if (url.origin === origin && response.status() >= 500) {
    errors.push(`${response.status()} ${url.pathname}`)
  }
  if (url.origin === origin && ['/api/v1/auth/session', '/api/v1/workspaces', '/api/v1/notifications/unread-count'].includes(url.pathname)) {
    accountResponses.push(`${response.status()} ${url.pathname}`)
  }
})

try {
  await mkdir(out, { recursive: true })
  await page.setViewport({ width: 390, height: 844 })
  const ready = await page.goto(origin + '/health/ready', { waitUntil: 'domcontentloaded' })
  assert.equal(ready?.status(), 200)
  assert.equal((await ready.json()).status, 'ready')
  console.log('PASS comparison readiness over HTTPS')
  await page.goto(origin + '/register', { waitUntil: 'domcontentloaded' })
  await page.waitForSelector('input[name=role][value=TEACHER]:checked')
  await page.type('#name', 'Giáo viên kiểm thử HTTPS')
  await page.type('#username', username)
  await page.type('#password', password)
  await page.type('#password_confirmation', password)
  const pendingRegistration = page.waitForResponse(response =>
    response.url() === origin + '/api/v1/auth/register' && response.request().method() === 'POST')
  await page.click('button[type=submit]')
  const registration = await pendingRegistration
  assert.equal(registration.status(), 200, 'comparison registration')
  console.log('PASS registration endpoint created the synthetic teacher')
  const sessionCookie = registration.headers()['set-cookie'] ?? ''
  assert.ok(/;\s*Secure\b/i.test(sessionCookie), 'secure cookie')
  assert.ok(/;\s*HttpOnly\b/i.test(sessionCookie), 'HTTP-only cookie')
  assert.ok(!/;\s*Domain=/i.test(sessionCookie), 'host-only cookie')
  const registered = (await registration.json()).data
  assert.ok(typeof registered?.recovery_code === 'string' && registered.recovery_code.length > 0,
    'registration response includes recovery code')
  await page.waitForFunction(() => [...document.querySelectorAll('button')]
    .some(button => button.textContent.includes('Tôi đã lưu mã')), { timeout: 10000 }).catch(() => {
    throw new Error(`Recovery confirmation not visible. Account requests: ${accountResponses.join(', ') || 'none'}; server errors: ${errors.join(', ') || 'none'}`)
  })
  await page.locator('button').filter(button => button.textContent.includes('Tôi đã lưu mã')).click()
  await page.waitForFunction(() => location.pathname === '/teacher/dashboard')
  await page.reload({ waitUntil: 'domcontentloaded' })
  await page.waitForSelector('#teacher-greeting', { visible: true })
  await page.screenshot({ path: resolve(out, 'teacher-dashboard-390x844.png') })
  const toggle = 'button[aria-controls="home-account-panel"]'
  await page.goto(origin, { waitUntil: 'domcontentloaded' })
  for (const [width, height] of [[390, 844], [1440, 900]]) {
    await page.setViewport({ width, height })
    await page.waitForSelector(toggle, { visible: true, timeout: 5000 })
    await page.click(toggle)
    await page.waitForSelector('#home-account-panel a[href="/teacher/settings"]', { visible: true })
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    await page.screenshot({ path: resolve(out, `teacher-home-${width}x${height}.png`) })
    await page.keyboard.press('Escape')
    await page.waitForSelector('#home-account-panel', { hidden: true })
  }
  await page.click(toggle)
  await page.click('#home-account-panel button')
  await page.waitForFunction(() => location.pathname === '/login')
  await page.goto(origin + '/app', { waitUntil: 'domcontentloaded' })
  await page.waitForFunction(() => location.pathname === '/login')
  await page.type('#identifier', username)
  await page.type('#password', password)
  await page.click('button[type=submit]')
  await page.waitForFunction(() => location.pathname === '/teacher/dashboard')
  assert.deepEqual(errors, [])
  console.log('PASS HTTPS teacher registration, session, responsive home account menu, logout and sign-in')
} finally {
  await browser.close()
}
