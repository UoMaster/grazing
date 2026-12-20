import { expect, test, type Page } from '@playwright/test'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { launchApp, waitForOverview, type LaunchedApp } from './helpers'

const axeSource = readFileSync(join(process.cwd(), 'node_modules', 'axe-core', 'axe.min.js'), 'utf8')

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) await launched.close()
})

async function scan(page: Page, label: string): Promise<void> {
  await page.evaluate(axeSource)
  const results = await page.evaluate(async () => {
    const axe = (window as unknown as { axe: { run: (context: Document, options: unknown) => Promise<{ violations: Array<{ id: string; impact: string | null; help: string; nodes: Array<{ target: unknown[]; html: string; failureSummary?: string }> }> }> } }).axe
    return axe.run(document, {
      runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] },
      rules: { region: { enabled: false } }
    })
  })
  const violations = results.violations.filter((violation) => violation.impact === 'critical' || violation.impact === 'serious')
  const summary = violations.map((violation) => ({
    id: violation.id,
    impact: violation.impact,
    help: violation.help,
    nodes: violation.nodes.length,
    example: violation.nodes[0]?.target,
    html: violation.nodes[0]?.html.slice(0, 160),
    failure: violation.nodes[0]?.failureSummary?.slice(0, 220)
  }))
  expect(summary, `${label} accessibility violations`).toEqual([])
}

test('core screens pass automated accessibility checks', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await scan(page, 'overview')
  await page.locator('.ws-row').first().click()
  await expect(page.locator('.wd-title')).toBeVisible()
  await scan(page, 'workspace detail')
  await page.getByRole('button', { name: /打开改动/ }).first().click()
  await expect(page.locator('.hunk-row').first()).toBeVisible()
  await scan(page, 'diff reader')
  await page.keyboard.press('Meta+k')
  await expect(page.locator('.palette')).toBeVisible()
  await scan(page, 'command palette')
  await page.keyboard.press('Escape')
  await page.keyboard.press('Meta+Comma')
  await expect(page.locator('.set-title')).toBeVisible()
  await scan(page, 'settings')
  await page.keyboard.press('?')
  await expect(page.getByRole('dialog', { name: '键盘快捷键' })).toBeVisible()
  await scan(page, 'shortcuts dialog')
  await page.keyboard.press('Escape')
})

test('modal flows pass automated accessibility checks', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.getByRole('button', { name: '新建工作区' }).first().click()
  await expect(page.locator('.create-sheet')).toBeVisible()
  await scan(page, 'create wizard step 1')
  await page.locator('.wiz-row').getByRole('button', { name: '扫描项目' }).click()
  await page.getByRole('checkbox', { name: '选择项目 web-table-ssr' }).click()
  await page.getByRole('button', { name: '下一步' }).click()
  await page.locator('#wizard-intent').fill('云端浏览器接入三方接管 SDK')
  await page.locator('#wizard-name').fill('feat-browser-sdk-origin')
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.base-row')).toHaveCount(1)
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.sum-panel')).toBeVisible()
  await scan(page, 'create wizard preview')
  await page.keyboard.press('Escape')
  await page.locator('.ws-row').first().click()
  await page.locator('.wd-rail').getByRole('button', { name: '移除工作区…' }).click()
  await expect(page.locator('.rm-table')).toBeVisible()
  await scan(page, 'remove dialog')
  await page.keyboard.press('Escape')
  await page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' }).click()
  await expect(page.locator('.attach-preview')).toContainText('创建 Orca 项目')
  await scan(page, 'attach dialog')
  await page.keyboard.press('Escape')
})

test('disconnected state and light theme pass automated accessibility checks', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await mock!.control({ action: 'outage', value: true })
  await expect(page.locator('.off-title')).toBeVisible()
  await scan(page, 'disconnected')
  await mock!.control({ action: 'outage', value: false })
  await expect(page.locator('.ov-title')).toBeVisible()
  await page.keyboard.press('Meta+Comma')
  await page.getByRole('radio', { name: /浅色/ }).click()
  await expect(page.locator('html')).toHaveClass(/theme-light/)
  await scan(page, 'settings light')
})

