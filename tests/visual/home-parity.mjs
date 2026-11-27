import assert from 'node:assert/strict'
import { mkdir } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'

const legacyRoot = resolve(process.env.EC_LEGACY_ROOT ?? '../easyconnect')
const require = createRequire(resolve(legacyRoot, 'package.json'))
const puppeteer = require('puppeteer-core')
const browserPath = process.env.BROWSER_BINARY ??
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe'
const publicDomains = process.argv.includes('--public-domains')
const output = resolve(process.env.EC_VISUAL_OUTPUT ??
  (publicDomains ? 'target/migration-qa/public-domains' : 'target/visual-parity'))
const targets = publicDomains ? [
  ['laravel', 'https://connect.easycheck.io.vn'],
  ['rust', 'https://connectrust.easycheck.io.vn']
] : [
  ['laravel', process.env.EC_VISUAL_LEGACY ?? 'http://127.0.0.1:18765'],
  ['rust', process.env.EC_VISUAL_RUST ?? 'http://127.0.0.1:5173']
]
const viewportSizes = [[360, 800], [375, 812], [390, 844], [430, 932], [768, 1024], [1366, 768], [1440, 900], [1920, 1080]]
const publicPages = [
  ['/login', 'input[autocomplete="current-password"]'],
  ['/register', 'input[name="password_confirmation"]'],
  ['/recover-account', 'form input[type="email"]'],
  ['/faq', 'main details[open] > summary'],
  ['/tinh-nang', 'h1'],
  ['/gioi-thieu', 'h1'],
  ['/hoc-sinh', 'h1'],
  ['/trung-tam-giao-duc', 'h1'],
  ['/ket-qua-hoc-tap', 'h1'],
  ['/support', 'h1'],
  ['/bao-mat', 'h1'],
  ['/privacy-policy', 'h1'],
  ['/terms-of-service', 'h1'],
  ['/data-deletion', 'h1'],
  ['/huong-dan-cai-dat', 'h1'],
  ['/pricing', 'h1'],
  ['/huong-dan', 'h1'],
  ['/huong-dan/giao-vien', 'h1'],
  ['/huong-dan/hoc-sinh', 'h1'],
  ...[
    'bat-dau', 'quan-ly-lop-hoc', 'kho-hoc-lieu', 'giao-va-cham-bai-tap', 'ngan-hang-cau-hoi',
    'import-bo-de', 'moi-hoc-sinh-qua-link', 'chuyen-doi-khong-gian', 'de-thi-va-khao-thi',
    'goi-dich-vu-va-cai-dat'
  ].map(slug => [`/huong-dan/giao-vien/${slug}`, 'h1']),
  ...[
    'bat-dau', 'tham-gia-lop', 'khong-gian-lop-hoc', 'nop-bai-tap', 'lam-bai-kiem-tra', 'chuyen-doi-khong-gian'
  ].map(slug => [`/huong-dan/hoc-sinh/${slug}`, 'h1'])
]
const failures = []
const blocked = []
const observations = []
const routes = publicDomains ? publicPages.filter(([route]) =>
  ['/login', '/register', '/tinh-nang', '/huong-dan-cai-dat', '/pricing'].includes(route)) : publicPages

if (!publicDomains) {
  for (const [, address] of targets) {
    const url = new URL(address)
    assert.equal(url.protocol, 'http:')
    assert.ok(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname), 'Use local fixtures')
  }
}
await mkdir(output, { recursive: true })
const browser = await puppeteer.launch({ executablePath: browserPath, headless: true })

