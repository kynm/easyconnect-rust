import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const origin = new URL(process.env.EC_E2E_ORIGIN ?? 'http://127.0.0.1:5173').origin
assert.match(origin, /^http:\/\/(127\.0\.0\.1|localhost):\d+$/)
const require = createRequire(resolve(process.env.EC_LEGACY_ROOT ?? '../easyconnect', 'package.json'))
const puppeteer = require('puppeteer-core')
const browser = await puppeteer.launch({
  executablePath: process.env.BROWSER_BINARY ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  headless: true
})
const className = 'Lớp QA lời mời'
const errors = []
const accounts = ['TEACHER', 'STUDENT'].map(role => ({
  role, name: `QA ${role}`, username: `inv_${randomUUID().replaceAll('-', '').slice(0, 10)}`, password: randomUUID()
}))

async function post(page, endpoint, request) {
  const response = await page.evaluate(async ({ endpoint, request }) => {
    const headers = { 'Content-Type': 'application/json' }
    if (endpoint !== '/api/v1/auth/register') {
      const session = await fetch('/api/v1/auth/session', { cache: 'no-store' })
      headers['x-csrf-token'] = session.headers.get('x-csrf-token')
    }
    const result = await fetch(endpoint, {
      method: 'POST',
      headers,
      body: JSON.stringify(request)
    })
    const json = await result.json()
    return { status: result.status, data: json.data }
  }, { endpoint, request })
  assert.equal(response.status, 200, 'Local fixture request failed')
  return response.data
}

try {
  const teacher = await (await browser.createBrowserContext()).newPage()
  teacher.on('pageerror', error => errors.push(error.message))
  await teacher.goto(origin + '/login')
  await post(teacher, '/api/v1/auth/register', accounts[0])
  const { public_id: classId } = await post(teacher, '/api/v1/classes', { name: className, subject: 'Toán', grade: '10' })
  const invitation = await post(teacher, `/api/v1/classes/${classId}/invite/regenerate`, { approval_mode: 'REQUIRE_APPROVAL' })
  assert.ok(invitation.token)

  const guest = await (await browser.createBrowserContext()).newPage()
  guest.on('pageerror', error => errors.push(error.message))
  const student = accounts[1]
  await guest.goto(origin + '/register')
  await post(guest, '/api/v1/auth/register', student)
  await post(guest, '/api/v1/auth/logout', {})
  await guest.setViewport({ width: 390, height: 844 })
  await guest.goto(origin + '/j/' + invitation.token)
  await guest.waitForSelector('.invitation-intro h1')
  assert.equal(await guest.$eval('.invitation-intro h1', h1 => h1.textContent), className)
  assert.ok(await guest.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await guest.click('.invitation-actions button')
  await guest.waitForSelector('#identifier')
  await guest.type('#identifier', student.username)
  await guest.type('#password', student.password)
  await guest.click('button[type=submit]')
  await guest.waitForSelector('.invitation-intro h1')
  assert.equal(new URL(guest.url()).pathname, '/j/' + invitation.token)
  const submitted = guest.waitForResponse(response => response.request().method() === 'POST' &&
    new URL(response.url()).pathname === '/api/classes/' + invitation.token + '/join')
  await guest.click('.invitation-actions button')
  assert.equal((await submitted).status(), 200)
  await guest.waitForSelector('.invitation-alert-success')
  assert.deepEqual(errors, [])
  console.log('PASS guest invitation return after student sign-in and confirmed pending request')
} finally {
  await browser.close()
}
