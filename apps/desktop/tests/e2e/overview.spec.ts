import { expect, test } from '@playwright/test'
import { launchApp, openWorkspace, settle, waitForOverview, type LaunchedApp } from './helpers'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

test('renders the overview with real fixture metrics, table and inspector', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await expect(page.locator('.ov-title')).toHaveText('总览')
  const metrics = await page.locator('.metric').allInnerTexts()
  expect(metrics.map((text) => text.replace(/\n/g, ' '))).toEqual([
    '工作区 3',
    '项目 8',
    '改动文件 4',
    '落后基准 218',
    '未推送 0',
    '冲突 0',
    '磁盘占用 8.9 GB'
  ])
  await expect(page.locator('.t-row')).toHaveCount(8)
  await expect(page.locator('.group-row')).toHaveCount(3)
  await expect(page.locator('.ws-row')).toHaveCount(3)
  await expect(page.locator('.insp-title')).toHaveText('升级云端浏览器功能')
  await expect(page.locator('.insp-ref')).toHaveText('mindengine/feat-cloud-browser-upgrade')
  await expect(page.locator('.insp-status')).toContainText('2 个文件改动')
  await expect(page.locator('.insp-status')).toContainText('未推送 0')
  await expect(page.locator('.insp-status')).toContainText('冲突 0')
  await expect(page.locator('.insp-file-btn')).toHaveCount(2)
  await expect(page.locator('.insp-file-btn').first()).toContainText('src/config/base/appConfig.ts')
  await expect(page.locator('.commit-item').first()).toContainText('feat(cloud-browser)')
  await expect(page.locator('.core-state')).toContainText('Core v0.11.1 已连接')
  await expect(page.locator('.usage-line').first()).toContainText('8.9 GB')
  await expect(page.locator('.ov-sub')).toContainText('3 个工作区 · 8 个项目')
  await expect(page.locator('.table-foot')).toContainText('只读 · 来自 Core 0.11.1')
})

test('filters and sorts workspaces while keeping the inspector in sync', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.getByRole('button', { name: /有改动/ }).click()
  await expect(page.locator('.group-row')).toHaveCount(2)
  await expect(page.locator('.t-row')).toHaveCount(6)
  await page.getByRole('button', { name: /干净/ }).click()
  await expect(page.locator('.group-row')).toHaveCount(1)
  await expect(page.locator('.t-row')).toHaveCount(2)
  await expect(page.locator('.insp-title')).toHaveText('修复功能标签非引导作用的问题')
  await page.locator('.ov-tools .seg-item').filter({ hasText: '全部' }).click()
  await expect(page.locator('.insp-title')).toHaveText('修复功能标签非引导作用的问题')
  await page.locator('.sort-btn').click()
  await page.getByRole('menuitem', { name: '落后提交' }).click()
  await expect(page.locator('.group-intent').first()).toHaveText('升级云端浏览器功能')
  await page.locator('.group-row').first().click()
  await expect(page.locator('.insp-title')).toHaveText('升级云端浏览器功能')
  await page.locator('.t-head button').filter({ hasText: '改动' }).click()
  await expect(page.locator('.group-intent').first()).toHaveText('升级云端浏览器功能')
  await page.locator('.sort-btn').click()
  await page.getByRole('menuitem', { name: '最近更新' }).click()
  await expect(page.locator('.group-row').first()).toContainText('修复功能标签非引导作用的问题')
  await page.locator('.ov-tools .seg-item').filter({ hasText: '全部' }).click()
  await expect(page.locator('.group-row')).toHaveCount(3)
})

