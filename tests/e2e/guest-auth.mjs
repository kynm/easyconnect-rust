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
const username = `guestqa_${randomUUID().slice(0, 8)}`
const initialPassword = randomUUID()
const replacementPassword = randomUUID()
const errors = []

try {
  const page = await browser.newPage()
  page.on('pageerror', error => errors.push(error.message))
  await page.setViewport({ width: 390, height: 844 })
  await page.goto(`${origin}/register`)
  await page.waitForSelector('input[name=role]:checked')
  assert.equal(await page.$eval('input[name=role]:checked', input => input.value), 'TEACHER')
  await page.click('label:has(input[value=STUDENT])')
  await page.type('#name', 'QA Học sinh')
  await page.type('#username', username)
  await page.type('#password', initialPassword)
  await page.type('#password_confirmation', replacementPassword)
  await page.click('button[type=submit]')
  await page.waitForFunction(() => document.querySelector('[role=alert]')?.textContent.includes('không khớp'))
  await page.locator('#password_confirmation').fill(initialPassword)
  const registered = page.waitForResponse(response => response.url() === `${origin}/api/v1/auth/register`)
  await page.click('button[type=submit]')
  const registration = await registered
  assert.equal(registration.status(), 200)
  const { data: { recovery_code: recoveryCode } } = await registration.json()
  assert.ok(recoveryCode)
  await page.waitForFunction(() => document.body.textContent.includes('Tôi đã lưu mã'))
  await page.locator('button').filter(button => button.textContent.includes('Tôi đã lưu mã')).click()
  await page.waitForFunction(() => location.pathname === '/student/dashboard')

  const signedOutPage = await (await browser.createBrowserContext()).newPage()
  signedOutPage.on('pageerror', error => errors.push(error.message))
  await signedOutPage.setViewport({ width: 390, height: 844 })
  await signedOutPage.goto(`${origin}/recover-account`)
  await signedOutPage.waitForSelector('#fg-email')
  await signedOutPage.type('#rec-id', username)
  await signedOutPage.type('#rec-code', recoveryCode)
  await signedOutPage.type('#rec-pw', replacementPassword)
  await signedOutPage.type('#rec-confirmation', initialPassword)
  await signedOutPage.click('form:has(#rec-id) button[type=submit]')
  await signedOutPage.waitForFunction(() => document.querySelector('[role=alert]')?.textContent.includes('không khớp'))
  await signedOutPage.locator('#rec-confirmation').fill(replacementPassword)
  const recovered = signedOutPage.waitForResponse(response => response.url() === `${origin}/api/v1/auth/recover-account`)
  await signedOutPage.click('form:has(#rec-id) button[type=submit]')
  assert.equal((await recovered).status(), 200)
  await signedOutPage.waitForSelector('[role=status]')
  await signedOutPage.click('a[href="/login"]')
  await signedOutPage.waitForSelector('#identifier')
  await signedOutPage.type('#identifier', username)
  await signedOutPage.type('#password', replacementPassword)
  await signedOutPage.click('button[type=submit]')
  await signedOutPage.waitForFunction(() => location.pathname === '/student/dashboard')
  assert.deepEqual(errors, [])
  console.log('PASS registration confirmation, recovery confirmation, recovery code and sign-in on local staging')
} finally {
  await browser.close()
}
