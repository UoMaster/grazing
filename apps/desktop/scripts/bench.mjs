import { spawn, spawnSync } from 'node:child_process'
import { _electron as electron } from '@playwright/test'
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync, mkdirSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createMockCore } from './mock-core/server.mjs'
import { sampleMemory } from './bench-memory.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const fixturePath = join(root, 'tests', 'fixtures', 'core-real.json')
const args = process.argv.slice(2)

function argValue(name, fallback) {
  const index = args.indexOf(name)
  if (index >= 0 && index + 1 < args.length) return args[index + 1]
  return fallback
}

const coldRuns = Number(argValue('--runs', '5'))
const largeRuns = Number(argValue('--large-runs', '5'))
const scrollMs = Number(argValue('--scroll-ms', '5000'))
const skipCold = args.includes('--skip-cold')
const skipLarge = args.includes('--skip-large')
const outputPath = argValue('--output', join(root, 'benchmarks', 'results.json'))
const quiet = args.includes('--quiet')

function log(message) {
  if (!quiet) console.log(message)
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms))
}

function round(value, digits = 2) {
  if (value === null || value === undefined || Number.isNaN(value)) return null
  const factor = 10 ** digits
  return Math.round(value * factor) / factor
}

function median(values) {
  const sorted = values.filter((value) => typeof value === 'number' && !Number.isNaN(value)).sort((a, b) => a - b)
  if (sorted.length === 0) return null
  const middle = Math.floor(sorted.length / 2)
  return sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2
}

function percentile(values, ratio) {
  const sorted = [...values].sort((a, b) => a - b)
  if (sorted.length === 0) return null
  const index = Math.min(sorted.length - 1, Math.max(0, Math.ceil(sorted.length * ratio) - 1))
  return sorted[index]
}

function readJson(path) {
  try {
    return JSON.parse(readFileSync(path, 'utf8'))
  } catch {
    return null
  }
}

function run(command, commandArgs) {
  const result = spawnSync(command, commandArgs, { encoding: 'utf8' })
  return result.status === 0 ? result.stdout.trim() : ''
}

function findBinary() {
  const explicit = argValue('--app', process.env.GRAZING_BENCH_APP || null)
  if (explicit) return { executable: explicit, args: [], mode: 'packaged', appPath: explicit.includes('.app/') ? explicit.slice(0, explicit.indexOf('.app/') + 4) : null }
  const release = join(root, 'release')
  if (existsSync(release)) {
    for (const entry of readdirSync(release)) {
      const candidate = join(release, entry, 'Grazing Desktop.app')
      const binary = join(candidate, 'Contents', 'MacOS', 'Grazing Desktop')
      if (existsSync(binary)) return { executable: binary, args: [], mode: 'packaged', appPath: candidate }
    }
  }
  const devElectron = join(root, 'node_modules', 'electron', 'dist', 'Electron.app', 'Contents', 'MacOS', 'Electron')
  if (existsSync(devElectron)) {
    return { executable: devElectron, args: [join(root, 'out', 'main', 'index.js')], mode: 'dev', appPath: null }
  }
  throw new Error('no packaged app or development Electron binary found')
}

function killTree(pid, signal) {
  try {
    process.kill(-pid, signal)
  } catch {
    try {
      process.kill(pid, signal)
    } catch {
      void 0
    }
  }
}

async function withMock(benchDiff, run) {
  const mock = createMockCore({ fixturePath, benchDiff })
  const info = await mock.listen(0)
  const dir = mkdtempSync(join(tmpdir(), 'grazing-bench-'))
  const homeDir = join(dir, 'home')
  const registrationPath = join(homeDir, '.grazing', 'service.json')
  mock.writeRegistration(registrationPath)
  try {
    return await run({ dir, homeDir, registrationPath, mock, info })
  } finally {
    await mock.close()
    rmSync(dir, { recursive: true, force: true })
  }
}

