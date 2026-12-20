import { expect, test, type Page } from '@playwright/test'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function openPalette(page: Page): Promise<void> {
  await page.keyboard.press('Meta+k')
  await expect(page.locator('.palette')).toBeVisible()
  await expect(page.locator('.pal-search-input')).toBeFocused()
}

test('opens palette with context groups, filters in Chinese and English, executes and records recents', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await openPalette(page)
  await expect(page.locator('.pal-group')).toHaveCount(3)
  await expect(page.locator('.pal-group-head').nth(0)).toContainText('工作区')
  await expect(page.locator('.pal-group-head').nth(0)).toContainText('3 个')
  await expect(page.locator('.pal-group-head').nth(1)).toContainText('当前工作区')
  await expect(page.locator('.pal-group-head').nth(2)).toContainText('全局')
  await expect(page.locator('.pal-row.ws')).toHaveCount(3)
  await expect(page.locator('.pal-row').filter({ hasText: '升级云端浏览器功能' })).toContainText('2 个文件改动')
  await expect(page.locator('.pal-row').filter({ hasText: '修复功能标签非引导作用的问题' })).toContainText('干净')
  await page.keyboard.type('设置')
  await expect(page.locator('.pal-row')).toHaveCount(1)
  await expect(page.locator('.pal-row')).toContainText('设置与外观')
  await page.keyboard.press('Enter')
  await expect(page.locator('.palette')).toHaveCount(0)
  await expect(page.locator('.set-title')).toHaveText('外观')
  const prefs = await page.evaluate(() => window.grazing.getPrefs())
  expect(prefs.recentCommands[0]).toBe('cmd.settings')

  await openPalette(page)
  await page.keyboard.type('appearance')
  await expect(page.locator('.pal-row')).toHaveCount(1)
  await expect(page.locator('.pal-row')).toContainText('最近')
  await page.keyboard.press('Escape')
  await expect(page.locator('.palette')).toHaveCount(0)

  await openPalette(page)
  await page.keyboard.type('replace-nothing-matches')
  await expect(page.locator('.pal-empty')).toContainText('没有匹配的工作区、文件或命令')
  await page.locator('.pal-empty').getByRole('button', { name: '清除搜索' }).click()
  await expect(page.locator('.pal-group')).toHaveCount(3)
  await expect(page.locator('.pal-search-input')).toHaveValue('')
})

test('supports keyboard navigation, ⌘1–9 quick switch, recent boost and disabled reasons', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await page.keyboard.press('Meta+Digit2')
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await openPalette(page)
  await page.keyboard.type('移除工作区')
  await expect(page.locator('.pal-row')).toContainText('移除工作区…')
  await page.keyboard.press('Escape')
  await page.keyboard.press('Meta+Digit1')
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')

  await mock!.control({ action: 'set', key: 'orcaUnavailable', value: true })
  await page.locator('.crumbs .crumb').first().click()
  await openPalette(page)
  await page.keyboard.type('attach')
  const attachRow = page.locator('.pal-row').filter({ hasText: '附加到 Orca…' })
  await expect(attachRow).toContainText('Orca 不可用')
  await page.keyboard.press('Enter')
  await expect(page.locator('.palette')).toBeVisible()
  await expect(page.locator('.pal-foot')).toContainText('Orca 不可用')
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('Enter')
  await expect(page.locator('.attach-sheet')).toHaveCount(0)
  await page.keyboard.press('Escape')

  await openPalette(page)
  await page.keyboard.type('刷新快照')
  await page.keyboard.press('Enter')
  await expect(page.locator('.palette')).toHaveCount(0)
  await expect(page.locator('.toast').filter({ hasText: '快照已刷新' })).toBeVisible()
  await openPalette(page)
  await page.keyboard.type('刷新快照')
  await expect(page.locator('.pal-row')).toContainText('最近')
  await page.keyboard.press('Escape')
  await mock!.control({ action: 'set', key: 'orcaUnavailable', value: false })
})

test('restores focus to the trigger, dispatches menu actions and handles empty IME composition', async () => {
  launched = await launchApp()
  const { page, app } = launched
  await waitForOverview(page)
  const trigger = page.locator('.cmd-center')
  await trigger.click()
  await expect(page.locator('.pal-search-input')).toBeFocused()
  await page.keyboard.press('Escape')
  await expect(page.locator('.palette')).toHaveCount(0)
  await expect(trigger).toBeFocused()

  await app.evaluate(({ Menu }) => {
    const items = Menu.getApplicationMenu()?.items ?? []
    for (const item of items) {
      const target = item.submenu?.items.find((entry) => entry.label.includes('命令面板'))
      if (target?.click) target.click()
    }
  })
  await expect(page.locator('.palette')).toBeVisible()
  await page.keyboard.press('Meta+k')
  await expect(page.locator('.palette')).toHaveCount(0)

  const cdp = await page.context().newCDPSession(page)
  await openPalette(page)
  await cdp.send('Input.imeSetComposition', { text: 'shengji', selectionStart: 6, selectionEnd: 6 })
  await expect(page.locator('.pal-search-input')).toHaveValue('shengji')
  await expect(page.locator('.pal-empty')).toBeVisible()
  await page.keyboard.press('Enter')
  await expect(page.locator('.palette')).toBeVisible()
  await cdp.send('Input.insertText', { text: '升级' })
  await expect(page.locator('.pal-search-input')).toHaveValue('升级')
  await expect(page.locator('.pal-row.ws')).toHaveCount(1)
  await expect(page.locator('.pal-row.ws')).toContainText('升级云端浏览器功能')
  await page.keyboard.press('Enter')
  await expect(page.locator('.palette')).toHaveCount(0)
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await cdp.detach()
})

test('handles global shortcuts, input guards, shortcut help and slash focus', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.keyboard.press('?')
  const help = page.getByRole('dialog', { name: '键盘快捷键' })
  await expect(help).toBeVisible()
  await expect(help.locator('.sc-group-title')).toHaveCount(4)
  await expect(help).toContainText('打开 / 关闭命令面板')
  await expect(help).toContainText('下一处改动')
  await page.keyboard.press('Escape')
  await expect(help).toHaveCount(0)

  await page.locator('.side-search input').focus()
  await page.keyboard.type('?')
  await expect(page.locator('.side-search input')).toHaveValue('?')
  await expect(page.locator('.shortcut-dialog')).toHaveCount(0)
  await page.locator('.side-search input').fill('')

  await page.locator('.cmd-center').focus()
  await page.keyboard.press('Meta+n')
  await expect(page.locator('.create-sheet')).toBeVisible()
  await expect(page.locator('.create-title')).toHaveText('项目')
  await page.keyboard.press('Escape')
  await expect(page.locator('.create-sheet')).toHaveCount(0)

  await page.keyboard.press('/')
  await expect(page.locator('.side-search input')).toBeFocused()
  await page.keyboard.press('Escape')
  await page.keyboard.press('Meta+Backslash')
  await expect(page.locator('.sidebar')).toHaveCount(0)
  await page.keyboard.press('Meta+Backslash')
  await expect(page.locator('.sidebar')).toBeVisible()
  await page.keyboard.press('Meta+Comma')
  await expect(page.locator('.set-title')).toHaveText('外观')
  await page.keyboard.press('Meta+Backslash')
  await expect(page.locator('.sidebar')).toHaveCount(0)
  await page.keyboard.press('Meta+Digit3')
  await expect(page.locator('.wd-title')).toHaveText('修复功能标签非引导作用的问题')
  await settle(page, 100)
})
