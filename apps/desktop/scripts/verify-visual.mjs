import { _electron as electron } from '@playwright/test'
import { mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createMockCore } from './mock-core/server.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const fixturePath = join(root, 'tests', 'fixtures', 'core-real.json')
const outDir = join(root, 'verification', 'screenshots')
const args = process.argv.slice(2)
function argValue(name, fallback) {
  const index = args.indexOf(name)
  if (index >= 0 && index + 1 < args.length) return args[index + 1]
  return fallback
}
const only = argValue('--only', null)
const manifest = []
const checks = {}
let activeCdp = null

async function startMock({ benchDiff = false } = {}) {
  const mock = createMockCore({ fixturePath, benchDiff })
  const info = await mock.listen(0)
  const dir = mkdtempSync(join(tmpdir(), 'grazing-visual-'))
  const homeDir = join(dir, 'home')
  const registrationPath = join(homeDir, '.grazing', 'service.json')
  mock.writeRegistration(registrationPath)
  const control = async (body) => {
    const response = await fetch(`${info.url}/__mock/control`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body)
    })
    return response.json()
  }
  return { mock, info, dir, homeDir, registrationPath, control }
}

async function launch({ benchDiff = false } = {}) {
  const ctx = await startMock({ benchDiff })
  const userDataDir = join(ctx.dir, 'userData')
  const executablePath = process.env.GRAZING_E2E_EXECUTABLE
  const launchArgs = executablePath ? [] : [join(root, 'out', 'main', 'index.js')]
  const app = await electron.launch({
    ...(executablePath ? { executablePath } : {}),
    args: launchArgs,
    env: {
      ...process.env,
      HOME: ctx.homeDir,
      GRAZING_SERVICE_JSON: '',
      GRAZING_DESKTOP_USER_DATA: userDataDir
    }
  })
  const page = await app.firstWindow()
  const errors = []
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`))
  const cdp = await page.context().newCDPSession(page)
  activeCdp = cdp
  await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1512, height: 982, deviceScaleFactor: 2, mobile: false })
  await page.waitForSelector('.t-row', { timeout: 20000 })
  await page.waitForTimeout(500)
  const close = async () => {
    try {
      await app.close()
    } catch {
      void 0
    }
    await ctx.mock.close()
  }
  return { app, page, cdp, errors, control: ctx.control, close }
}

async function shot(page, name, options = {}) {
  if (only && !name.includes(only)) return
  const file = join(outDir, name)
  if (activeCdp) {
    await activeCdp.send('Emulation.setDeviceMetricsOverride', { width: 1512, height: 982, deviceScaleFactor: 2, mobile: false })
    await page.waitForTimeout(150)
  }
  await page.screenshot({ path: file, ...options })
  manifest.push(name)
  console.log(`captured ${name}`)
}

async function captureMain() {
  const ctx = await launch()
  const { page } = ctx
  try {
    await shot(page, '01-overview-dark.png')

    await page.locator('.ws-row').first().click()
    await page.locator('.wd-title').waitFor()
    await page.waitForTimeout(450)
    await shot(page, '02-workspace-detail.png')
    checks.layout = await page.evaluate(() => {
      const rect = (selector) => {
        const element = document.querySelector(selector)
        if (!element) return null
        const box = element.getBoundingClientRect()
        return { left: Math.round(box.left * 100) / 100, right: Math.round(box.right * 100) / 100, width: Math.round(box.width * 100) / 100 }
      }
      const style = (selector, props) => {
        const element = document.querySelector(selector)
        if (!element) return null
        const computed = getComputedStyle(element)
        const result = {}
        for (const prop of props) result[prop] = computed.getPropertyValue(prop)
        return result
      }
      const head = rect('.wd-head')
      const title = rect('.wd-title')
      const tabs = rect('.wd-tabs-wrap')
      const body = rect('.wd-body')
      return {
        titleLeft: title?.left ?? null,
        tabsLeft: tabs?.left ?? null,
        tabsRight: tabs?.right ?? null,
        bodyLeft: body?.left ?? null,
        headContentLeft: head ? Math.round((head.left + 32) * 100) / 100 : null,
        titleTabsDeltaPx: title && tabs ? Math.round((tabs.left - title.left) * 100) / 100 : null,
        tabsWrapMargin: style('.wd-tabs-wrap', ['margin-left', 'margin-right', 'margin-top']),
        sidebarActive: style('.ws-row.active', ['margin-left', 'margin-right', 'border-radius', 'padding-left']),
        sidebarAccent: (() => {
          const row = document.querySelector('.ws-row.active')
          if (!row) return null
          const accent = getComputedStyle(row, '::before')
          return { width: accent.width, background: accent.backgroundColor, top: accent.top, bottom: accent.bottom, borderRadius: accent.borderRadius }
        })()
      }
    })

    await page.keyboard.press('Meta+k')
    await page.locator('.palette').waitFor()
    await page.waitForTimeout(350)
    await shot(page, '08-palette.png')
    await page.keyboard.press('Escape')
    await page.locator('.palette').waitFor({ state: 'detached' })

    await page.getByRole('tab', { name: '活动' }).click()
    await page.waitForTimeout(300)
    await shot(page, '03-workspace-activity.png')

    await page.getByRole('tab', { name: '概览' }).click()
    await page.getByRole('button', { name: /打开改动/ }).first().click()
    await page.locator('.wd-changes-tab .diff-body').waitFor()
    await page.waitForSelector('.code-row', { timeout: 10000 })
    await page.waitForTimeout(700)
    await shot(page, '04-changes-tab.png')

    await page.getByRole('button', { name: '专注阅读', exact: true }).click()
    await page.locator('.diff-view:not(.embedded) .diff-body').waitFor()
    await page.waitForTimeout(500)
    await shot(page, '05-diff-focus.png')

    await page.keyboard.press('Escape')
    await page.locator('.diff-view.embedded').waitFor()
    await page.waitForTimeout(350)
    checks.focusRestored = await page.evaluate(() => document.activeElement?.textContent?.trim() ?? '')
    await shot(page, '06-changes-tab-returned.png')

    await page.getByRole('button', { name: '查找当前文件' }).click()
    await page.locator('.df-find input').fill('api')
    await page.waitForSelector('.f-match', { timeout: 5000 })
    await page.getByRole('button', { name: '并排视图' }).click()
    await page.waitForSelector('.code-row.unified', { timeout: 5000 })
    await page.waitForTimeout(400)
    await shot(page, '07-changes-unified-find.png')

    await page.locator('.crumbs .crumb').first().click()
    await page.locator('.t-row').first().waitFor()
    await page.waitForTimeout(300)

    await page.getByRole('button', { name: '新建工作区' }).first().click()
    await page.locator('.create-sheet').waitFor()
    await page.locator('.wiz-row').getByRole('button', { name: '扫描项目' }).click()
    await page.locator('.project-row').first().waitFor()
    const checksLocator = page.locator('.project-row[aria-checked="false"]')
    const projectCount = Math.min(3, await checksLocator.count())
    for (let index = 0; index < projectCount; index += 1) {
      await page.locator('.project-row[aria-checked="false"]').first().click()
    }
    await page.getByRole('button', { name: '下一步' }).click()
    await page.locator('#wizard-intent').fill('云端浏览器接入三方接管 SDK')
    await page.locator('#wizard-name').fill('feat-browser-sdk-origin')
    await page.getByRole('button', { name: '下一步' }).click()
    await page.locator('.base-row').first().waitFor()
    await page.getByRole('button', { name: '下一步' }).click()
    await page.locator('.sum-panel').waitFor()
    await page.waitForTimeout(450)
    await shot(page, '09-create-wizard.png')
    await page.keyboard.press('Escape')
    await page.locator('.create-sheet').waitFor({ state: 'detached' })

    await page.locator('.ws-row').first().click()
    await page.locator('.wd-title').waitFor()
    await page.locator('.wd-rail').getByRole('button', { name: '移除工作区…' }).click()
    await page.getByRole('dialog').waitFor()
    await page.locator('.rm-table').waitFor()
    await page.waitForTimeout(350)
    await shot(page, '10-remove-dialog.png')
    await page.keyboard.press('Escape')
    await page.getByRole('dialog').waitFor({ state: 'detached' })

    await page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' }).click()
    await page.locator('.attach-sheet').waitFor()
    await page.locator('.attach-preview').waitFor()
    await page.locator('.attach-preview').filter({ hasNotText: '正在生成预览' }).waitFor()
    await page.waitForTimeout(350)
    await shot(page, '11-attach-orca.png')
    await page.keyboard.press('Escape')
    await page.locator('.attach-sheet').waitFor({ state: 'detached' })

    await page.keyboard.press('Meta+Comma')
    await page.locator('.set-title').waitFor()
    await page.getByRole('radio', { name: /浅色/ }).click()
    await page.waitForTimeout(500)
    await shot(page, '12-settings-light.png')

    await page.locator('.ws-row').first().click()
    await page.locator('.wd-title').waitFor()
    await page.locator('.crumbs .crumb').first().click()
    await page.locator('.t-row').first().waitFor()
    await page.waitForTimeout(400)
    await shot(page, '13-overview-light.png')
  } finally {
    const errors = ctx.errors.filter((entry) => entry.startsWith('pageerror'))
    await ctx.close()
    if (errors.length > 0) throw new Error(errors.join('\n'))
  }
}

async function captureBench() {
  const ctx = await launch({ benchDiff: true })
  const { page } = ctx
  try {
    const row = page.locator('.ws-row').filter({ hasText: 'feat-large-diff' }).first()
    await row.waitFor({ timeout: 10000 })
    await row.click()
    await page.locator('.wd-title').waitFor()
    await page.waitForTimeout(400)
    await page.getByRole('button', { name: /打开改动/ }).first().click()
    await page.locator('.wd-changes-tab .code-row').first().waitFor({ timeout: 15000 })
    await page.waitForTimeout(700)
    await shot(page, '15-large-diff.png')
  } finally {
    const errors = ctx.errors.filter((entry) => entry.startsWith('pageerror'))
    await ctx.close()
    if (errors.length > 0) throw new Error(errors.join('\n'))
  }
}

async function captureDisconnected() {
  const ctx = await launch()
  const { page, control } = ctx
  try {
    await control({ action: 'outage', value: true })
    await page.locator('.off-title').waitFor({ timeout: 10000 })
    await page.waitForTimeout(450)
    await shot(page, '14-disconnected.png')
  } finally {
    const errors = ctx.errors.filter((entry) => entry.startsWith('pageerror'))
    await ctx.close()
    if (errors.length > 0) throw new Error(errors.join('\n'))
  }
}

rmSync(outDir, { recursive: true, force: true })
mkdirSync(outDir, { recursive: true })
await captureMain()
if (!only || '14-disconnected'.includes(only)) await captureDisconnected()
if (!only || '15-large-diff.png'.includes(only)) await captureBench()
writeFileSync(join(outDir, 'manifest.json'), JSON.stringify({ viewport: { width: 1512, height: 982, deviceScaleFactor: 2 }, screenshots: manifest, checks }, null, 2))
console.log(`visual verification captured ${manifest.length} screenshots`)