async function coldStartRun(binary, index) {
  return withMock(false, async ({ dir, homeDir, registrationPath }) => {
    const userDataDir = join(dir, 'userData')
    const runDir = join(dir, 'run')
    mkdirSync(runDir, { recursive: true })
    const progressPath = join(runDir, 'progress.json')
    const resultPath = join(runDir, 'result.json')
    const env = {
      ...process.env,
      HOME: homeDir,
      GRAZING_SERVICE_JSON: '',
      GRAZING_DESKTOP_USER_DATA: userDataDir,
      GRAZING_DESKTOP_BENCH: '1',
      GRAZING_DESKTOP_BENCH_MODE: 'quick',
      GRAZING_DESKTOP_RUN_DIR: runDir
    }
    const spawnWall = Date.now()
    const child = spawn(binary.executable, binary.args, { env, stdio: 'ignore', detached: true })
    let exited = false
    child.on('exit', () => {
      exited = true
    })
    let progress = null
    const timeoutAt = Date.now() + 30000
    while (Date.now() < timeoutAt) {
      progress = readJson(progressPath)
      if (progress && progress.phase === 'list-ready') break
      if (exited) break
      await sleep(25)
    }
    let memory = null
    let settledMemory = null
    if (progress && progress.phase === 'list-ready') {
      await sleep(300)
      memory = await sampleMemory(child.pid)
      await sleep(3000)
      settledMemory = await sampleMemory(child.pid)
      void registrationPath
    }
    killTree(child.pid, 'SIGTERM')
    await sleep(250)
    if (!exited) {
      killTree(child.pid, 'SIGKILL')
      await sleep(200)
    }
    const result = readJson(resultPath)
    const marks = readJson(join(runDir, 'marks.json'))
    return {
      index,
      ok: Boolean(progress && progress.phase === 'list-ready'),
      phase: progress ? progress.phase : null,
      error: progress ? null : 'list-ready mark was not recorded before timeout',
      spawnToReadyMs: progress ? progress.wall - spawnWall : null,
      processStartToReadyMs: progress ? progress.wall - progress.processStartWall : null,
      windowReadyMs: progress && progress.windowReadyWall ? progress.windowReadyWall - progress.processStartWall : null,
      startupData: progress ? progress.data : null,
      memoryAtReady: memory,
      memoryIdle: settledMemory,
      marks: marks ? marks.slice(-4) : null,
      result
    }
  })
}

