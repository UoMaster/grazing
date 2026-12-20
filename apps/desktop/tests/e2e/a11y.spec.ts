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
