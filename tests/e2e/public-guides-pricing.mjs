import assert from 'node:assert/strict'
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

try {
  const page = await browser.newPage()
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.setViewport({ width: 390, height: 844 })
  await page.goto(`${origin}/huong-dan/student`, { waitUntil: 'domcontentloaded' })
  await page.waitForSelector('#guide-search')
  assert.equal(await page.$$eval('main a[href^="/huong-dan/hoc-sinh/"]', links => links.length), 6)
  await page.type('#guide-search', 'khong-co-ket-qua')
  await page.waitForFunction(() => document.body.textContent.includes('Không tìm thấy bài hướng dẫn phù hợp'))
  await page.locator('#guide-search').fill('làm bài')
  assert.ok(await page.$('a[href="/huong-dan/hoc-sinh/lam-bai-kiem-tra"]'))
  await page.click('a[href="/huong-dan/hoc-sinh/lam-bai-kiem-tra"]')
  await page.waitForSelector('#buoc-1')
  await page.click('button[aria-label="Phóng to ảnh bước 1"]')
  await page.waitForSelector('dialog[open] img')
  await page.keyboard.press('Escape')
  await page.waitForSelector('dialog[open]', { hidden: true })
  assert.ok(await page.$('nav[aria-label="Bài hướng dẫn liền kề"] a'))

  const packagesResponse = page.waitForResponse(response => response.url() === `${origin}/api/v1/packages`)
  await page.goto(`${origin}/pricing`, { waitUntil: 'domcontentloaded' })
  const packages = await packagesResponse
  assert.equal(packages.status(), 200)
  const { data } = await packages.json()
  await page.waitForSelector('main article h2')
  const names = await page.$$eval('main article h2', cards => cards.map(card => card.textContent))
  assert.deepEqual(names, data.map(pkg => pkg.name))
  assert.deepEqual(errors, [])
  console.log('PASS guide aliases, search, article navigation, screenshots and live pricing cards')
} finally {
  await browser.close()
}
