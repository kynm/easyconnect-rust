import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import { randomBytes } from 'node:crypto'
import { mkdir, mkdtemp, realpath, rm, writeFile } from 'node:fs/promises'
import { once } from 'node:events'
import { tmpdir } from 'node:os'
import { basename, dirname, join, resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { fileURLToPath } from 'node:url'

const legacyRoot = resolve(process.env.EC_LEGACY_ROOT ?? '../easyconnect')
const php = process.env.PHP_BINARY ?? 'D:/laragon/bin/php/php-8.3.36-1-Win32-vs16-x64/php.exe'
const url = new URL(process.env.EC_VISUAL_LEGACY ?? 'http://127.0.0.1:18765')
assert.equal(url.protocol, 'http:')
assert.equal(url.hostname, '127.0.0.1')
assert.ok(url.port)
const temporaryDirectory = await realpath(tmpdir())
const fixture = await mkdtemp(join(temporaryDirectory, 'easyconnect-http-fixture-'))
const database = join(fixture, 'fixture.sqlite')
const phpRouter = join(legacyRoot, 'tools/performance/isolated-http.php')
const relativeToWindowsDrive = path => path.replace(/^[A-Za-z]:/, '')
const env = {
  ...process.env,
  APP_ENV: 'testing',
  APP_DEBUG: 'false',
  APP_URL: url.origin,
  APP_KEY: `base64:${randomBytes(32).toString('base64')}`,
  APP_CONFIG_CACHE: relativeToWindowsDrive(join(fixture, 'unused-config.php')),
  APP_ROUTES_CACHE: relativeToWindowsDrive(join(fixture, 'unused-routes.php')),
  VIEW_COMPILED_PATH: join(fixture, 'storage/framework/views'),
  EC_PERF_ROOT: fixture,
  EC_PERF_PASSWORD: randomBytes(24).toString('base64url'),
  DB_CONNECTION: 'sqlite',
  DB_DATABASE: database,
  DB_URL: '',
  SESSION_DRIVER: 'file',
  SESSION_DOMAIN: '',
  SESSION_SECURE_COOKIE: 'false',
  CACHE_STORE: 'array',
  QUEUE_CONNECTION: 'sync',
  MAIL_MAILER: 'array',
  TELEGRAM_ENABLED: 'false',
  WEBPUSH_ENABLED: 'false',
  GOOGLE_DRIVE_ENABLED: 'false',
  EASYCHECK_INTEGRATION_ENABLED: 'false',
  LOG_CHANNEL: 'null'
}
const phpOptions = ['-d', `sys_temp_dir=${temporaryDirectory}`]
let server
let serverClosed
try {
  for (const dir of ['storage/framework/sessions', 'storage/framework/views', 'storage/framework/cache/data', 'storage/logs', 'storage/app']) {
    await mkdir(join(fixture, dir), { recursive: true })
  }
  await writeFile(database, '', { flag: 'wx' })
  const seed = spawnSync(php, [...phpOptions, phpRouter], { cwd: legacyRoot, env, encoding: 'utf8', windowsHide: true })
  assert.equal(seed.status, 0, 'Could not initialize the isolated SQLite fixture')
  server = spawn(php, [...phpOptions, '-S', url.host, '-t', 'public', phpRouter], {
    cwd: legacyRoot, env, stdio: 'ignore', windowsHide: true
  })
  serverClosed = once(server, 'close')
  let ready = false
  for (let attempt = 0; attempt < 30 && !ready; attempt++) {
    if (server.exitCode !== null) break
    const response = await fetch(url.origin, { signal: AbortSignal.timeout(1500) }).catch(() => null)
    ready = response?.status === 200
    await response?.body?.cancel()
    if (!ready) await delay(250)
  }
  assert.ok(ready && server.exitCode === null, 'The Laravel fixture must start on the specified loopback port')
  const workspace = process.env.EC_VISUAL_SCOPE === 'workspace'
  const parityScript = workspace ? './legacy-workspace.mjs' : './home-parity.mjs'
  const parityEnv = { ...process.env, EC_VISUAL_LEGACY: url.origin, EC_LEGACY_ROOT: legacyRoot }
  if (workspace) {
    const fixtureUsers = JSON.parse(seed.stdout)
    parityEnv.EC_LEGACY_TEACHER = fixtureUsers.teacher_email
    parityEnv.EC_LEGACY_STUDENT = fixtureUsers.student_email
    parityEnv.EC_LEGACY_CLASS = fixtureUsers.class
    parityEnv.EC_LEGACY_FIXTURE_PASSWORD = env.EC_PERF_PASSWORD
  }
  const parity = spawn(process.execPath, [fileURLToPath(new URL(parityScript, import.meta.url))], {
    env: parityEnv,
    stdio: 'inherit',
    windowsHide: true
  })
  const [status] = await once(parity, 'close')
  process.exitCode = status ?? 1
  server.kill()
  await serverClosed
} finally {
  if (server && server.exitCode === null && server.signalCode === null) {
    server.kill()
    await serverClosed
  }
  const fixturePath = await realpath(fixture)
  assert.equal(dirname(fixturePath), temporaryDirectory)
  assert.ok(basename(fixturePath).startsWith('easyconnect-http-fixture-'))
  await rm(fixturePath, { recursive: true })
}