test('selects workspaces from table rows and opens details and diff from the inspector', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.locator('.group-row').nth(1).click()
  await expect(page.locator('.insp-title')).toHaveText('探索前台创建技能')
  await expect(page.locator('.insp-file-btn').first()).toContainText('nuxt.config.ts')
  await page.locator('.insp-file-btn').first().click()
  await expect(page.locator('.modebar')).toBeVisible()
  await expect(page.locator('.df-path')).toContainText('nuxt.config.ts')
  await page.keyboard.press('Escape')
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await page.locator('.crumbs .crumb').first().click()
  await page.locator('.group-row').nth(1).click()
  await page.getByRole('button', { name: /查看工作区详情/ }).click()
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await expect(page.locator('.pt-row')).toHaveCount(3)
  await openWorkspace(page, 0)
  await expect(page.locator('.pt-row')).toHaveCount(3)
})

test('filters the sidebar with keyboard and clears empty results', async () => {
  launched = await launchApp()
  const { page } = launched
  await waitForOverview(page)
  await page.keyboard.press('/')
  const filter = page.locator('.side-search input')
  await expect(filter).toBeFocused()
  await filter.fill('zhilin')
  await expect(page.locator('.ws-row')).toHaveCount(3)
  await filter.fill('frontend')
  await expect(page.locator('.ws-row')).toHaveCount(1)
  await expect(page.locator('.ws-row')).toContainText('探索前台创建技能')
  await filter.fill('does-not-exist')
  await expect(page.locator('.side-empty')).toContainText('没有匹配的工作区')
  await page.locator('.side-empty').getByRole('button', { name: '清除筛选' }).click()
  await expect(page.locator('.ws-row')).toHaveCount(3)
})

test('copies workspace path and exposes row roving keyboard navigation', async () => {
  launched = await launchApp()
  const { page, app } = launched
  await waitForOverview(page)
  await page.locator('.group-row').first().focus()
  await page.keyboard.press('ArrowDown')
  await expect(page.locator('.t-head')).not.toBeFocused()
  const focusedText = await page.evaluate(() => document.activeElement?.textContent ?? '')
  expect(focusedText).toContain('process')
  await page.keyboard.press('Enter')
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await page.getByRole('button', { name: '复制工作区路径' }).first().click()
  await settle(page, 250)
  const clipboard = await app.evaluate(({ clipboard }) => clipboard.readText())
  expect(clipboard).toBe('/Users/wuhongbin/.grazing/workspace/mindengine/feat-cloud-browser-upgrade')
  await expect(page.locator('.toast')).toContainText('已复制')
})

test('shows partial status errors, retries, and warns on snapshot warnings', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await mock!.control({ action: 'set', key: 'statusErrorId', value: '143d44c22c2d' })
  await mock!.control({ action: 'set', key: 'warnings', value: ['disk nearly full'] })
  await page.getByRole('button', { name: '刷新' }).click()
  await expect(page.locator('.group-error-row')).toHaveCount(1)
  await expect(page.locator('.group-error-row')).toContainText('无法读取该工作区的状态')
  await expect(page.locator('.metric').nth(2)).toContainText('—')
  await expect(page.locator('.ov-warnings')).toContainText('1 条快照警告')
  await expect(page.locator('.ov-warnings')).toContainText('disk nearly full')
  await mock!.control({ action: 'set', key: 'statusErrorId', value: null })
  await page.locator('.group-error-row').getByRole('button', { name: '重试' }).click()
  await expect(page.locator('.group-error-row')).toHaveCount(0)
  await expect(page.locator('.metric').nth(2)).toContainText('4')
})

test('shows empty state when the snapshot has no workspaces', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await mock!.control({ action: 'set', key: 'snapshotEmpty', value: true })
  await page.getByRole('button', { name: '刷新' }).click()
  await expect(page.locator('.empty-state')).toContainText('还没有工作区')
  await expect(page.locator('.empty-state').getByRole('button', { name: '新建工作区' })).toBeVisible()
  await mock!.control({ action: 'set', key: 'snapshotEmpty', value: false })
  await page.getByRole('button', { name: '刷新' }).click()
  await expect(page.locator('.t-row')).toHaveCount(8)
})
