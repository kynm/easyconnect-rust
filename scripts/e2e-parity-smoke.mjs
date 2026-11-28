import assert from 'node:assert/strict'
import { randomUUID } from 'node:crypto'
import { createRequire } from 'node:module'
import { mkdir, mkdtemp, rm, rmdir, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const require = createRequire(process.env.EASYCONNECT_BROWSER_PACKAGE ??
  'D:/laragon/www/easyconnect/package.json')
const puppeteer = require('puppeteer-core')
const comparison = process.argv.includes('--comparison')
const origin = comparison ? 'https://connectrust.easycheck.io.vn' :
  new URL(process.env.EC_E2E_ORIGIN ?? 'http://127.0.0.1:18091').origin
if (!comparison) assert.match(origin, /^http:\/\/(127\.0\.0\.1|localhost):\d+$/)
const executablePath = process.env.EASYCONNECT_BROWSER_EXE ??
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe'

const browser = await puppeteer.launch({ executablePath, headless: true })
const failures = []
const fixtureDir = await mkdtemp(join(tmpdir(), 'easyconnect-essay-'))
const essayFile = join(fixtureDir, 'tài-liệu-tự-luận.pdf')
const examFile = join(fixtureDir, 'De-thi-doi-chieu.txt')
const resourceFile = join(fixtureDir, 'tai-lieu-lop.pdf')
const coverFile = join(fixtureDir, 'anh-bia-lop.png')
await writeFile(essayFile, '%PDF-1.4\nEasyConnect staging exercise\n%%EOF\n')
await writeFile(examFile, 'Câu 1. Hai cộng hai?\nA. 3\nB. 4\nĐáp án: B\n')

function monitor(page) {
  page.on('pageerror', (error) => failures.push(error.message))
  page.on('response', (response) => {
    if (response.status() >= 500 && new URL(response.url()).origin === origin) {
      failures.push(`HTTP ${response.status()} ${new URL(response.url()).pathname}`)
    }
  })
}

async function submitForm(page, endpoint, selector) {
  const pending = page.waitForResponse((response) =>
    response.url() === `${origin}${endpoint}` && response.request().method() === 'POST')
  await clickCentered(page, selector)
  const response = await pending
  assert.equal(response.status(), 200, endpoint)
  return (await response.json()).data
}

async function clickCentered(page, selector) {
  const control = await page.waitForSelector(selector, { visible: true })
  assert.ok(control, selector)
  await control.evaluate(element => element.scrollIntoView({ block: 'center', inline: 'nearest' }))
  await page.locator(selector).click()
}

async function verifyVisibleHeading(page, path, title) {
  await page.waitForFunction((expectedPath, expectedTitle) =>
    location.pathname === expectedPath &&
    Array.from(document.querySelectorAll('h1')).some((h) => h.textContent.includes(expectedTitle)),
  {}, path, title)
}

async function browserJson(page, path, payload) {
  const result = await page.evaluate(async ({ path, payload }) => {
    let init
    if (payload !== undefined) {
      const session = await fetch('/api/v1/auth/session', { cache: 'no-store' })
      const csrf = session.headers.get('x-csrf-token')
      await session.body?.cancel()
      if (!session.ok || !csrf) throw new Error('Authenticated session required')
      init = {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', 'x-csrf-token': csrf },
        body: JSON.stringify(payload)
      }
    }
    const response = await fetch(path, init)
    return { status: response.status, data: (await response.json()).data }
  }, { path, payload })
  assert.equal(result.status, 200, path)
  return result.data
}

async function login(page, role) {
  const username = `parity_${randomUUID().replaceAll('-', '').slice(0, 14)}`
  const password = `Parity!${randomUUID()}`
  const registrationContext = await browser.createBrowserContext()
  try {
    const registrationPage = await registrationContext.newPage()
    const ready = await registrationPage.goto(`${origin}/health/ready`, { waitUntil: 'domcontentloaded' })
    assert.equal(ready?.status(), 200)
    const status = await registrationPage.evaluate(async fixture => {
      const response = await fetch('/api/v1/auth/register', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(fixture)
      })
      await response.body?.cancel()
      return response.status
    }, { name: `QA ${role}`, username, password, role })
    assert.equal(status, 200, `create ${role} fixture`)
  } finally {
    await registrationContext.close()
  }
  await page.goto(`${origin}/login`, { waitUntil: 'domcontentloaded' })
  await page.waitForSelector('#identifier', { visible: true })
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
  await teacher.waitForSelector('button[aria-controls=public-mobile-navigation]', { visible: true })
  await teacher.click('button[aria-controls=public-mobile-navigation]')
  assert.equal(await teacher.$eval('button[aria-controls=public-mobile-navigation]',
    (menu) => menu.getAttribute('aria-expanded')), 'true')
  await teacher.click('#public-mobile-navigation a[href="/hoc-sinh"]')
  await teacher.waitForFunction(() => location.pathname === '/hoc-sinh')

  await teacher.evaluate(() => navigator.serviceWorker.ready.then(() => undefined))
  await teacher.reload()
  await teacher.waitForFunction(() => Boolean(navigator.serviceWorker.controller))
  const workerTarget = await browser.waitForTarget(target =>
    target.type() === 'service_worker' && target.url() === `${origin}/sw.js`)
  const worker = await workerTarget.worker()
  const pushNotice = await worker.evaluate(async () => {
    const original = self.registration.showNotification
    let shown
    self.registration.showNotification = async (title, options) => { shown = { title, ...options } }
    try {
      let displaying
      const event = new Event('push')
      Object.assign(event, {
        data: { json: () => ({ tag: '01ARZ3NDEKTSV4RRFFQ69G5FAV', body: 'Nội dung thử riêng tư' }) },
        waitUntil: promise => { displaying = promise },
      })
      self.dispatchEvent(event)
      await displaying
      return shown
    } finally {
      self.registration.showNotification = original
    }
  })
  assert.deepEqual(pushNotice, {
    title: 'EasyConnect', body: 'Bạn có thông báo mới.', tag: '01ARZ3NDEKTSV4RRFFQ69G5FAV',
  })
  console.log('PASS Service Worker handles a synthetic Web Push without showing message details')
  await teacher.goto(`${origin}/app?source=pwa`, { waitUntil: 'domcontentloaded' })
  await teacher.waitForFunction(() => location.pathname === '/login' &&
    Boolean(document.querySelector('form input[autocomplete="current-password"]')))
  console.log('PASS mobile student navigation and warm Service Worker /app redirect')

  await login(teacher, 'TEACHER')
  await teacher.goto(`${origin}/teacher/classes`)
  await verifyVisibleHeading(teacher, '/teacher/classes', 'Lớp học của tôi')
  await teacher.locator('button ::-p-text(Tạo lớp học mới)').click()
  const className = 'Lớp kiểm thử đối chiếu'
  await teacher.type('form input[required]', className)
  const creating = teacher.waitForResponse((response) =>
    response.url() === `${origin}/api/v1/classes` && response.request().method() === 'POST')
  await teacher.click('form button[type=submit]')
  const created = await creating
  assert.equal(created.status(), 200)
  const { data: classroom } = await created.json()
  assert.equal(classroom.join_policy, 'REQUIRE_APPROVAL')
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
  await student.waitForFunction(() => document.body.innerText.includes('Vui lòng chờ giáo viên duyệt'))
  await teacher.goto(`${origin}/teacher/classes/${classroom.public_id}`)
  await teacher.locator('#class-section-manage').click()
  const approving = teacher.waitForResponse((response) =>
    new URL(response.url()).pathname.endsWith('/approve') && response.request().method() === 'POST')
  await teacher.locator('button ::-p-text(Duyệt)').click()
  assert.equal((await approving).status(), 200, 'approve pending student')
  const studentClass = `/student/classes/${classroom.public_id}`
  await student.goto(`${origin}${studentClass}`)
  await verifyVisibleHeading(student, studentClass, className)
  await student.reload()
  await verifyVisibleHeading(student, studentClass, className)
  console.log('PASS student login, /app, join by code, teacher approval and reload')

  const teacherClass = `/teacher/classes/${classroom.public_id}`
  await teacher.goto(`${origin}${teacherClass}`)
  const scheduleDialog = 'dialog[aria-labelledby="class-schedule-title"]'
  await clickCentered(teacher, '::-p-aria(Lịch học)')
  await clickCentered(teacher, `${scheduleDialog} ::-p-aria(Sửa lịch hằng tuần)`)
  await clickCentered(teacher, `${scheduleDialog} ::-p-aria(Thêm buổi học)`)
  await teacher.locator(`${scheduleDialog} ::-p-aria(Phòng học)`).fill('Phòng học Edge')
  await clickCentered(teacher, `${scheduleDialog} ::-p-aria(Lưu lịch học)`)
  await teacher.waitForFunction(selector => document.querySelector(selector)?.innerText.includes('Đã cập nhật lịch học.'), {}, scheduleDialog)
  await clickCentered(teacher, `${scheduleDialog} ::-p-aria(Đóng)`)
  await clickCentered(student, '::-p-aria(Lịch học)')
  await student.waitForFunction(selector => document.querySelector(selector)?.innerText.includes('Phòng học Edge'), {}, scheduleDialog)
  assert.equal(await student.$(`${scheduleDialog} ::-p-aria(Sửa lịch hằng tuần)`), null)
  await clickCentered(student, `${scheduleDialog} ::-p-aria(Đóng)`)
  console.log('PASS teacher edits the weekly schedule and student opens the saved schedule')
  await teacher.screenshot({ path: coverFile })
  await clickCentered(teacher, '::-p-aria(Ảnh bìa lớp)')
  const coverInput = await teacher.waitForSelector('dialog[open] input[type=file]', { visible: true })
  await coverInput.uploadFile(coverFile)
  await teacher.waitForSelector('dialog[open] canvas', { visible: true })
  const coverPath = `/api/v1/classes/${classroom.public_id}/cover`
  await submitForm(teacher, coverPath, 'dialog[open] ::-p-aria(Lưu ảnh bìa)')
  await student.reload()
  await student.waitForFunction(path => [...document.querySelectorAll('main img')].some(image =>
    image.src.includes(path) && image.naturalWidth === 1200 && image.naturalHeight === 320), {}, coverPath)
  await clickCentered(teacher, '::-p-aria(Ảnh bìa lớp)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Gỡ ảnh bìa)')
  const removingCover = teacher.waitForResponse(response => response.url() === `${origin}${coverPath}` && response.request().method() === 'DELETE')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lưu ảnh bìa)')
  assert.equal((await removingCover).status(), 200)
  assert.equal(await student.evaluate(async path => (await fetch(path)).status, coverPath), 404)
  console.log('PASS teacher uploads and removes class cover and student sees the re-encoded banner')
  const feed = `/api/v1/classes/${classroom.public_id}/feed`
  await teacher.locator('textarea[aria-label="Nội dung bảng tin"]').fill('Thông báo thử nghiệm bảng tin')
  const post = await submitForm(teacher, feed, 'button ::-p-text(Đăng bài)')
  await clickCentered(teacher, '[aria-label="Tùy chọn bài viết"]')
  await clickCentered(teacher, '::-p-aria(Sửa bài viết)')
  await teacher.locator('textarea[aria-label="Sửa nội dung bài viết"]').fill('Thông báo đã cập nhật')
  await clickCentered(teacher, '::-p-aria(Lưu thay đổi)')
  await teacher.waitForFunction(() => document.querySelector('article')?.innerText.includes('Thông báo đã cập nhật'))
  await clickCentered(teacher, '[aria-label="Tùy chọn bài viết"]')
  await clickCentered(teacher, '::-p-aria(Ghim lên đầu)')
  await teacher.waitForFunction(() => document.querySelector('article')?.innerText.includes('Đã ghim'))
  for (const width of [375, 390, 430, 768, 1366]) {
    await student.setViewport({ width, height: width < 768 ? 844 : 900 })
    await student.reload()
    await student.waitForFunction(() => document.querySelector('article')?.innerText.includes('Thông báo đã cập nhật'))
    assert.equal(await student.$('[aria-label="Tùy chọn bài viết"]'), null)
    assert.equal(await student.$eval('html', page => page.scrollWidth <= page.clientWidth), true, `feed at ${width}px`)
  }
  await student.setViewport({ width: 390, height: 844 })
  await clickCentered(teacher, '[aria-label="Tùy chọn bài viết"]')
  await clickCentered(teacher, '::-p-aria(Xóa bài viết)')
  const deleting = teacher.waitForResponse(response =>
    response.url() === `${origin}${feed}/${post.public_id}` && response.request().method() === 'DELETE')
  await clickCentered(teacher, '::-p-aria(Xác nhận xóa)')
  assert.equal((await deleting).status(), 200)
  await student.reload()
  await student.waitForFunction(() => document.body.innerText.includes('Chưa có bài viết.'))
  console.log('PASS feed edit, pin, delete, reload, student controls and five viewport widths')

  await teacher.click('button[aria-controls=workspace-mobile-menu]')
  assert.equal(await teacher.$eval('button[aria-controls=workspace-mobile-menu]',
    (menu) => menu.getAttribute('aria-expanded')), 'true')
  for (const route of ['exam-import', 'quizzes', 'subscription', 'settings']) {
    assert.ok(await teacher.$(`#workspace-mobile-menu a[href="/teacher/${route}"]`))
  }
  await teacher.goto(`${origin}/teacher/exam-import`)
  await verifyVisibleHeading(teacher, '/teacher/exam-import', 'Nhập đề thi')
  await teacher.waitForSelector('input[type=file]:not([disabled])')
  await (await teacher.$('input[type=file]')).uploadFile(examFile)
  await teacher.waitForSelector('form fieldset input[type=checkbox]:enabled', { visible: true })
  const answerChoices = await teacher.$$('form fieldset input[type=checkbox]')
  assert.equal(answerChoices.length, 3)
  for (const [index, choice] of answerChoices.slice(0, 2).entries()) {
    if (await choice.evaluate(input => input.checked) !== (index === 1)) await choice.click()
  }
  assert.equal(await answerChoices[2].evaluate(input => input.checked), false)
  await answerChoices[2].click()
  assert.equal(await answerChoices[2].evaluate(input => input.checked), true)
  await clickCentered(teacher, 'form button[type=submit]:enabled ::-p-text(Lưu bản nháp)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã lưu bản nháp.'))
  await teacher.reload()
  await teacher.locator('button ::-p-text(Mở)').click()
  const committing = teacher.waitForResponse(response =>
    new URL(response.url()).pathname.endsWith('/commit') && response.request().method() === 'POST')
  await teacher.locator('button ::-p-text(Tạo đề thi)').click()
  const committed = await committing
  assert.equal(committed.status(), 200)
  const { quiz_public_id: importedQuiz } = (await committed.json()).data
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã tạo đề thi gồm 1 câu'))
  console.log('PASS edit, confirm, save, reload and commit imported exam')

  await teacher.goto(`${origin}/teacher/classes/${classroom.public_id}`)
  await teacher.locator('#class-section-roadmap').click()
  await teacher.waitForSelector('#roadmap-phase-title', { visible: true })
  await teacher.locator('#roadmap-phase-title').fill('Giai đoạn ôn tập')
  await clickCentered(teacher, '::-p-aria(Thêm giai đoạn)')
  await clickCentered(teacher, '::-p-aria(Sửa giai đoạn)')
  await teacher.locator('::-p-aria(Nội dung học)').fill('Giai đoạn ôn tập đã sửa')
  await clickCentered(teacher, '::-p-aria(Lưu giai đoạn)')
  await clickCentered(teacher, '::-p-aria(Đánh dấu hoàn thành)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã đánh dấu hoàn thành.'))
  await clickCentered(teacher, '::-p-aria(Thêm mục học)')
  await teacher.locator('#roadmap-item-title').fill('Giải bài mẫu')
  await teacher.locator('::-p-aria(Loại nội dung)').fill('URL')
  await teacher.locator('::-p-aria(Đường dẫn liên kết)').fill('https://example.org/on-tap')
  await clickCentered(teacher, '::-p-aria(Lưu và giao mục)')
  await clickCentered(teacher, '::-p-aria(Đánh giá học sinh)')
  await clickCentered(teacher, 'button ::-p-text(Sửa đánh giá)')
  await teacher.waitForSelector('article form select', { visible: true, timeout: 8000 }).catch(async error => {
    const detail = await teacher.evaluate(() => ({
      text: document.querySelector('article')?.innerText,
      fields: [...document.querySelectorAll('article input, article select, article textarea')].map(field => ({
        tag: field.tagName, form: field.form?.tagName, visible: field.getBoundingClientRect().height > 0,
      })),
    }))
    throw new Error(`Roadmap evaluation unavailable: ${JSON.stringify(detail)} ${failures.join(', ')} ${error.message}`)
  })
  await teacher.select('article form select', 'ACHIEVED')
  await teacher.type('article form textarea', 'Đã hoàn thành bài mẫu.')
  await clickCentered(teacher, 'button ::-p-text(Lưu đánh giá)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã công bố đánh giá.'))
  await clickCentered(teacher, '::-p-aria(Ma trận lộ trình)')
  await teacher.waitForFunction(() => document.querySelector('dialog[open] table')?.innerText.includes('Đã hoàn thành bài mẫu.'))
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Đóng)')
  await student.goto(`${origin}${studentClass}`)
  await student.locator('#class-section-roadmap').click()
  await student.waitForFunction(() => document.body.innerText.includes('Đã hoàn thành bài mẫu.') &&
    document.body.innerText.includes('1/1 mục đạt yêu cầu') &&
    document.body.innerText.includes('Giai đoạn ôn tập đã sửa'))
  assert.equal(await student.$eval('a[href="https://example.org/on-tap"]', link => link.textContent.trim()), 'Mở tài liệu liên kết')
  await clickCentered(teacher, '::-p-aria(Sửa mục học)')
  await teacher.locator('::-p-aria(Tên mục học)').fill('Giải bài mẫu đã sửa')
  await clickCentered(teacher, '::-p-aria(Lưu mục học)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã sửa mục học.'))
  await clickCentered(teacher, '::-p-aria(Nhân bản)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Giải bài mẫu đã sửa (Bản sao)'))
  console.log('PASS teacher assigns a roadmap item and student sees published evaluation')

  await teacher.goto(`${origin}/teacher/assignments`)
  await verifyVisibleHeading(teacher, '/teacher/assignments', 'Danh mục Bài tập')
  await teacher.locator('button ::-p-text(Tạo bài tập mới)').click()
  const assignmentTitle = 'Bài tập kiểm thử đã chỉnh sửa'
  await teacher.type('[aria-label="Tiêu đề bài tập"]', 'Bài tập kiểm thử đối chiếu')
  await teacher.select('[aria-label="Hình thức nộp"]', 'TEXT')
  await (await teacher.$('form input[type=file]')).uploadFile(essayFile)
  await teacher.locator('form button[type=submit] ::-p-text(Tạo bài tập)').click()
  await teacher.locator('article button ::-p-text(Sửa bài tập)').click()
  await teacher.locator('article form input[type=text]').fill(assignmentTitle)
  await teacher.locator('article button ::-p-text(Lưu bài tập)').click()
  await teacher.waitForFunction((title) => document.querySelector('article h2')?.textContent === title, {}, assignmentTitle)
  await teacher.locator('article button ::-p-text(Giao cho Lớp)').click()
  await teacher.select('dialog select', classroom.public_id)
  await teacher.locator('dialog button ::-p-text(Xác nhận giao bài)').click()
  await teacher.waitForFunction(() => document.body.innerText.includes('Giao bài tập cho lớp thành công.'))

  const loadingAssignments = student.waitForResponse((response) =>
    response.url().startsWith(`${origin}/api/v1/learning/assignments`))
  await student.goto(`${origin}${studentClass}`)
  await clickCentered(student, '#class-section-assignments')
  await clickCentered(student, '::-p-aria(Mở bài tập)')
  assert.equal((await loadingAssignments).status(), 200, 'student assignment list')
  await verifyVisibleHeading(student, '/student/assignments', 'Bài tập & Đánh giá')
  await student.waitForFunction((title) => document.body.innerText.includes(title), {}, assignmentTitle)
  const assignedHomework = (await browserJson(student, '/api/v1/learning/assignments')).find(item => item.title === assignmentTitle)
  const homeworkFileUrl = `/api/v1/assignment-publications/${assignedHomework.public_id}/files/0`
  assert.equal(assignedHomework.prompt_files.length, 1)
  assert.equal(await student.evaluate(async (url) => (await fetch(url, { headers: { Range: 'bytes=0-4' } })).status, homeworkFileUrl), 206)
  assert.equal((await fetch(`${origin}${homeworkFileUrl}`, { redirect: 'manual' })).status, 401)
  await student.locator('article button ::-p-text(Làm bài)').click()
  await student.type('article form textarea', 'Bài làm văn bản trên Edge.')
  await student.click('article form button[type=submit]')
  await student.waitForFunction(() => document.body.innerText.includes('Đã nộp bài thành công.'))
  await teacher.goto(`${origin}${teacherClass}`)
  await clickCentered(teacher, '#class-section-assignments')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã nộp 1/1'))
  await clickCentered(teacher, 'a::-p-aria(Xem bài nộp)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Bài làm văn bản trên Edge.'))
  await clickCentered(teacher, 'article button ::-p-text(Chấm bài)')
  await teacher.locator('article form input[inputmode=decimal]').fill('8.5')
  await teacher.type('article form textarea', 'Đã xác minh trên Edge.')
  const gradingHomework = teacher.waitForResponse(response =>
    new URL(response.url()).pathname.endsWith('/grade') && response.request().method() === 'POST')
  await clickCentered(teacher, '::-p-aria(Lưu điểm)')
  assert.equal((await gradingHomework).status(), 200, 'grade from classroom link')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã lưu điểm bài nộp.'))
  await student.reload()
  await student.waitForFunction(() => document.body.innerText.includes('8.50') &&
    document.body.innerText.includes('Đã xác minh trên Edge.'))
  for (const page of [teacher, student]) {
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false)
  }
  await teacher.goto(`${origin}/teacher/classes/${classroom.public_id}`)
  await clickCentered(teacher, '#class-section-assignments')
  await clickCentered(teacher, '::-p-aria(Sửa bài tập)')
  await clickCentered(teacher, '::-p-aria(Gỡ tệp hiện tại khi lưu)')
  await (await teacher.$('dialog[open] input[type=file]')).uploadFile(examFile)
  const homeworkUpdated = teacher.waitForResponse(response =>
    response.request().method() === 'PATCH' && new URL(response.url()).pathname.endsWith(`/assignments/${assignedHomework.public_id}`))
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lưu bài tập)')
  assert.equal((await homeworkUpdated).status(), 200)
  const updatedHomework = (await browserJson(student, '/api/v1/learning/assignments')).find(item => item.public_id === assignedHomework.public_id)
  assert.deepEqual(updatedHomework.prompt_files.map(file => file.name), ['De-thi-doi-chieu.txt'])
  assert.equal(updatedHomework.score, '8.50')
  assert.match(await student.evaluate(async (url) => (await fetch(url)).text(), homeworkFileUrl), /Hai cộng hai/)
  await teacher.locator('#class-section-gradebook').click()
  await teacher.waitForFunction(() => document.querySelector('table')?.innerText.includes('8.5'))
  assert.equal(await teacher.evaluate(() => document.documentElement.scrollWidth > innerWidth), false)
  assert.deepEqual(failures, [])
  console.log('PASS mobile workspace navigation, publish homework, submit text, grade, reopen results and class gradebook')

  await clickCentered(teacher, '#class-section-comments')
  await teacher.waitForSelector('select option[value]:not([value=""])')
  const studentOption = await browserJson(student, '/api/v1/auth/session')
  await teacher.select('label select[required]', studentOption.public_id)
  await teacher.locator('#class-comment-content').fill('Nhận xét định kỳ từ Edge')
  await clickCentered(teacher, '::-p-aria(Lưu nhận xét)')
  await clickCentered(teacher, '::-p-aria(Sửa nhận xét)')
  await teacher.locator('#class-comment-content').fill('Nhận xét đã sửa từ Edge')
  await clickCentered(teacher, '::-p-aria(Lưu nhận xét)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Nhận xét đã sửa từ Edge'))
  await student.goto(`${origin}${studentClass}`)
  await clickCentered(student, '#class-section-comments')
  await student.waitForFunction(() => document.body.innerText.includes('Nhận xét đã sửa từ Edge'))
  assert.ok(!(await student.$('::-p-aria(Sửa nhận xét)')))
  console.log('PASS teacher edits a period comment and student reads the updated text')

  await clickCentered(teacher, 'button ::-p-text(Nhận xét theo đợt)')
  const periodInput = 'dialog[open] input[list="class-comment-periods"]'
  await teacher.locator(periodInput).fill('dot-kiem-thu')
  await teacher.keyboard.press('Tab')
  await teacher.locator(`#period-comment-${studentOption.public_id}`).fill('Nhận xét tự động lưu')
  await teacher.waitForFunction(() => document.querySelector('dialog[open]')?.innerText.includes('Đã lưu 1 nhận xét.'))
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lịch sử)')
  await teacher.waitForFunction(() => document.querySelector('dialog[aria-labelledby="comment-history-title"]')?.innerText.includes('Nhận xét tự động lưu'))
  await clickCentered(teacher, 'dialog[aria-labelledby="comment-history-title"] ::-p-aria(Đóng)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Xuất ảnh cả lớp)')
  await teacher.waitForFunction(() => {
    const image = document.querySelector('dialog[aria-labelledby="comment-export-title"][open] img')
    return image?.complete && image.naturalWidth === 800
  })
  const imageDownload = await teacher.$eval('dialog[aria-labelledby="comment-export-title"] a[download]', async link => {
    const response = await fetch(link.href)
    return { mime: response.headers.get('Content-Type'), name: link.download, bytes: (await response.arrayBuffer()).byteLength }
  })
  assert.equal(imageDownload.mime, 'image/png')
  assert.equal(imageDownload.name, 'nhan-xet-ca-lop.png')
  assert.ok(imageDownload.bytes > 1000)
  await clickCentered(teacher, 'dialog[aria-labelledby="comment-export-title"] ::-p-aria(Đóng)')
  await clickCentered(teacher, 'dialog[aria-labelledby="comment-period-title"] ::-p-aria(Đóng)')
  await student.reload()
  await clickCentered(student, '#class-section-comments')
  await student.waitForFunction(() => document.body.innerText.includes('Nhận xét tự động lưu'))
  console.log('PASS period autosave, teacher history, PNG export and student access after reload')
  await clickCentered(teacher, 'button ::-p-text(Nhận xét theo đợt)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lịch sử)')
  await clickCentered(teacher, 'dialog[aria-labelledby="comment-history-title"] ::-p-aria(Dùng nhận xét này cho kỳ đang mở)')
  await teacher.waitForFunction(() => document.querySelector('dialog[aria-labelledby="comment-period-title"][open]')?.innerText.includes('Đã lưu 1 nhận xét.'))
  const reusedComments = await browserJson(student, `/api/v1/classes/${classroom.public_id}/comments`)
  assert.ok(reusedComments.some(row => row.period_key === 'dot-kiem-thu' && row.comment === 'Nhận xét đã sửa từ Edge'))
  await clickCentered(teacher, 'dialog[aria-labelledby="comment-period-title"] ::-p-aria(Đóng)')
  console.log('PASS previous-period comment copied into the open period and saved')

  await clickCentered(teacher, '::-p-aria(Thêm nội dung)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Tạo bài giảng)')
  await teacher.locator('::-p-aria(Tiêu đề bài giảng)').fill('Bài giảng Markdown trên Edge')
  await teacher.locator('#lesson-markdown').fill('**Nội dung bài giảng**')
  const lessonFile = await teacher.waitForSelector('dialog[open] input[type=file]', { visible: true })
  await lessonFile.uploadFile(essayFile)
  await clickCentered(teacher, '::-p-aria(Xem trước)')
  await teacher.waitForSelector('dialog[open] .lesson-markdown strong', { visible: true })
  await submitForm(teacher, `/api/v1/classes/${classroom.public_id}/lessons`, '::-p-aria(Lưu bài giảng)')
  await student.goto(`${origin}${studentClass}`)
  await clickCentered(student, '#class-section-lessons')
  await clickCentered(student, '::-p-aria(Mở bài giảng)')
  await student.waitForSelector('dialog[open] .lesson-markdown strong', { visible: true })
  assert.equal(await student.$eval('dialog[open] .lesson-markdown strong', tag => tag.textContent), 'Nội dung bài giảng')
  const lessonAttachment = await student.$eval('dialog[open] a[href*="/attachments/files/"][href*="download"]', link => link.getAttribute('href'))
  assert.deepEqual(await student.evaluate(async path => {
    const response = await fetch(path, { headers: { Range: 'bytes=0-4' } })
    return { status: response.status, signature: await response.text() }
  }, lessonAttachment), { status: 206, signature: '%PDF-' })
  await clickCentered(teacher, '::-p-aria(Mở bài giảng)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Sửa bài giảng)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Gỡ liên kết tệp)')
  const lessonSaved = teacher.waitForResponse(response =>
    response.url().startsWith(`${origin}/api/v1/classes/${classroom.public_id}/lessons/`) &&
    response.request().method() === 'PATCH')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lưu bài giảng)')
  assert.equal((await lessonSaved).status(), 200)
  assert.equal(await student.evaluate(async path => (await fetch(path)).status, lessonAttachment), 404)
  console.log('PASS Markdown lesson, student PDF range and attachment access removed after unlinking')

  await teacher.goto(`${origin}${teacherClass}`)
  await clickCentered(teacher, '#class-section-quizzes')
  await clickCentered(teacher, '::-p-aria(Tạo bài nộp file)')
  await teacher.waitForSelector(`form select option[value="${classroom.public_id}"]`)
  assert.equal(await teacher.$eval('form select', select => select.value), classroom.public_id)
  await teacher.type('form input[type=text]', 'Bài tự luận có tệp')
  await teacher.$$eval('input[type="datetime-local"]', ([open, close]) => {
    for (const [input, offset] of [[open, -5], [close, 10]]) {
      const date = new Date(Date.now() + offset * 60_000)
      date.setMinutes(date.getMinutes() - date.getTimezoneOffset())
      input.value = date.toISOString().slice(0, 16)
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }
  })
  await (await teacher.$('form input[type=file]')).uploadFile(essayFile)
  const essay = await submitForm(teacher, '/api/v1/essay-assessments', 'button ::-p-text(Lưu nháp đề)')
  console.log('PASS create essay draft from teacher form')
  await teacher.locator('button ::-p-text(Công bố đề)').click()
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã công bố bài tự luận.'))
  await student.goto(`${origin}/student/assignments`)
  const essayCard = 'article ::-p-text(Bài tự luận có tệp)'
  await student.waitForSelector(essayCard)
  const promptUrl = `/api/v1/essay-assessments/${essay.public_id}/files/0`
  assert.equal(await student.evaluate(async (url) => (await fetch(url)).status, promptUrl), 200)
  console.log('PASS student reads published essay and private prompt file')
  await student.locator('article button ::-p-text(Làm bài)').click()
  await (await student.$('article form input[type=file]')).uploadFile(essayFile)
  const essaySubmission = await submitForm(student, `/api/v1/assignments/${essay.public_id}/submissions/upload`, 'article form button ::-p-text(Nộp bài)')
  console.log('PASS student uploads essay through assignment form')
  await teacher.goto(`${origin}${teacherClass}`)
  await clickCentered(teacher, '#class-section-quizzes')
  await teacher.waitForFunction(() => document.getElementById('class-section-quizzes')?.innerText.includes('1'))
  const essayRoster = teacher.waitForResponse(response => response.url() === `${origin}/api/v1/assignment-publications/${essay.public_id}/submissions`)
  await clickCentered(teacher, '::-p-aria(Bài nộp & chấm điểm)')
  const essayRosterResponse = await essayRoster
  assert.equal(essayRosterResponse.status(), 200)
  assert.equal((await essayRosterResponse.json()).data[0].public_id, essaySubmission.public_id)
  await clickCentered(teacher, 'article button ::-p-text(Chấm bài)')
  console.log('PASS teacher opens submitted essay')
  await teacher.waitForSelector('article form input[type=number]', { visible: true })
  await teacher.type('article form input[type=number]', '7.25')
  await teacher.type('article form textarea', 'Đã đọc tệp bài làm.')
  await (await teacher.$('article form input[type=file]')).uploadFile(essayFile)
  assert.equal(await teacher.$eval('article form input[type=number]', input => input.value), '7.25')
  assert.equal(await teacher.$eval('article form', form => form.checkValidity()), true, 'valid essay grade form')
  const draftGrade = teacher.waitForResponse(response =>
    response.url() === `${origin}/api/v1/essay-submissions/${essaySubmission.public_id}/draft-grade`,
  { timeout: 15000 }).catch(async error => {
    const alert = await teacher.$eval('[role=alert]', node => node.innerText).catch(() => '')
    throw new Error(`Essay grade request failed: ${alert || failures.join(', ') || error.message}`)
  })
  await clickCentered(teacher, 'article form button ::-p-text(Lưu điểm nháp)')
  assert.equal((await draftGrade).status(), 200)
  console.log('PASS teacher saves draft essay grade')
  const feedbackUrl = `/api/v1/essay-submissions/${essaySubmission.public_id}/feedback/0`
  assert.equal(await student.evaluate(async (url) => (await fetch(url)).status, feedbackUrl), 404)
  await submitForm(teacher, `/api/v1/essay-submissions/${essaySubmission.public_id}/publish-grade`, 'button ::-p-text(Công bố điểm)')
  await student.reload()
  await student.waitForFunction(() => document.body.innerText.includes('7.25') && document.body.innerText.includes('Đã đọc tệp bài làm.'))
  assert.equal(await student.evaluate(async (url) => (await fetch(url)).status, feedbackUrl), 200)
  console.log('PASS essay draft, publish, student file submission, private grade and released feedback')

  await teacher.setViewport({ width: 1366, height: 768 })
  await teacher.goto(`${origin}/teacher/questions`)
  await teacher.type('textarea[placeholder="Nội dung câu hỏi..."]', 'Một cộng một bằng mấy?')
  await teacher.type('[placeholder="Đáp án A"]', 'Hai')
  await teacher.type('[placeholder="Đáp án B"]', 'Ba')
  const question = await submitForm(teacher, '/api/v1/questions', 'button ::-p-text(Lưu câu hỏi)')
  await teacher.goto(`${origin}${teacherClass}`)
  await clickCentered(teacher, '#class-section-quizzes')
  await clickCentered(teacher, '::-p-aria(Chọn từ đề có sẵn)')
  const quizTitle = 'Đề kiểm thử xem lại bài làm'
  await teacher.type('[placeholder="Tên đề kiểm tra..."]', quizTitle)
  await teacher.locator(`input[type=checkbox][value="${question.public_id}"]`).click()
  const quiz = await submitForm(teacher, '/api/v1/quizzes', 'button ::-p-text(Tạo đề thi)')
  await teacher.waitForSelector(`form select option[value="${quiz.public_id}"]`)
  await teacher.select('form select:first-of-type', quiz.public_id)
  assert.equal(await teacher.$eval('form select:nth-of-type(2)', select => select.value), classroom.public_id)
  await teacher.$$eval('input[type="datetime-local"]', ([open, close]) => {
    for (const [input, offset] of [[open, -5], [close, 10]]) {
      const date = new Date(Date.now() + offset * 60_000)
      date.setMinutes(date.getMinutes() - date.getTimezoneOffset())
      input.value = date.toISOString().slice(0, 16)
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }
  })
  const test = await submitForm(teacher, '/api/v1/quiz-assignments', 'button ::-p-text(Giao đề ngay)')

  await student.goto(`${origin}${studentClass}`)
  await student.locator('#class-section-quizzes').click()
  await student.waitForSelector('article time[datetime]')
  const schedule = await student.$$eval('article time[datetime]', nodes => nodes.map(node => Date.parse(node.dateTime)))
  assert.equal(schedule.length, 2)
  assert.ok(schedule[0] < Date.now() && Date.now() < schedule[1], 'student sees the assigned schedule')

  await student.goto(`${origin}/student/quiz/${test.assignment_public_id}`)
  await student.locator('section button ::-p-text(Hai)').click()
  await student.waitForFunction(() => document.body.innerText.includes('Đã lưu lên máy chủ'))
  await student.reload()
  await student.waitForFunction(() => Array.from(document.querySelectorAll('section button')).some((button) =>
    button.innerText.trim() === 'Hai' && button.classList.contains('bg-blue-50')))
  await student.locator('button ::-p-text(Nộp bài)').click()
  await clickCentered(student, 'dialog button ::-p-text(Xác nhận nộp bài)')
  await student.locator('a ::-p-text(Xem lại bài làm)').click()
  await student.waitForFunction(() => document.body.innerText.includes('Điểm số: 1.00') &&
    document.body.innerText.includes('Đáp án đúng'))
  assert.equal(await student.evaluate(() => document.documentElement.scrollWidth > innerWidth), false)
  await teacher.goto(`${origin}/teacher/quizzes/${quiz.public_id}/analytics`)
  await teacher.locator('button ::-p-text(Điều chỉnh điểm)').click()
  await teacher.locator('article input[type=number]').fill('0.75')
  await teacher.locator('article input[type=text]').fill('Đối chiếu điểm sau khi chấm')
  await teacher.locator('article button ::-p-text(Lưu điểm)').click()
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã lưu điểm lượt làm bài.'))
  await student.reload()
  await student.waitForFunction(() => document.body.innerText.includes('Điểm số: 0.75'))
  console.log('PASS scheduled quiz, autosave, review and teacher score adjustment')

  await teacher.goto(`${origin}/teacher/questions`)
  await teacher.waitForSelector('select:has(option[value=ESSAY])')
  await teacher.select('select:has(option[value=ESSAY])', 'ESSAY')
  await teacher.type('textarea[placeholder="Nội dung câu hỏi..."]', 'Giải thích cách làm của em.')
  const written = await submitForm(teacher, '/api/v1/questions', 'button ::-p-text(Lưu câu hỏi)')
  await teacher.goto(`${origin}/teacher/quizzes`)
  await teacher.type('[placeholder="Tên đề kiểm tra..."]', 'Đề kiểm thử câu viết')
  const writtenCheckbox = `input[type=checkbox][value="${written.public_id}"]`
  await clickCentered(teacher, writtenCheckbox)
  const writtenQuiz = await submitForm(teacher, '/api/v1/quizzes', 'button ::-p-text(Tạo đề thi)')
  await teacher.waitForSelector(`form select option[value="${writtenQuiz.public_id}"]`)
  await teacher.select('form select:first-of-type', writtenQuiz.public_id)
  await teacher.select('form select:nth-of-type(2)', classroom.public_id)
  const writtenTest = await submitForm(teacher, '/api/v1/quiz-assignments', 'button ::-p-text(Giao đề ngay)')
  await student.goto(`${origin}/student/quiz/${writtenTest.assignment_public_id}`)
  await student.waitForSelector('section textarea', { visible: true })
  await student.type('section textarea', 'Em giải thích cách làm.')
  await student.waitForFunction(() => document.body.innerText.includes('Đã lưu lên máy chủ'))
  await student.reload()
  await student.waitForFunction(() => document.querySelector('section textarea')?.value === 'Em giải thích cách làm.')
  await clickCentered(student, 'button ::-p-text(Nộp bài)')
  await clickCentered(student, 'dialog button ::-p-text(Xác nhận nộp bài)')
  await clickCentered(student, 'a ::-p-text(Xem lại bài làm)')
  await student.waitForFunction(() => /^\/student\/attempts\/[^/]+\/review$/.test(location.pathname))
  const writtenReview = student.url()
  await teacher.goto(`${origin}/teacher/quizzes/${writtenQuiz.public_id}/analytics`)
  await clickCentered(teacher, 'a ::-p-text(Chấm câu viết)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Em giải thích cách làm.'))
  await teacher.type('article input[type=number]', '0.65')
  await teacher.type('article textarea', 'Nhận xét câu viết.')
  await clickCentered(teacher, 'form button ::-p-text(Lưu điểm)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã chấm xong lượt thi.'))
  await student.goto(writtenReview)
  await student.waitForFunction(() => document.body.innerText.includes('Điểm số: 0.65') &&
    document.body.innerText.includes('Nhận xét câu viết.'), { timeout: 10000 }).catch(async error => {
    const review = await student.$eval('main', node => node.innerText.slice(0, 700)).catch(() => '')
    throw new Error(`Written review unavailable: ${review || error.message}`)
  })
  console.log('PASS written exam response, reload, manual grading and student result')

  const classApi = `/api/v1/classes/${classroom.public_id}`
  const members = await browserJson(teacher, classApi + '/members')
  const activeStudents = members.filter(member => member.role === 'STUDENT' && member.status === 'ACTIVE')
  const studentSession = await browserJson(student, '/api/v1/auth/session')
  assert.deepEqual(activeStudents.map(member => member.user_public_id), [studentSession.public_id])

  const resourceTitle = 'Tài liệu QA đối chiếu lớp'
  const printable = await browser.newPage()
  await printable.setContent('<html lang="vi"><meta charset="utf-8"><h1>Tài liệu kiểm thử lớp học</h1></html>')
  const pdf = Array.from(await printable.pdf())
  await printable.close()
  await writeFile(resourceFile, Uint8Array.from(pdf))
  const uploaded = await teacher.evaluate(async bytes => {
    const session = await fetch('/api/v1/auth/session', { cache: 'no-store' })
    const csrf = session.headers.get('x-csrf-token')
    await session.body?.cancel()
    const data = new FormData()
    data.append('file', new File([new Uint8Array(bytes)], 'tai-lieu-kiem-thu.pdf', { type: 'application/pdf' }))
    const response = await fetch('/api/v1/files/upload', { method: 'POST', headers: { 'x-csrf-token': csrf }, body: data })
    return { status: response.status, file: (await response.json()).data }
  }, pdf)
  assert.equal(uploaded.status, 200, 'upload classroom material PDF')
  const resource = await browserJson(teacher, '/api/v1/resources', { title: resourceTitle, is_private: true, teacher_file_public_id: uploaded.file.public_id })
  await teacher.goto(`${origin}${teacherClass}`)
  await clickCentered(teacher, '#class-section-resources')
  await clickCentered(teacher, '::-p-aria(Thêm từ Kho học liệu)')
  await clickCentered(teacher, `::-p-aria(${resourceTitle})`)
  await submitForm(teacher, `${classApi}/resources/${resource.public_id}/publish`, '::-p-aria(Thêm vào lớp)')
  const materials = await browserJson(student, classApi + '/materials')
  assert.deepEqual(materials.resources.map(item => item.public_id), [resource.public_id])
  const pendingTitle = 'Bài tập QA chưa nộp'
  const pendingHomework = await browserJson(teacher, '/api/v1/assignments', { title: pendingTitle, submission_type: 'TEXT' })
  const pendingPublication = await browserJson(teacher, `/api/v1/assignments/${pendingHomework.public_id}/publications`, { class_public_id: classroom.public_id })
  const assignments = await browserJson(student, '/api/v1/learning/assignments')
  assert.equal(assignments.length, 3)

  await browserJson(teacher, '/api/v1/quiz-assignments', {
    class_public_id: classroom.public_id,
    quiz_public_id: importedQuiz
  })
  await student.goto(`${origin}${studentClass}`)
  await student.locator('#class-section-quizzes').click()
  await student.waitForFunction(() => document.querySelectorAll('main article').length === 3)
  await student.locator('#class-section-resources').click()
  await student.waitForFunction(title => document.querySelector('main')?.innerText.includes(title), {}, resourceTitle)
  const preview = await student.waitForSelector('::-p-aria(Xem online)', { visible: true })
  const filePath = await preview.evaluate(link => link.getAttribute('href'))
  const download = await student.waitForSelector('a[download="tai-lieu-kiem-thu.pdf"]', { visible: true })
  const downloadPath = await download.evaluate(link => link.getAttribute('href'))
  assert.ok(filePath.endsWith('?preview=true'))
  assert.equal(downloadPath, filePath.split('?')[0])
  const pdfResult = await student.evaluate(async ({ filePath, downloadPath }) => {
    const preview = await fetch(filePath, { headers: { Range: 'bytes=0-4' } })
    const file = await fetch(downloadPath)
    return { preview: preview.status, signature: await preview.text(), download: file.status,
      inline: preview.headers.get('content-disposition')?.startsWith('inline;'),
      attachment: file.headers.get('content-disposition')?.startsWith('attachment;'),
      cache: preview.headers.get('cache-control'), size: (await file.arrayBuffer()).byteLength }
  }, { filePath, downloadPath })
  assert.deepEqual(pdfResult, { preview: 206, signature: '%PDF-', download: 200, inline: true,
    attachment: true, cache: 'private, no-store', size: pdf.length })
  const evidenceDir = join('target/migration-qa/sample-class', comparison ? 'comparison' : 'local')
  await mkdir(evidenceDir, { recursive: true })
  await student.screenshot({ path: join(evidenceDir, 'student-resource-390x844.png') })
  console.log('PASS sample classroom contains one active student, one resource, three assignments and three quizzes')
  await clickCentered(teacher, `::-p-aria(Gỡ ${resourceTitle})`)
  await clickCentered(teacher, '::-p-aria(Xác nhận gỡ)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã gỡ học liệu khỏi lớp.'))
  assert.deepEqual((await browserJson(student, classApi + '/materials')).resources, [])
  assert.equal(await student.evaluate(async path => (await fetch(path)).status, filePath), 404)
  assert.equal(await student.evaluate(async path => (await fetch(path)).status,
    `/api/v1/files/${uploaded.file.public_id}/download`), 403)
  assert.ok((await browserJson(teacher, '/api/v1/resources')).some(item => item.public_id === resource.public_id))
  console.log('PASS choose and remove class resource in the UI while keeping its library entry')
  await clickCentered(teacher, '::-p-aria(Thêm nội dung)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Tải tài liệu)')
  const resourceInput = await teacher.waitForSelector('dialog[open] input[type=file]', { visible: true })
  await resourceInput.uploadFile(resourceFile)
  await teacher.locator('dialog[open] ::-p-aria(Tiêu đề)').fill('Tài liệu tải trực tiếp')
  await clickCentered(teacher, '::-p-aria(Tải lên và thêm vào lớp)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã tải lên và thêm 1 tài liệu vào lớp.'))
  const updatedMaterials = await browserJson(student, classApi + '/materials')
  assert.ok(updatedMaterials.resources.some(item => item.title === 'Tài liệu tải trực tiếp'))
  console.log('PASS teacher uploads a PDF from the class menu and student can list it')
  await clickCentered(teacher, '::-p-aria(Sửa Tài liệu tải trực tiếp)')
  await teacher.locator('dialog[open] ::-p-aria(Tiêu đề)').fill('Tài liệu đã đổi tên')
  await teacher.locator('dialog[open] ::-p-aria(Chủ đề)').fill('Ôn tập')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lưu tài liệu)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã cập nhật tài liệu.'))
  assert.ok((await browserJson(student, classApi + '/materials')).resources.some(item =>
    item.title === 'Tài liệu đã đổi tên' && item.topic === 'Ôn tập' && item.can_edit === false))
  console.log('PASS teacher updates material metadata and student reads the published fields')
  await clickCentered(teacher, '#class-section-assignments')
  const homeworkRow = `li:has(a[href*="${pendingPublication.public_id}"])`
  await clickCentered(teacher, `${homeworkRow} ::-p-aria(Sửa bài tập)`)
  await teacher.locator('dialog[open] ::-p-aria(Tiêu đề)').fill('Bài tập QA sửa tại lớp')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lưu bài tập)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã cập nhật bài tập.'))
  assert.ok((await browserJson(student, '/api/v1/learning/assignments')).some(item => item.title === 'Bài tập QA sửa tại lớp'))
  await clickCentered(teacher, `${homeworkRow} ::-p-aria(Gỡ bài tập)`)
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Xác nhận gỡ bài tập)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã gỡ bài tập khỏi lớp.'))
  assert.ok(!(await browserJson(student, '/api/v1/learning/assignments')).some(item => item.public_id === pendingPublication.public_id))
  assert.ok((await browserJson(teacher, '/api/v1/assignments')).some(item => item.public_id === pendingHomework.public_id))
  console.log('PASS edit and detach homework in its class while retaining the assignment in the library')
  const quickBank = await browserJson(teacher, '/api/v1/question-banks', { name: 'Bộ đề nhanh Edge' })
  await browserJson(teacher, '/api/v1/questions', {
    bank_public_id: quickBank.public_id, content: 'Số nào là số chẵn?', question_type: 'SINGLE_CHOICE',
    options: [{ content: 'Hai', is_correct: true }, { content: 'Ba', is_correct: false }],
  })
  await clickCentered(teacher, '#class-section-quizzes')
  await clickCentered(teacher, '::-p-aria(Kiểm tra nhanh)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Bỏ ngân hàng)')
  await teacher.select('dialog[open] select', quickBank.public_id)
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Thêm ngân hàng)')
  await teacher.locator('dialog[open] ::-p-aria(Tiêu đề)').fill('Bài kiểm tra nhanh Edge')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Tiếp tục)')
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Xem trước đề)')
  await teacher.waitForFunction(() => document.querySelector('dialog[open]')?.innerText.includes('Số nào là số chẵn?'))
  const quickQuiz = await submitForm(teacher, `${classApi}/quick-quizzes`, 'dialog[open] ::-p-aria(Giao kiểm tra nhanh)')
  await teacher.waitForFunction(() => document.body.innerText.includes('Đã giao bài kiểm tra nhanh.'))
  const overrideBlock = `article:has(a[href*="${quickQuiz.quiz_public_id}"])`
  await clickCentered(teacher, `${overrideBlock} ::-p-aria(Bù giờ cho học sinh)`)
  await teacher.select('dialog[open] select', studentOption.public_id)
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Lưu bù giờ)')
  await teacher.waitForFunction(() => document.querySelector('dialog[open]')?.innerText.includes('Đã lưu cấu hình bù giờ.'))
  await clickCentered(teacher, 'dialog[open] ::-p-aria(Đóng)')
  const quickAttempt = await browserJson(student, `/api/v1/attempts/start/${quickQuiz.assignment_public_id}`, {})
  assert.equal(quickAttempt.questions.length, 1)
  assert.equal(quickAttempt.questions[0].content, 'Số nào là số chẵn?')
  assert.ok(quickAttempt.questions[0].options.every(option => !Object.hasOwn(option, 'is_correct')))
  console.log('PASS three-step Quick Quiz preview, publication and student snapshot')
  assert.deepEqual(failures, [])
} finally {
  await browser.close()
  await rm(essayFile, { force: true })
  await rm(examFile, { force: true })
  await rm(resourceFile, { force: true })
  await rm(coverFile, { force: true })
  await rmdir(fixtureDir)
}
