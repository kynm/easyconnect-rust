import { spawn } from 'node:child_process'
import fs from 'node:fs'
import { createRequire } from 'node:module'

const require = createRequire('d:/laragon/www/easyconnect/package.json')
const puppeteer = require('puppeteer-core')

const PORT = 18091
const BASE_URL = `http://127.0.0.1:${PORT}`

const EDGE_PATHS = [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe'
]

function findBrowser() {
  for (const p of EDGE_PATHS) {
    if (fs.existsSync(p)) return p
  }
  throw new Error('No Edge/Chrome binary found on host')
}

async function waitReady(maxMs = 15000) {
  const start = Date.now()
  while (Date.now() - start < maxMs) {
    try {
      const r = await fetch(`${BASE_URL}/health/ready`)
      if (r.ok) return true
    } catch {}
    await new Promise((r) => setTimeout(r, 250))
  }
  return false
}

async function main() {
  const browserPath = findBrowser()
  const proc = spawn('d:/laragon/www/easyconnect-rust/target/release/easyconnect-server.exe', [], {
    cwd: 'd:/laragon/www/easyconnect-rust',
    env: {
      ...process.env,
      APP_ENV: 'staging',
      APP_HOST: '127.0.0.1',
      APP_PORT: String(PORT),
      DATABASE_URL: 'mysql://root:@127.0.0.1:3306/easyconnect_rust_staging',
      FRONTEND_DIST_DIR: 'd:/laragon/www/easyconnect-rust/frontend/dist',
      RUST_LOG: 'info'
    },
    stdio: 'inherit'
  })

  let browser
  try {
    const ready = await waitReady()
    if (!ready) throw new Error('Rust server failed to start')

    browser = await puppeteer.launch({
      executablePath: browserPath,
      headless: true,
      args: ['--no-sandbox', '--disable-gpu']
    })

    const viewports = [360, 390, 430, 768, 1366, 1920]
    const routes = [
      '/',
      '/pricing',
      '/login',
      '/register',
      '/gioi-thieu',
      '/tinh-nang',
      '/hoc-sinh',
      '/trung-tam-giao-duc',
      '/ket-qua-hoc-tap',
      '/huong-dan-cai-dat',
      '/huong-dan',
      '/huong-dan/giao-vien/bat-dau',
      '/faq',
      '/bao-mat',
      '/support',
      '/privacy-policy',
      '/terms-of-service',
      '/data-deletion',
      '/recover-account',
      '/admin/login'
    ]

    const authedTeacherRoutes = [
      '/teacher/dashboard',
      '/teacher/classes',
      '/teacher/content',
      '/teacher/assignments',
      '/teacher/questions',
      '/teacher/exam-import',
      '/teacher/quizzes',
      '/teacher/connect-google-drive',
      '/teacher/subscription',
      '/teacher/settings',
      '/account/security'
    ]
    const report = []
    let easycheckRequests = 0

    const page = await browser.newPage()
    page.on('request', (req) => {
      if (req.url().includes('api.easycheck.io.vn')) easycheckRequests++
    })

    for (const width of viewports) {
      await page.setViewport({ width, height: 900 })
      for (const route of routes) {
        const pageErrors = []
        const consoleErrors = []
        const onPageError = (e) => pageErrors.push(String(e))
        const onConsole = (m) => {
          if (m.type() === 'error') consoleErrors.push(m.text())
        }
        page.on('pageerror', onPageError)
        page.on('console', onConsole)

        const resp = await page.goto(`${BASE_URL}${route}`, { waitUntil: 'networkidle0', timeout: 15000 })
        const metrics = await page.evaluate(() => {
          const doc = document.documentElement
          const imgs = Array.from(document.querySelectorAll('img'))
          const brokenImgs = imgs.filter((i) => !i.complete || i.naturalWidth === 0).length
          return {
            clientWidth: doc.clientWidth,
            scrollWidth: doc.scrollWidth,
            overflow: doc.scrollWidth > doc.clientWidth,
            brokenImgs,
            h1Count: document.querySelectorAll('h1').length
          }
        })

        page.off('pageerror', onPageError)
        page.off('console', onConsole)

        report.push({
          width,
          route,
          status: resp?.status() ?? 0,
          overflow: metrics.overflow,
          brokenImgs: metrics.brokenImgs,
          h1Count: metrics.h1Count,
          pageErrors: pageErrors.length,
          consoleErrors: consoleErrors.length
        })
      }
    }

    // Also test authenticated Teacher views across all 6 viewports (staging only)
    const e2eUser = `e2e_${Date.now()}`
    await page.goto(`${BASE_URL}/register`, { waitUntil: 'networkidle0', timeout: 15000 })
    const regOk = await page.evaluate(async (u) => {
      const r = await fetch('/api/v1/auth/register', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name: 'E2E Verification Teacher',
          username: u,
          email: `${u}@staging.local`,
          password: 'Password123!',
          role: 'TEACHER'
        })
      })
      return r.ok
    }, e2eUser)
    if (!regOk) throw new Error('Failed to register E2E teacher in staging DB')

    for (const width of viewports) {
      await page.setViewport({ width, height: 900 })
      for (const route of authedTeacherRoutes) {
        const pageErrors = []
        const consoleErrors = []
        const onPageError = (e) => pageErrors.push(String(e))
        const onConsole = (m) => {
          if (m.type() === 'error') consoleErrors.push(m.text())
        }
        page.on('pageerror', onPageError)
        page.on('console', onConsole)

        const resp = await page.goto(`${BASE_URL}${route}`, { waitUntil: 'networkidle0', timeout: 15000 })
        const metrics = await page.evaluate(() => {
          const doc = document.documentElement
          const imgs = Array.from(document.querySelectorAll('img'))
          const brokenImgs = imgs.filter((i) => !i.complete || i.naturalWidth === 0).length
          return {
            overflow: doc.scrollWidth > doc.clientWidth,
            brokenImgs,
            h1Count: document.querySelectorAll('h1').length
          }
        })
        page.off('pageerror', onPageError)
        page.off('console', onConsole)
        report.push({
          width,
          route,
          status: resp?.status() ?? 0,
          overflow: metrics.overflow,
          brokenImgs: metrics.brokenImgs,
          h1Count: metrics.h1Count,
          pageErrors: pageErrors.length,
          consoleErrors: consoleErrors.length
        })
      }
    }

    const failed = report.filter(
      (r) => r.status !== 200 || r.overflow || r.brokenImgs > 0 || r.pageErrors > 0 || r.consoleErrors > 0
    )

    console.log(
      JSON.stringify(
        {
          browser: browserPath,
          totalChecks: report.length,
          passed: report.length - failed.length,
          failedCount: failed.length,
          easycheckRequests,
          failures: failed
        },
        null,
        2
      )
    )
    if (failed.length > 0 || easycheckRequests > 0) process.exit(1)
  } finally {
    if (browser) await browser.close()
    proc.kill()
  }
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})