async function largeDiffRun(binary, index) {
  return withMock(true, async ({ dir, homeDir, registrationPath }) => {
    const userDataDir = join(dir, 'userData')
    const runDir = join(dir, 'run')
    mkdirSync(runDir, { recursive: true })
    const env = {
      ...process.env,
      HOME: homeDir,
      GRAZING_SERVICE_JSON: '',
      GRAZING_DESKTOP_USER_DATA: userDataDir,
      GRAZING_DESKTOP_BENCH: '1',
      GRAZING_DESKTOP_BENCH_MODE: 'full',
      GRAZING_DESKTOP_RUN_DIR: runDir
    }
    void registrationPath
    const app = await electron.launch({ executablePath: binary.executable, args: binary.args, env })
    const appPid = app.process().pid
    const page = await app.firstWindow()
    const pageErrors = []
    page.on('pageerror', (error) => pageErrors.push(error.message))
    try {
      await page.setViewportSize({ width: 1512, height: 949 })
      await page.locator('.t-row').first().waitFor({ state: 'visible', timeout: 25000 })
      await page.waitForTimeout(600)
      const overviewMemory = appPid ? await sampleMemory(appPid, 3, 80) : null
      const row = page.locator('.ws-row').filter({ hasText: 'feat-large-diff' }).first()
      await row.waitFor({ state: 'visible', timeout: 8000 })
      await row.click()
      await page.locator('.wd-title').waitFor({ state: 'visible', timeout: 10000 })
      const openButton = page.getByRole('button', { name: /打开改动/ }).first()
      await openButton.waitFor({ state: 'visible', timeout: 10000 })
      await page.evaluate(() => {
        window.__grazingClickAt = 0
        window.__grazingRowsAt = 0
        window.__grazingLongTasks = []
        document.addEventListener(
          'click',
          (event) => {
            const target = event.target instanceof Element ? event.target.closest('button') : null
            if (target && (target.textContent ?? '').includes('打开改动')) window.__grazingClickAt = performance.now()
          },
          true
        )
        try {
          const observer = new PerformanceObserver((list) => {
            for (const entry of list.getEntries()) window.__grazingLongTasks.push(Math.round(entry.duration))
          })
          observer.observe({ entryTypes: ['longtask'] })
        } catch {
          void 0
        }
        const mutation = new MutationObserver(() => {
          if (!window.__grazingRowsAt && document.querySelector('.diff-scroll .code-row')) window.__grazingRowsAt = performance.now()
        })
        mutation.observe(document.body, { childList: true, subtree: true })
      })
      const clickWall = performance.now()
      await openButton.click()
      await page.locator('.diff-scroll .code-row').first().waitFor({ state: 'visible', timeout: 20000 })
      const firstPaintMs = round(performance.now() - clickWall, 2)
      const inPageFirstPaintMs = await page.evaluate(() => (window.__grazingClickAt > 0 ? performance.now() - window.__grazingClickAt : null))
      const probe = await page.evaluate(() => ({
        clickAt: Math.round(window.__grazingClickAt),
        rowsAt: Math.round(window.__grazingRowsAt),
        visibleAt: Math.round(performance.now()),
        longTasks: window.__grazingLongTasks
      }))
      const firstPaintSettledMs = round(performance.now() - clickWall, 2)
      await page.waitForTimeout(350)
      const largeDiffMemory = appPid ? await sampleMemory(appPid, 3, 80) : null
      const domState = await page.evaluate(() => {
        const path = document.querySelector('.df-path')?.textContent ?? ''
        const hunk = document.querySelector('.hunk-row')?.textContent ?? ''
        return { path, hunk, renderedRows: document.querySelectorAll('.diff-vrow').length }
      })
      const scroll = await page.evaluate(async (duration) => {
        const element = document.querySelector('.diff-scroll')
        if (!(element instanceof HTMLElement)) return { error: 'scroll element missing' }
        const maxScroll = Math.max(1, element.scrollHeight - element.clientHeight)
        const deltas = []
        const longTasks = []
        let observer = null
        try {
          observer = new PerformanceObserver((list) => {
            for (const entry of list.getEntries()) longTasks.push(entry.duration)
          })
          observer.observe({ entryTypes: ['longtask'] })
        } catch {
          void 0
        }
        const start = performance.now()
        let last = start
        let frames = 0
        let maxRenderedRows = 0
        let frameTimeout = null
        const result = await new Promise((resolve) => {
          const finish = () => {
            const elapsed = performance.now() - start
            if (observer) observer.disconnect()
            const valid = deltas.filter((value) => value > 0)
            const sorted = [...valid].sort((a, b) => a - b)
            const pick = (ratio) => {
              if (sorted.length === 0) return null
              return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(sorted.length * ratio) - 1))]
            }
            const fps = elapsed > 0 ? ((frames - 1) * 1000) / elapsed : 0
            resolve({
              durationMs: Math.round(elapsed),
              frames,
              fps: Math.round(fps * 100) / 100,
              averageFrameMs: valid.length > 0 ? Math.round((valid.reduce((sum, value) => sum + value, 0) / valid.length) * 100) / 100 : null,
              p95FrameMs: pick(0.95) === null ? null : Math.round(pick(0.95) * 100) / 100,
              p99FrameMs: pick(0.99) === null ? null : Math.round(pick(0.99) * 100) / 100,
              maxFrameMs: sorted.length > 0 ? Math.round(sorted[sorted.length - 1] * 100) / 100 : null,
              framesOver25Ms: valid.filter((value) => value > 25).length,
              framesOver50Ms: valid.filter((value) => value > 50).length,
              longTaskCount: longTasks.length,
              longTaskMaxMs: longTasks.length > 0 ? Math.round(Math.max(...longTasks) * 100) / 100 : null,
              maxRenderedRows,
              scrollHeight: element.scrollHeight,
              clientHeight: element.clientHeight,
              finalScrollTop: Math.round(element.scrollTop)
            })
          }
          const frame = (now) => {
            if (frames > 0) deltas.push(now - last)
            last = now
            frames += 1
            const elapsed = now - start
            const progress = Math.min(1, elapsed / duration)
            element.scrollTop = maxScroll * (0.12 + 0.6 * progress)
            const rendered = document.querySelectorAll('.diff-vrow').length
            if (rendered > maxRenderedRows) maxRenderedRows = rendered
            if (progress < 1) {
              window.requestAnimationFrame(frame)
            } else {
              if (frameTimeout !== null) window.clearTimeout(frameTimeout)
              finish()
            }
          }
          frameTimeout = window.setTimeout(() => finish(), duration + 4000)
          window.requestAnimationFrame(frame)
        })
        return result
      }, scrollMs)
      await page.waitForTimeout(150)
      const afterScrollMemory = appPid ? await sampleMemory(appPid, 3, 80) : null
      const marks = readJson(join(runDir, 'marks.json'))
      return {
        index,
        ok: pageErrors.length === 0,
        firstPaintMs,
        inPageFirstPaintMs: inPageFirstPaintMs === null ? null : Math.round(inPageFirstPaintMs * 100) / 100,
        probe,
        firstPaintSettledMs,
        domState,
        scroll,
        overviewMemory,
        largeDiffMemory,
        afterScrollMemory,
        marks,
        pageErrors
      }
    } finally {
      try {
        await app.close()
      } catch {
        void 0
      }
    }
  })
}

