import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { mkdir } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const origin = new URL(process.env.EC_E2E_ORIGIN ?? 'http://127.0.0.1:18091').origin
assert.match(origin, /^http:\/\/(127\.0\.0\.1|localhost):\d+$/)
const require = createRequire(resolve(process.env.EC_LEGACY_ROOT ?? '../easyconnect', 'package.json'))
const puppeteer = require('puppeteer-core')
const browser = await puppeteer.launch({
  executablePath: process.env.BROWSER_BINARY ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  headless: true
})
const viewports = [[360, 800], [375, 812], [390, 844], [430, 932], [768, 1024], [1366, 768], [1440, 900], [1920, 1080]]
const out = resolve('target/visual-parity/workspace')
const errors = []

async function signIn(context, role) {
  const page = await context.newPage()
  const username = `ui_${role.toLowerCase()}_${randomUUID().slice(0, 8)}`
  page.on('pageerror', error => errors.push(error.message))
  await page.goto(origin + '/login')
  const status = await page.evaluate(async ({ username, role }) => {
    const response = await fetch('/api/v1/auth/register', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: role === 'TEACHER' ? 'Giáo viên QA' : 'Học sinh QA', username, password: crypto.randomUUID(), role })
    })
    return response.status
  }, { username, role })
  assert.equal(status, 200)
  return page
}

try {
  await mkdir(out, { recursive: true })
  const scenarios = [
    ['TEACHER', [['/teacher/dashboard', '#teacher-greeting'], ['/teacher/classes', '#teacher-class-list']]],
    ['STUDENT', [['/student/dashboard', '#student-greeting'], ['/student/assignments', 'h1']]]
  ]
  let captures = 0
  for (const [role, pages] of scenarios) {
    const context = await browser.createBrowserContext()
    const page = await signIn(context, role)
    let detailRoute
    if (role === 'TEACHER') {
      const classroom = await page.evaluate(async () => {
        const session = await fetch('/api/v1/auth/session', { cache: 'no-store' })
        const response = await fetch('/api/v1/classes', {
          method: 'POST', headers: { 'Content-Type': 'application/json', 'x-csrf-token': session.headers.get('x-csrf-token') },
          body: JSON.stringify({ name: 'Lớp kiểm thử giao diện', subject: 'Toán', grade: '12' })
        })
        if (!response.ok) throw new Error(`Create class HTTP ${response.status}`)
        return (await response.json()).data
      })
      assert.match(classroom.public_id, /^[0-9A-HJKMNP-TV-Z]{26}$/)
      detailRoute = `/teacher/classes/${classroom.public_id}`
      pages.splice(1, 0, [detailRoute, 'main .teacher-class-banner h1', 'teacher-class-detail'])
    }
    for (const [width, height] of viewports) {
      await page.setViewport({ width, height })
      for (const [route, heading, filename] of pages) {
        await page.goto(origin + route)
        await page.waitForSelector(heading, { visible: true })
        await page.evaluate(() => document.fonts.ready.then(() => undefined))
        assert.equal(new URL(page.url()).pathname, route)
        assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `${route} ${width}px`)
        await page.screenshot({ path: resolve(out, `${filename ?? route.slice(1).replaceAll('/', '-')}-${width}.png`) })
        captures++
      }
    }
    if (role === 'TEACHER') {
      const sidebarToggle = 'button[aria-controls="workspace-sidebar"]'
      await page.waitForSelector(sidebarToggle, { visible: true })
      assert.equal(await page.$eval(sidebarToggle, button => button.getAttribute('aria-expanded')), 'false')
      await page.keyboard.down('Control')
      await page.keyboard.press('b')
      await page.keyboard.up('Control')
      await page.waitForFunction(selector => document.querySelector(selector)?.getAttribute('aria-expanded') === 'true', {}, sidebarToggle)
      await page.reload()
      await page.waitForFunction(selector => document.querySelector(selector)?.getAttribute('aria-expanded') === 'true', {}, sidebarToggle)
      await page.click('main button[aria-haspopup=dialog]')
      await page.waitForSelector('dialog[open] #teacher-class-name')
      await page.keyboard.press('Escape')
      await page.waitForSelector('dialog[open]', { hidden: true })
      await page.setViewport({ width: 390, height: 844 })
      await page.goto(origin + detailRoute)
      await page.waitForSelector('.teacher-class-banner h1')
      await page.click('button[aria-label="Tất cả chuyên mục"]')
      await page.locator('dialog[open] button ::-p-text(Lộ trình học)').click()
      await page.waitForSelector('#class-section-roadmap[aria-current="true"]')
      await page.locator('.teacher-class-banner button ::-p-text(Chia sẻ lớp học)').click()
      await page.waitForSelector('#class-section-manage[aria-current="true"]')
      await page.locator('.teacher-class-banner button ::-p-text(Cập nhật lớp)').click()
      const updatedName = 'Lớp đã cập nhật từ trình duyệt'
      await page.locator('dialog[open] input[autofocus]').fill(updatedName)
      const saved = page.waitForResponse(response => response.request().method() === 'PATCH' && response.url().endsWith(detailRoute.split('/').at(-1)))
      await page.click('dialog[open] button[type=submit]')
      assert.equal((await saved).status(), 200)
      await page.waitForSelector('dialog[open]', { hidden: true })
      await page.reload()
      await page.waitForFunction(name => document.querySelector('.teacher-class-banner h1')?.textContent.trim() === name, {}, updatedName)
    } else {
      await page.setViewport({ width: 390, height: 844 })
      await page.goto(origin + '/student/dashboard')
      await page.waitForSelector('#student-greeting')
      await page.click('nav[aria-label="Điều hướng nhanh"] a[href="/student/dashboard#classes"]')
      await page.waitForFunction(() => location.hash === '#classes')
      await page.click('header button[aria-controls="workspace-mobile-menu"]')
      await page.waitForSelector('#workspace-mobile-menu a[href="/student/assignments"]', { visible: true })
      await page.click('#workspace-mobile-menu a[href="/student/assignments"]')
      await page.waitForFunction(() => location.pathname === '/student/assignments')
    }
    await context.close()
  }
  assert.deepEqual(errors, [])
  console.log(`PASS ${captures} workspace captures, sidebar persistence, mobile sections and class edits after reload`)
} finally {
  await browser.close()
}
