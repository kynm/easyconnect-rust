import { spawn } from 'node:child_process'
import { performance } from 'node:perf_hooks'

const PORT = 8099
const BASE_URL = `http://127.0.0.1:${PORT}`

function percentile(sorted, p) {
  if (sorted.length === 0) return 0
  const idx = Math.min(sorted.length - 1, Math.ceil((p / 100) * sorted.length) - 1)
  return Number(sorted[idx].toFixed(2))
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

async function runWave(path, concurrency, totalRequests) {
  const latencies = []
  let okCount = 0
  let err5xx = 0
  let nextIdx = 0

  async function worker() {
    while (true) {
      const idx = nextIdx++
      if (idx >= totalRequests) break
      const t0 = performance.now()
      try {
        const res = await fetch(`${BASE_URL}${path}`)
        await res.arrayBuffer()
        const dt = performance.now() - t0
        latencies.push(dt)
        if (res.status >= 500) err5xx++
        else if (res.ok) okCount++
      } catch {
        err5xx++
      }
    }
  }

  const tStart = performance.now()
  await Promise.all(Array.from({ length: concurrency }, () => worker()))
  const elapsedSec = (performance.now() - tStart) / 1000
  latencies.sort((a, b) => a - b)

  return {
    path,
    concurrency,
    totalRequests,
    okCount,
    err5xx,
    rps: Number((totalRequests / elapsedSec).toFixed(1)),
    p50_ms: percentile(latencies, 50),
    p95_ms: percentile(latencies, 95),
    p99_ms: percentile(latencies, 99)
  }
}

async function main() {
  const proc = spawn('d:/laragon/www/easyconnect-rust/target/release/easyconnect-server.exe', [], {
    env: {
      ...process.env,
      APP_ENV: 'staging',
      APP_HOST: '127.0.0.1',
      APP_PORT: String(PORT),
      DATABASE_URL: 'mysql://root:@127.0.0.1:3306/easyconnect_rust_staging',
      DATABASE_MAX_CONNECTIONS: '10',
      RUST_LOG: 'warn'
    },
    stdio: 'ignore'
  })

  try {
    const ready = await waitReady()
    if (!ready) throw new Error('Server failed to become ready on /health/ready')

    const results = []
    for (const c of [50, 100, 300]) {
      results.push(await runWave('/health/ready', c, c * 4))
      results.push(await runWave('/api/v1/packages', c, c * 4))
    }

    console.log(JSON.stringify({ pid: proc.pid, results }, null, 2))
  } finally {
    proc.kill()
  }
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})