function summarizeCold(runs) {
  const ok = runs.filter((run) => run.ok)
  if (ok.length === 0) return null
  const pick = (key) => median(ok.map((run) => run[key]))
  return {
    runs: ok.length,
    spawnToReadyMs: round(pick('spawnToReadyMs'), 2),
    processStartToReadyMs: round(pick('processStartToReadyMs'), 2),
    windowReadyMs: round(pick('windowReadyMs'), 2),
    idleRssBytes: round(median(ok.map((run) => run.memoryIdle?.totalRssBytes ?? null)), 0),
    idleRssMiB: round(median(ok.map((run) => run.memoryIdle?.totalRssMiB ?? null)), 1),
    readyRssMiB: round(median(ok.map((run) => run.memoryAtReady?.totalRssMiB ?? null)), 1),
    processCount: round(median(ok.map((run) => run.memoryIdle?.processCount ?? null)), 0)
  }
}

function summarizeLarge(runs) {
  const ok = runs.filter((run) => run.ok && run.scroll && !run.scroll.error)
  if (ok.length === 0) return null
  const pick = (selector) => median(ok.map(selector).filter((value) => typeof value === 'number'))
  return {
    runs: ok.length,
    firstPaintMs: round(pick((run) => run.firstPaintMs), 2),
    scrollFps: round(pick((run) => run.scroll.fps), 2),
    averageFrameMs: round(pick((run) => run.scroll.averageFrameMs), 2),
    p95FrameMs: round(pick((run) => run.scroll.p95FrameMs), 2),
    p99FrameMs: round(pick((run) => run.scroll.p99FrameMs), 2),
    maxFrameMs: round(pick((run) => run.scroll.maxFrameMs), 2),
    framesOver25Ms: pick((run) => run.scroll.framesOver25Ms),
    framesOver50Ms: pick((run) => run.scroll.framesOver50Ms),
    longTaskCount: pick((run) => run.scroll.longTaskCount),
    maxRenderedRows: pick((run) => run.scroll.maxRenderedRows),
    rowCount: ok[0].domState?.hunk ?? null,
    overviewRssMiB: round(pick((run) => run.overviewMemory?.totalRssMiB), 1),
    largeDiffRssMiB: round(pick((run) => run.largeDiffMemory?.totalRssMiB), 1),
    afterScrollRssMiB: round(pick((run) => run.afterScrollMemory?.totalRssMiB), 1),
    largeDiffRssDeltaMiB: round(pick((run) => (run.largeDiffMemory && run.overviewMemory ? run.largeDiffMemory.totalRssMiB - run.overviewMemory.totalRssMiB : null)), 1)
  }
}

