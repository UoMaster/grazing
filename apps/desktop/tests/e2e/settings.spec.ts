import { expect, test } from '@playwright/test'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function openSettings(page: typeof launched.page): Promise<void> {
  await waitForOverview(page)
  await page.keyboard.press('Meta+Comma')
  await expect(page.locator('.set-title')).toHaveText('外观')
}

test('switches theme, reduce motion and restore prefs immediately and persists them', async () => {
  launched = await launchApp()
  const { page } = launched
  await openSettings(page)
  await expect(page.locator('.theme-card')).toHaveCount(3)
  await expect(page.getByRole('radio', { name: /深色/ })).toHaveAttribute('data-state', 'checked')
  await expect(page.locator('.save-state')).toContainText('更改已自动保存')
  await page.getByRole('radio', { name: /浅色/ }).click()
  await expect(page.locator('html')).toHaveClass(/theme-light/)
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light')
  await expect(page.locator('.set-side .meta').first()).toContainText('浅色')
  let prefs = await page.evaluate(() => window.grazing.getPrefs())
  expect(prefs.theme).toBe('light')
  await page.getByRole('radio', { name: /深色/ }).click()
  await expect(page.locator('html')).not.toHaveClass(/theme-light/)
  await page.getByRole('radio', { name: /跟随系统/ }).click()
  const systemDark = await page.evaluate(() => matchMedia('(prefers-color-scheme: dark)').matches)
  await expect(page.locator('html')).toHaveAttribute('data-theme', systemDark ? 'dark' : 'light')
  prefs = await page.evaluate(() => window.grazing.getPrefs())
  expect(prefs.theme).toBe('system')

  const systemReduce = await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches)
  const reduceSwitch = page.getByRole('switch', { name: '遵循系统「减弱动态效果」' })
  await expect(reduceSwitch).toHaveAttribute('aria-checked', 'true')
  await expect(page.locator('html')).toHaveAttribute('data-reduce-motion', 'true')
  await reduceSwitch.click()
  await expect(reduceSwitch).toHaveAttribute('aria-checked', 'false')
  await expect(page.locator('html')).toHaveAttribute('data-reduce-motion', systemReduce ? 'true' : 'false')
  await reduceSwitch.click()
  await expect(page.locator('html')).toHaveAttribute('data-reduce-motion', 'true')

  const restoreSwitch = page.getByRole('switch', { name: '启动时恢复上次的窗口与工作区' })
  await expect(restoreSwitch).toHaveAttribute('aria-checked', 'true')
  await restoreSwitch.click()
  await expect(restoreSwitch).toHaveAttribute('aria-checked', 'false')
  prefs = await page.evaluate(() => window.grazing.getPrefs())
  expect(prefs.restoreWindow).toBe(false)
  await page.getByRole('radio', { name: /深色/ }).click()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
})

test('saves language to Core, updates locale and menu, and rolls back on failure with retry', async () => {
  launched = await launchApp()
  const { page, app, mock } = launched
  await openSettings(page)
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN')
  await page.locator('#settings-language-select').click()
  await page.getByRole('option', { name: 'English' }).click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  await expect(page.locator('.set-title')).toHaveText('Appearance')
  await expect(page.locator('.save-state')).toContainText('Changes saved automatically')
  const menuLabels = await app.evaluate(({ Menu }) => Menu.getApplicationMenu()?.items.map((item) => item.label) ?? [])
  expect(menuLabels).toContain('File')
  expect(menuLabels).toContain('Workspace')
  const putRequest = (await mock!.requests()).find((entry) => entry.method === 'PUT' && entry.path === '/api/settings')
  expect(putRequest?.body).toEqual({ language: 'en' })

  await mock!.control({ action: 'set', key: 'settingsFail', value: true })
  await page.locator('#settings-language-select').click()
  await page.getByRole('option', { name: '简体中文' }).click()
  await expect(page.locator('.lang-error')).toContainText('settings_write_failed')
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  await expect(page.locator('.save-state')).toContainText('Save failed')
  await mock!.control({ action: 'set', key: 'settingsFail', value: false })
  await page.locator('.lang-error').getByRole('button', { name: 'Retry' }).click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN')
  await expect(page.locator('.lang-error')).toHaveCount(0)
  await expect(page.locator('.set-title')).toHaveText('外观')
  const menuLabelsZh = await app.evaluate(({ Menu }) => Menu.getApplicationMenu()?.items.map((item) => item.label) ?? [])
  expect(menuLabelsZh).toContain('文件')
})

