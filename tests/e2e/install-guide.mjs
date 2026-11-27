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
const errors = []
const url = `${origin}/huong-dan-cai-dat`
const guide = name => `[data-install-guide="${name}"]`

try {
  const desktop = await browser.newPage()
  desktop.on('pageerror', error => errors.push(error.message))
  await desktop.setViewport({ width: 1366, height: 768 })
  await desktop.goto(url)
  await desktop.waitForSelector(guide('desktop'))
  assert.equal(await desktop.$(guide('desktop') + ' img[src$="/guide-qr.png"]'), null)
  assert.ok(await desktop.$eval(guide('desktop'),
    (section, installUrl) => section.textContent.includes(installUrl), url))
  const deviceSelector = 'button[aria-controls="install-device-selector"]'
  await desktop.click(deviceSelector)
  assert.equal(await desktop.$eval(deviceSelector, button => button.getAttribute('aria-expanded')), 'true')
  await desktop.click('[data-guide-choice="ios-safari"]')
  await desktop.waitForSelector(guide('ios-safari'))
  await desktop.click('button[aria-label="Phóng to poster hướng dẫn"]')
  await desktop.waitForSelector('dialog[open]')
  await desktop.keyboard.press('Escape')
  await desktop.waitForSelector('dialog[open]', { hidden: true })
  await desktop.click('.install-question:nth-child(2) summary')
  assert.ok(await desktop.$eval('.install-question:nth-child(2)', details => details.open))

  const mobile = await browser.newPage()
  mobile.on('pageerror', error => errors.push(error.message))
  await mobile.setViewport({ width: 390, height: 844, isMobile: true, hasTouch: true })
  await mobile.setUserAgent({
    userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1'
  })
  await mobile.goto(url)
  await mobile.waitForSelector(guide('ios-safari'))
  assert.ok(await mobile.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await mobile.click(deviceSelector)
  await mobile.click('[data-guide-choice="android-samsung"]')
  await mobile.waitForSelector(guide('android-samsung'))
  assert.deepEqual(errors, [])
  console.log('PASS desktop and iPhone guide selection, environment-specific install link, poster dialog and FAQ')
} finally {
  await browser.close()
}
