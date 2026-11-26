import assert from 'node:assert/strict'
import { mkdir } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const origin = new URL(process.env.EC_VISUAL_LEGACY).origin
assert.match(origin, /^http:\/\/127\.0\.0\.1:\d+$/)
const require = createRequire(resolve(process.env.EC_LEGACY_ROOT, 'package.json'))
const puppeteer = require('puppeteer-core')
const browser = await puppeteer.launch({
  executablePath: process.env.BROWSER_BINARY ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  headless: true
})
const sizes = [[360, 800], [390, 844], [430, 932], [768, 1024], [1366, 768], [1920, 1080]]
const output = resolve('target/visual-parity/workspace')
assert.match(process.env.EC_LEGACY_CLASS ?? '', /^[0-9A-HJKMNP-TV-Z]{26}$/i)
const classDetail = `/teacher/classes/${process.env.EC_LEGACY_CLASS}`
const routes = [
  ['teacher', process.env.EC_LEGACY_TEACHER, ['/teacher/dashboard', '/teacher/classes', classDetail]],
  ['student', process.env.EC_LEGACY_STUDENT, ['/student/dashboard', '/student/assignments']]
]
let captures = 0

try {
  assert.ok(process.env.EC_LEGACY_FIXTURE_PASSWORD)
  await mkdir(output, { recursive: true })
  for (const [role, email, pages] of routes) {
    const context = await browser.createBrowserContext()
    const page = await context.newPage()
    await page.setBypassServiceWorker(true)
    await page.setRequestInterception(true)
    page.on('request', request => {
      const url = new URL(request.url())
      return url.origin === origin || ['fonts.googleapis.com', 'fonts.gstatic.com'].includes(url.hostname)
        ? request.continue()
        : request.abort()
    })
    await page.goto(origin + '/login', { waitUntil: 'networkidle0' })
    await page.type('#email', email)
    await page.type('#password', process.env.EC_LEGACY_FIXTURE_PASSWORD)
    const [loginResponse] = await Promise.all([
      page.waitForNavigation({ waitUntil: 'networkidle0' }),
      page.click('button[type=submit]')
    ])
    const signedInPath = new URL(page.url()).pathname
    assert.equal(loginResponse?.status(), 200, 'Laravel login must complete on loopback')
    assert.ok(signedInPath.startsWith(`/${role}/`), 'Laravel fixture did not reach the expected workspace')
    for (const [width, height] of sizes) {
      await page.setViewport({ width, height })
      for (const path of pages) {
        const response = await page.goto(origin + path, { waitUntil: 'load' })
        assert.equal(response?.status(), 200)
        await page.waitForSelector(path === classDetail ? 'main .class-banner h1' : 'main')
        await page.evaluate(() => document.fonts.ready.then(() => undefined))
        const name = path === classDetail ? 'teacher-class-detail' : path.slice(1).replaceAll('/', '-')
        await page.screenshot({ path: resolve(output, `laravel-${name}-${width}.png`) })
        captures++
      }
    }
    await context.close()
  }
  console.log(`PASS ${captures} Laravel workspace captures with synthetic users`)
} finally {
  await browser.close()
}