test('light theme diff gutters pass contrast checks across split unified and modes', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.keyboard.press('Meta+Comma')
  await page.locator('.set-title').waitFor()
  await page.getByRole('radio', { name: /浅色/ }).click()
  await expect(page.locator('html')).toHaveClass(/theme-light/)
  await page.locator('.ws-row').nth(1).click()
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await page.getByRole('tab', { name: /改动/ }).click()
  await expect(page.locator('.wd-changes-tab .code-row').first()).toBeVisible()
  if ((await page.locator('.code-row.unified').count()) > 0) {
    await page.getByRole('button', { name: '统一视图' }).click()
    await expect(page.locator('.code-row.unified')).toHaveCount(0)
  }
  const splitGutters = await page.evaluate(() => {
    const bg = (selector: string) => {
      const element = document.querySelector(selector)
      return element ? getComputedStyle(element).backgroundColor : null
    }
    const lns = [...document.querySelectorAll('.wd-changes-tab .side .ln')].map((element) => getComputedStyle(element).backgroundColor)
    return { context: bg('.side.context .ln'), del: bg('.side.del .ln'), add: bg('.side.add .ln'), hunk: bg('.hunk-row'), omit: bg('.collapse-row'), lns }
  })
  expect(splitGutters.context).toBe('rgb(238, 242, 236)')
  expect(splitGutters.del).toBe('rgba(180, 50, 58, 0.12)')
  expect(splitGutters.add).toBe('rgba(38, 132, 82, 0.14)')
  expect(splitGutters.hunk).toBe('rgb(240, 243, 238)')
  expect(splitGutters.omit).toBe('rgb(244, 246, 242)')
  expect(splitGutters.lns.some((value) => /^rgb\(12, 16, 14\)$|^rgb\(16, 35, 26\)$|^rgb\(34, 20, 22\)$/.test(value))).toBe(false)
  await scan(page, 'light diff split')

  await page.getByRole('button', { name: '并排视图' }).click()
  await expect(page.locator('.code-row.unified').first()).toBeVisible()
  await scan(page, 'light diff unified nuxt')

  await page.locator('.ws-row').first().click()
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await page.getByRole('tab', { name: /改动/ }).click()
  await expect(page.locator('.wd-changes-tab .code-row').first()).toBeVisible()
  if ((await page.locator('.code-row.unified').count()) === 0) {
    await page.getByRole('button', { name: '并排视图' }).click()
    await expect(page.locator('.code-row.unified').first()).toBeVisible()
  }
  await page.locator('.tree-file').filter({ hasText: '.env.example' }).click()
  await expect(page.locator('.df-path')).toContainText('.env.example')
  await expect(page.locator('.wd-changes-tab .unified-row.side.context .old-ln').first()).toBeVisible()
  const unifiedGutters = await page.evaluate(() => {
    const rows = [...document.querySelectorAll('.unified-row')]
    const rowBg = (rowClass: string, lnClass: string) => {
      const row = rows.find((element) => element.classList.contains(rowClass))
      const ln = row?.querySelector(`.${lnClass}`)
      return ln ? getComputedStyle(ln).backgroundColor : null
    }
    const lns = [...document.querySelectorAll('.unified-row .ln')].map((element) => getComputedStyle(element).backgroundColor)
    return {
      contextOld: rowBg('context', 'old-ln'),
      contextNew: rowBg('context', 'new-ln'),
      addOld: rowBg('add', 'old-ln'),
      addNew: rowBg('add', 'new-ln'),
      lns
    }
  })
  expect(unifiedGutters.contextOld).toBe('rgb(238, 242, 236)')
  expect(unifiedGutters.contextNew).toBe('rgb(238, 242, 236)')
  expect(unifiedGutters.addOld).toBe('rgba(38, 132, 82, 0.14)')
  expect(unifiedGutters.addNew).toBe('rgba(38, 132, 82, 0.14)')
  expect(unifiedGutters.lns.some((value) => /^rgb\(12, 16, 14\)$|^rgb\(16, 35, 26\)$|^rgb\(34, 20, 22\)$/.test(value))).toBe(false)
  await scan(page, 'light diff unified env')

  await page.getByRole('radio', { name: /基准/ }).click()
  await expect(page.locator('.wd-changes-tab .unified-row.side.context .old-ln').first()).toBeVisible()
  await scan(page, 'light diff unified base')
  await page.getByRole('radio', { name: /已暂存/ }).click()
  await expect(page.locator('.diff-state')).toBeVisible()
  await expect(page.locator('.wd-changes-tab .side .ln')).toHaveCount(0)
  await scan(page, 'light diff staged empty')
  await page.getByRole('radio', { name: /未暂存/ }).click()
  await expect(page.locator('.wd-changes-tab .code-row').first()).toBeVisible()
})
