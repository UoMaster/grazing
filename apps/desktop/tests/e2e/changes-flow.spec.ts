import { expect, test, type Page } from '@playwright/test'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function openFirstWorkspace(page: Page): Promise<void> {
  await waitForOverview(page)
  await page.locator('.ws-row').first().click()
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
}

test('opens changes inside the workspace detail tabs and preserves the shell across tabs', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFirstWorkspace(page)
  await expect(page.locator('.sidebar')).toBeVisible()
  await expect(page.locator('.tabs-list .tab')).toHaveCount(3)

  await page.getByRole('tab', { name: /改动/ }).click()
  await expect(page.locator('.wd-changes-tab')).toBeVisible()
  await expect(page.locator('.wd-changes-tab .diff-view.embedded')).toBeVisible()
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await expect(page.locator('.tabs-list .tab[data-state="active"]')).toContainText('改动')
  await expect(page.locator('.sidebar')).toBeVisible()
  await expect(page.locator('.crumbs')).toContainText('mindengine')
  await expect(page.locator('.crumbs')).toContainText('升级云端浏览器功能')
  await expect(page.locator('.wd-head')).toBeVisible()
  await expect(page.locator('.modebar')).toBeVisible()
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
  await expect(page.locator('.df-head')).toBeVisible()
  await page.screenshot({ path: 'test-results/changes-tab-embedded.png' })

  await page.getByRole('tab', { name: '活动' }).click()
  await expect(page.locator('.wd-changes-tab')).toBeHidden()
  await expect(page.locator('.activity-panel')).toBeVisible()
  await expect(page.locator('.wd-title')).toBeVisible()

  await page.getByRole('tab', { name: '概览' }).click()
  await expect(page.locator('.wd-body')).toBeVisible()
  await page.locator('.chg-row').nth(1).click()
  await expect(page.locator('.wd-changes-tab')).toBeVisible()
  await expect(page.locator('.df-path')).toContainText('.env.example')
  await expect(page.locator('.tabs-list .tab[data-state="active"]')).toContainText('改动')

  await page.keyboard.press('Escape')
  await expect(page.locator('.wd-body')).toBeVisible()
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await expect(page.locator('.tabs-list .tab[data-state="active"]')).toHaveText('概览')
  await expect(page.locator('.diff-view')).toHaveCount(0)
  await settle(page, 100)
})

test('keeps full-screen focus reading as a secondary action with focus restore and state preservation', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFirstWorkspace(page)
  await page.getByRole('tab', { name: /改动/ }).click()
  await page.locator('.tree-file').filter({ hasText: '.env.example' }).click()
  await expect(page.locator('.df-path')).toContainText('.env.example')

  const focusButton = page.getByRole('button', { name: '专注阅读' })
  await expect(focusButton).toBeVisible()
  await expect(focusButton).toHaveAttribute('title', /全屏专注阅读当前改动/)
  await page.screenshot({ path: 'test-results/changes-tab-before-focus.png' })
  await focusButton.click()
  await expect(page.locator('.diff-view')).toBeVisible()
  await expect(page.locator('.diff-view.embedded')).toHaveCount(0)
  await expect(page.locator('.wd-title')).toHaveCount(0)
  await expect(page.locator('.sidebar')).toHaveCount(0)
  await expect(page.locator('.crumb.here')).toHaveText('专注阅读')
  await expect(page.locator('.df-path')).toContainText('.env.example')
  await expect(page.getByRole('button', { name: '退出专注' })).toBeVisible()
  await page.screenshot({ path: 'test-results/diff-focus-mode.png' })

  await page.keyboard.press('Escape')
  await expect(page.locator('.wd-changes-tab')).toBeVisible()
  await expect(page.locator('.diff-view.embedded')).toBeVisible()
  await expect(page.locator('.sidebar')).toBeVisible()
  await expect(page.locator('.tabs-list .tab[data-state="active"]')).toContainText('改动')
  await expect(page.locator('.df-path')).toContainText('.env.example')
  await expect(page.getByRole('button', { name: '专注阅读' })).toBeFocused()
  await page.screenshot({ path: 'test-results/changes-tab-after-focus-return.png' })

  await page.keyboard.press('Shift+Meta+D')
  await expect(page.locator('.diff-view.embedded')).toHaveCount(0)
  await expect(page.locator('.wd-title')).toHaveCount(0)
  await expect(page.locator('.df-path')).toContainText('.env.example')
  await page.getByRole('button', { name: '退出专注' }).click()
  await expect(page.locator('.diff-view.embedded')).toBeVisible()
  await expect(page.getByRole('button', { name: '专注阅读' })).toBeFocused()
  await expect(page.locator('.df-path')).toContainText('.env.example')
})

test('routes shortcuts, command palette and overview entries to the changes tab by default', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.keyboard.press('Meta+D')
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await expect(page.locator('.wd-changes-tab')).toBeVisible()
  await expect(page.locator('.diff-view.embedded')).toBeVisible()
  await expect(page.locator('.sidebar')).toBeVisible()

  await page.keyboard.press('Shift+Meta+D')
  await expect(page.locator('.diff-view.embedded')).toHaveCount(0)
  await expect(page.locator('.crumb.here')).toHaveText('专注阅读')
  await page.keyboard.press('Escape')
  await expect(page.locator('.diff-view.embedded')).toBeVisible()

  await page.keyboard.press('Meta+k')
  await expect(page.locator('.palette')).toBeVisible()
  await page.keyboard.type('专注阅读')
  await expect(page.locator('.pal-row')).toContainText('专注阅读改动')
  await page.keyboard.press('Enter')
  await expect(page.locator('.diff-view.embedded')).toHaveCount(0)
  await expect(page.locator('.wd-title')).toHaveCount(0)
  await page.getByRole('button', { name: '退出专注' }).click()
  await expect(page.locator('.wd-changes-tab')).toBeVisible()

  await page.getByRole('tab', { name: '概览' }).click()
  await page.keyboard.press('Meta+k')
  await expect(page.locator('.palette')).toBeVisible()
  await page.keyboard.type('打开改动')
  const openRow = page.locator('.pal-row').filter({ hasText: '打开改动' }).first()
  await expect(openRow).toContainText('打开改动')
  await page.keyboard.press('Enter')
  await expect(page.locator('.wd-changes-tab')).toBeVisible()
  await expect(page.locator('.diff-view.embedded')).toBeVisible()
  await expect(page.locator('.sidebar')).toBeVisible()

  await page.locator('.crumbs .crumb').first().click()
  await expect(page.locator('.ov-title')).toBeVisible()
  await page.locator('.group-row').nth(1).click()
  await page.locator('.insp-file-btn').first().click()
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await expect(page.locator('.wd-changes-tab')).toBeVisible()
  await expect(page.locator('.df-path')).toContainText('nuxt.config.ts')
  await expect(page.locator('.sidebar')).toBeVisible()

  await page.keyboard.press('?')
  const help = page.getByRole('dialog', { name: '键盘快捷键' })
  await expect(help).toBeVisible()
  await expect(help).toContainText('专注阅读')
  await expect(help).toContainText('⇧⌘D')
  await page.keyboard.press('Escape')
  await settle(page, 100)
})