test('resets sidebar width, supports quit dialog cancel, agents refresh, shortcuts help and about', async () => {
  launched = await launchApp()
  const { page, app, mock } = launched
  await openSettings(page)
  const resize = page.locator('.sidebar-resize')
  await resize.focus()
  await page.keyboard.press('ArrowRight')
  await expect.poll(async () => (await page.evaluate(() => window.grazing.getPrefs())).sidebarWidth).toBe(256)
  await page.getByRole('button', { name: '通用', exact: true }).click()
  await expect(page.locator('.set-title')).toHaveText('通用')
  await page.getByRole('button', { name: '重置为默认宽度' }).click()
  await expect.poll(async () => (await page.evaluate(() => window.grazing.getPrefs())).sidebarWidth).toBe(248)
  await expect(page.locator('.toast').filter({ hasText: '侧栏宽度已重置' })).toBeVisible()
  await page.getByRole('button', { name: '退出并停止 Core…' }).click()
  const quitDialog = page.getByRole('dialog', { name: '退出并停止 Core？' })
  await expect(quitDialog).toBeVisible()
  await expect(quitDialog.getByRole('button', { name: '取消' })).toBeFocused()
  await quitDialog.getByRole('button', { name: '取消' }).click()
  await expect(quitDialog).toHaveCount(0)

  await page.getByRole('button', { name: '代理工具', exact: true }).click()
  await expect(page.locator('.set-title')).toHaveText('代理工具')
  await expect(page.locator('.set-group')).toContainText('Orca')
  await expect(page.locator('.set-group')).toContainText('可用')
  await mock!.control({ action: 'set', key: 'orcaUnavailable', value: true })
  await page.getByRole('button', { name: '刷新' }).click()
  await expect(page.locator('.set-group')).toContainText('不可用')
  await mock!.control({ action: 'set', key: 'orcaUnavailable', value: false })

  await page.getByRole('button', { name: '键盘快捷键', exact: true }).click()
  await expect(page.locator('.set-title')).toHaveText('键盘快捷键')
  await expect(page.locator('.shortcut-row').first()).toBeVisible()
  await page.getByRole('button', { name: '打开快捷键帮助' }).click()
  const help = page.getByRole('dialog', { name: '键盘快捷键' })
  await expect(help).toBeVisible()
  await expect(help.locator('.sc-row').first()).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(help).toHaveCount(0)

  await page.getByRole('button', { name: '关于', exact: true }).click()
  await expect(page.locator('.set-title')).toHaveText('关于')
  await expect(page.locator('.set-controls')).toContainText('Grazing Desktop')
  await expect(page.locator('.set-controls')).toContainText('0.11.1')
  await expect(page.locator('.set-controls')).toContainText('1.0.0')
  await expect(page.locator('.set-controls')).toContainText('MIT')
  await expect(page.locator('.set-controls')).toContainText('不自动启动代理')
  const menuAccelerators = await app.evaluate(({ Menu }) => {
    const items = Menu.getApplicationMenu()?.items ?? []
    const view = items.find((item) => item.label === '显示')
    const palette = view?.submenu?.items.find((item) => item.label.includes('命令面板'))
    return { accelerator: palette?.accelerator ?? '', label: palette?.label ?? '' }
  })
  expect(menuAccelerators.label).toContain('命令面板')
  expect(menuAccelerators.accelerator).toBe('Command+K')
})

test('keeps settings and shortcut help available while disconnected and disables language saving', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await openSettings(page)
  await mock!.control({ action: 'outage', value: true })
  await expect(page.locator('.off-title')).toHaveCount(0)
  await expect(page.locator('.set-title')).toHaveText('外观')
  await expect(page.locator('#settings-language-select')).toBeDisabled()
  await expect(page.locator('.set-controls')).toContainText('Core 未连接，无法保存语言设置')
  await page.getByRole('radio', { name: /浅色/ }).click()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light')
  await page.keyboard.press('?').catch(() => undefined)
  await expect(page.locator('.set-title')).toHaveText('外观')
  await mock!.control({ action: 'outage', value: false })
})

test('restores theme, language, collapsed sidebar and last workspace after relaunch', async () => {
  launched = await launchApp()
  const { page, app, mock, userDataDir } = launched
  await openSettings(page)
  await page.getByRole('radio', { name: /浅色/ }).click()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light')
  await page.locator('#settings-language-select').click()
  await page.getByRole('option', { name: 'English' }).click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  await page.locator('.ws-row').nth(1).click()
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await expect(page.locator('.tabs-list .tab').first()).toHaveText('Overview')
  await page.keyboard.press('Meta+Backslash')
  await expect(page.locator('.sidebar')).toHaveCount(0)
  await settle(page, 700)
  await app.close()
  const prefsPath = join(userDataDir, 'preferences.json')
  const saved = JSON.parse(readFileSync(prefsPath, 'utf8'))
  expect(saved.theme).toBe('light')
  expect(saved.lastLanguage).toBe('en')
  expect(saved.sidebarCollapsed).toBe(true)
  expect(saved.lastView).toMatchObject({ kind: 'workspace', workspaceId: '143d44c22c2d' })
  expect(saved.windowBounds).not.toBeNull()
  const registrationPath = mock!.registrationPath
  mock!.raw.writeRegistration(registrationPath)
  launched = await launchApp({ registrationPath, userDataDir })
  const { page: page2 } = launched
  await expect(page2.locator('.wd-title')).toHaveText('探索前台创建技能')
  await expect(page2.locator('.tabs-list .tab').first()).toHaveText('Overview')
  await expect(page2.locator('html')).toHaveAttribute('data-theme', 'light')
  await expect(page2.locator('html')).toHaveAttribute('lang', 'en')
  await expect(page2.locator('.sidebar')).toHaveCount(0)
})