try {
  for (const [name, address] of targets) {
    const origin = new URL(address).origin
    const context = await browser.createBrowserContext()
    const page = await context.newPage()
    await page.setBypassServiceWorker(true)
    await page.setCacheEnabled(false)
    await page.setRequestInterception(true)
    page.on('request', request => {
      const url = new URL(request.url())
      if (['GET', 'HEAD'].includes(request.method()) &&
          (url.origin === origin || ['fonts.googleapis.com', 'fonts.gstatic.com'].includes(url.hostname))) {
        return request.continue()
      }
      return request.abort()
    })
    await page.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }])

    for (const [width, height] of viewportSizes) {
      const errors = []
      const onError = error => errors.push(error.message)
      page.on('pageerror', onError)
      page.setDefaultTimeout(5000)
      await page.setViewport({ width, height, deviceScaleFactor: 1 })
      try {
        const response = await page.goto(origin, { waitUntil: 'load', timeout: 15000 })
        assert.equal(response?.status(), 200)
        await page.waitForFunction(() => Boolean(document.querySelector('.ec-hero-art img')?.naturalWidth))
        await page.evaluate(() => document.fonts.ready.then(() => undefined))
        const layout = await page.evaluate(() => ({
          width: document.documentElement.clientWidth,
          scrollWidth: document.documentElement.scrollWidth,
          mainSections: document.querySelectorAll('main > section').length,
          heroImageReady: Boolean(document.querySelector('.ec-hero-art img')?.naturalWidth),
          fontLoaded: [...document.fonts].some(font => font.status === 'loaded' && font.family.includes('Plus Jakarta'))
        }))
        await page.screenshot({ path: resolve(output, `${name}-home-${width}.png`) })
        assert.equal(layout.scrollWidth, layout.width)
        assert.ok(layout.heroImageReady, 'The original hero image must load')

        const toggle = 'header button[aria-controls$=menu], header button[aria-controls=public-mobile-navigation]'
        const mobile = await page.$eval(toggle, element => getComputedStyle(element).display !== 'none')
        const hasMenuBinding = await page.$eval(toggle, element => element.hasAttribute('aria-expanded'))
        if (mobile && !hasMenuBinding && name === 'laravel') {
          blocked.push({ name, width, state: 'menu', reason: 'Alpine menu bindings were not initialised in the test browser' })
          const restored = await page.addStyleTag({ content: '#home-mobile-menu, header svg[x-cloak] { display: none !important; }' })
          await page.screenshot({ path: resolve(output, `${name}-home-normalized-${width}.png`) })
          await restored.evaluate(element => element.remove())
        } else if (mobile) {
          await page.click(toggle)
          await page.waitForFunction(selector => document.querySelector(selector)?.getAttribute('aria-expanded') === 'true', {}, toggle)
          const menu = await page.$eval(toggle, element => element.getAttribute('aria-controls'))
          await page.waitForSelector(`#${menu} a[href$="/hoc-sinh"]`, { visible: true })
          await page.screenshot({ path: resolve(output, `${name}-home-menu-${width}.png`) })
          await page.click(toggle)
        }

        const questions = await page.$$('#faq details > summary')
        assert.ok(questions.length >= 2)
        await questions[0].click()
        await questions[1].click()
        assert.equal(await page.$$eval('#faq details[open]', items => items.length), 1)
        await page.screenshot({ path: resolve(output, `${name}-home-faq-${width}.png`) })
        assert.deepEqual(errors, [])
        observations.push({ name, route: '/', width, height, mobile, ...layout, status: 'PASS' })
      } catch (error) {
        failures.push({ name, width, error: error.message })
      } finally {
        page.off('pageerror', onError)
      }

      for (const [route, selector] of routes) {
        errors.length = 0
        page.on('pageerror', onError)
        try {
          const response = await page.goto(origin + route, { waitUntil: 'load', timeout: 15000 })
          assert.equal(response?.status(), 200)
          await page.waitForSelector(selector, { visible: true })
          if (name === 'rust' && route === '/pricing') {
            await page.waitForSelector('main article h2', { visible: true })
          }
          await page.evaluate(() => document.fonts.ready.then(() => undefined))
          assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
          const captureName = `${name}${route.replaceAll('/', '-')}`
          await page.screenshot({ path: resolve(output, `${captureName}-${width}.png`) })
          if (name === 'laravel') {
            const uninitialisedOverlay = await page.evaluate(() => {
              const dialog = document.querySelector('[x-show="lightboxOpen"][x-cloak]')
              return dialog && getComputedStyle(dialog).display !== 'none'
            })
            if (uninitialisedOverlay) {
              blocked.push({ name, route, width, state: 'lightbox', reason: 'The Alpine lightbox was still open before interaction in the test browser' })
              const collapsed = await page.addStyleTag({ content: '[x-cloak] { display: none !important; }' })
              await page.screenshot({ path: resolve(output, `${captureName}-normalized-${width}.png`) })
              await collapsed.evaluate(element => element.remove())
            }
          }
          if (route === '/faq') {
            const items = await page.$$('main details > summary')
            assert.ok(items.length >= 2)
            await items[1].click()
            assert.equal(await page.$$eval('main details[open]', items => items.length), 1)
            assert.ok(await items[1].evaluate(summary => summary.parentElement.open))
          }
          assert.deepEqual(errors, [])
          observations.push({ name, route, width, height, status: 'PASS' })
        } catch (error) {
          failures.push({ name, route, width, error: error.message })
        } finally {
          page.off('pageerror', onError)
        }
      }
    }
    await context.close()
  }
} finally {
  await browser.close()
}

console.log(JSON.stringify({ passed: observations.length, observations, failures, blocked, output }, null, 2))
if (failures.length) process.exitCode = 1