function artifactSizes(binary) {
  const sizes = { mode: binary.mode, executable: binary.executable }
  if (binary.appPath && existsSync(binary.appPath)) {
    sizes.appBytes = Number(run('du', ['-sk', binary.appPath]).split(/\s+/)[0]) * 1024
    sizes.appMiB = round(sizes.appBytes / (1024 * 1024), 1)
    const asar = join(binary.appPath, 'Contents', 'Resources', 'app.asar')
    if (existsSync(asar)) {
      sizes.asarBytes = statSync(asar).size
      sizes.asarMiB = round(sizes.asarBytes / (1024 * 1024), 2)
    }
    const releaseDir = dirname(binary.appPath)
    const dmg = readdirSync(releaseDir).find((name) => name.endsWith('.dmg'))
    if (dmg) {
      sizes.dmgBytes = statSync(join(releaseDir, dmg)).size
      sizes.dmgMiB = round(sizes.dmgBytes / (1024 * 1024), 1)
      sizes.dmgFile = dmg
    }
  }
  const assetsDir = join(root, 'out', 'renderer', 'assets')
  if (existsSync(assetsDir)) {
    sizes.rendererAssets = readdirSync(assetsDir)
      .filter((name) => name.endsWith('.js') || name.endsWith('.css'))
      .map((name) => ({ name, bytes: statSync(join(assetsDir, name)).size }))
  }
  return sizes
}

function systemInfo() {
  const memoryBytes = Number(run('sysctl', ['-n', 'hw.memsize']))
  return {
    os: `${run('sw_vers', ['-productName'])} ${run('sw_vers', ['-productVersion'])} (${run('sw_vers', ['-buildVersion'])})`,
    chip: run('sysctl', ['-n', 'machdep.cpu.brand_string']),
    memoryGb: Math.round((memoryBytes / 1024 ** 3) * 10) / 10,
    node: process.version,
    loadAverage: run('sysctl', ['-n', 'vm.loadavg'])
  }
}

async function main() {
  const binary = findBinary()
  const output = {
    generatedAt: new Date().toISOString(),
    system: systemInfo(),
    binary: { mode: binary.mode, executable: binary.executable, appPath: binary.appPath },
    artifacts: artifactSizes(binary),
    coldStart: { runs: [], summary: null },
    largeDiff: { scrollMs, runs: [], summary: null }
  }
  if (!skipCold) {
    for (let index = 1; index <= coldRuns; index += 1) {
      log(`cold start run ${index}/${coldRuns}...`)
      const runResult = await coldStartRun(binary, index)
      output.coldStart.runs.push(runResult)
      log(`  ${runResult.ok ? `${round(runResult.processStartToReadyMs, 1)} ms, idle ${runResult.memoryIdle?.totalRssMiB ?? '?'} MiB` : `failed: ${runResult.error}`}`)
      await sleep(400)
    }
    output.coldStart.summary = summarizeCold(output.coldStart.runs)
  }
  if (!skipLarge) {
    for (let index = 1; index <= largeRuns; index += 1) {
      log(`large diff run ${index}/${largeRuns}...`)
      const runResult = await largeDiffRun(binary, index)
      output.largeDiff.runs.push(runResult)
      log(`  ${runResult.ok ? `first paint ${runResult.firstPaintMs} ms, queue ${runResult.scroll?.fps} fps, p95 ${runResult.scroll?.p95FrameMs} ms` : `failed: ${runResult.pageErrors?.join('; ')}`}`)
      await sleep(500)
    }
    output.largeDiff.summary = summarizeLarge(output.largeDiff.runs)
  }
  mkdirSync(dirname(outputPath), { recursive: true })
  writeFileSync(outputPath, JSON.stringify(output, null, 2))
  console.log(JSON.stringify({ output: outputPath, artifacts: output.artifacts, coldStart: output.coldStart.summary, largeDiff: output.largeDiff.summary }, null, 2))
}

main().catch((error) => {
  console.error(error)
  process.exit(1)
})
