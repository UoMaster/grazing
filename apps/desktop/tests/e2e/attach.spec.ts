import { expect, test, type Page } from '@playwright/test'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function openDetail(page: Page): Promise<void> {
  await waitForOverview(page)
  await page.locator('.ws-row').first().click()
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
}

async function openAttach(page: Page): Promise<void> {
  await page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' }).click()
  await expect(page.locator('.attach-sheet')).toBeVisible()
  await expect(page.locator('.attach-preview')).not.toContainText('正在生成预览')
}

test('attaches to Orca with preview refresh, copy path and open actions', async () => {
  launched = await launchApp()
  const { page, app, mock } = launched
  await openDetail(page)
  await page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' }).click()
  await expect(page.locator('.attach-sheet')).toBeVisible()
  await expect(page.locator('#attach-name')).toBeFocused()
  await expect(page.locator('#attach-name')).toHaveValue('升级云端浏览器功能')
  await expect(page.locator('.attach-preview')).toContainText('创建 Orca 项目')
  await expect(page.locator('.attach-tool').filter({ hasText: '可用' })).toContainText('Orca')
  await expect(page.locator('.attach-body')).toContainText('不会自动启动代理、终端或编辑器')
  await page.locator('#attach-name').fill('   ')
  await expect(page.locator('#attach-name-help .field-error')).toContainText('名称不能为空')
  await expect(page.locator('.dialog-foot').getByRole('button', { name: '附加到 Orca', exact: true })).toBeDisabled()
  await page.locator('#attach-name').fill('Orca Demo')
  await expect(page.locator('.attach-preview')).toContainText('创建 Orca 项目')
  await expect(page.locator('.dialog-foot').getByRole('button', { name: '附加到 Orca', exact: true })).toBeEnabled()
  await page.locator('.dialog-foot').getByRole('button', { name: '附加到 Orca', exact: true }).click()
  const toast = page.getByTestId('toast-attach-success')
  await expect(toast).toContainText('已附加到 Orca')
  await expect(page.locator('.attach-sheet')).toHaveCount(0)
  await toast.getByRole('button', { name: '复制路径' }).click()
  await settle(page, 200)
  expect(await app.evaluate(({ clipboard }) => clipboard.readText())).toBe('/Users/wuhongbin/.grazing/workspace/mindengine/feat-cloud-browser-upgrade')
  const requests = await mock!.requests()
  const previewRequest = requests.filter((entry) => entry.path === '/api/agent-tools/preview').at(-1)
  expect(previewRequest?.body).toEqual({ tool: 'orca', path: '/Users/wuhongbin/.grazing/workspace/mindengine/feat-cloud-browser-upgrade', name: 'Orca Demo' })
  const attachRequest = requests.find((entry) => entry.path === '/api/agent-tools/attach')
  expect(attachRequest?.body).toEqual({ tool: 'orca', path: '/Users/wuhongbin/.grazing/workspace/mindengine/feat-cloud-browser-upgrade', name: 'Orca Demo' })

  await page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' }).click()
  await expect(page.locator('.attach-preview')).toContainText('创建 Orca 项目')
  await page.locator('.dialog-foot').getByRole('button', { name: '附加到 Orca', exact: true }).click()
  await expect(page.getByTestId('toast-attach-success').last()).toContainText('已附加到 Orca')
  await page.getByTestId('toast-attach-success').last().getByRole('button', { name: '切换过去' }).click()
  await expect(page.locator('.toast').filter({ hasText: '已切换到 Orca' })).toBeVisible()
  const openRequest = (await mock!.requests()).find((entry) => entry.path === '/api/agent-tools/open')
  expect(openRequest?.body).toEqual({ tool: 'orca', path: '/Users/wuhongbin/.grazing/workspace/mindengine/feat-cloud-browser-upgrade' })
  await page.getByRole('tab', { name: '活动' }).click()
  await expect(page.locator('.activity-item')).toHaveCount(2)
  await expect(page.locator('.activity-list')).toContainText('附加 Orca：Orca Demo')
  await expect(page.locator('.activity-list')).toContainText('附加 Orca：升级云端浏览器功能')
})

test('shows reuse preview, attach failures with retry, and open failures', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'attachReuse', value: true })
  await mock!.control({ action: 'set', key: 'attachFail', value: true })
  await openDetail(page)
  await openAttach(page)
  await expect(page.locator('.attach-preview')).toContainText('复用已有项目')
  await expect(page.locator('.attach-preview')).toContainText('升级云端浏览器功能')
  await page.locator('.dialog-foot').getByRole('button', { name: '附加到 Orca', exact: true }).click()
  await expect(page.locator('.attach-body .error-box')).toContainText('orca_attach_failed')
  await expect(page.locator('.attach-sheet')).toBeVisible()
  await mock!.control({ action: 'set', key: 'attachFail', value: false })
  await page.locator('.attach-body .error-box').getByRole('button', { name: '重试' }).click()
  await expect(page.getByTestId('toast-attach-success')).toContainText('已附加到 Orca')
  await mock!.control({ action: 'set', key: 'openFail', value: true })
  await page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' }).click()
  await expect(page.locator('.attach-preview')).toContainText('复用已有项目')
  await page.locator('.dialog-foot').getByRole('button', { name: '附加到 Orca', exact: true }).click()
  await page.getByTestId('toast-attach-success').last().getByRole('button', { name: '切换过去' }).click()
  await expect(page.locator('.toast').filter({ hasText: '切换到 Orca 失败' })).toContainText('orca_open_failed')
})

test('shows Orca unavailable reasons and disables attach entry points', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'orcaUnavailable', value: true })
  await openDetail(page)
  await expect(page.locator('.tool-state')).toContainText('不可用')
  await expect(page.locator('.wd-rail')).toContainText('Orca was not found')
  await expect(page.locator('.wd-rail').getByRole('button', { name: '附加到 Orca…' })).toBeDisabled()
  await page.keyboard.press('Meta+k')
  await page.keyboard.type('attach')
  await expect(page.locator('.pal-row')).toContainText('附加到 Orca…')
  await expect(page.locator('.pal-row')).toContainText('Orca 不可用')
  await page.keyboard.press('Escape')
})
