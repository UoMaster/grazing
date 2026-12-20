import { expect, test } from '@playwright/test'
import { createServer } from 'node:net'
import { mkdtempSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { launchApp, startMock, waitForOverview, writeRegistrationFile, type LaunchedApp } from './helpers'

let launched: LaunchedApp | null = null

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
    launched = null
  }
})

async function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const server = createServer()
    server.once('error', reject)
    server.listen(0, '127.0.0.1', () => {
      const address = server.address()
      const port = typeof address === 'object' && address ? address.port : 0
      server.close(() => resolve(port))
    })
  })
}

test('shows disconnected state on startup, copies diagnostics without token, reports ensure failure and auto recovers', async () => {
  const port = await freePort()
  const dir = mkdtempSync(join(tmpdir(), 'grazing-life-'))
  const registrationPath = join(dir, 'service.json')
  const dummyToken = 'super-secret-token-value'
  writeRegistrationFile(registrationPath, port, { token: dummyToken, version: '0.11.1', pid: 4242 })
  launched = await launchApp({ registrationPath, env: { GRAZING_BIN: '/nonexistent/grazing-binary' } })
  const { page, app } = launched
  await expect(page.locator('.off-title')).toHaveText('无法连接到 Core', { timeout: 12000 })
  await expect(page.locator('.t-row')).toHaveCount(0)
  await expect(page.locator('.ws-row')).toHaveCount(0)
  await expect(page.locator('.side-offline')).toContainText('工作区列表不可用')
  await expect(page.locator('.side-offline')).toContainText('连接恢复后自动载入。')
  await expect(page.locator('.core-state')).toContainText('Core 未连接')
  await expect(page.locator('.tb-right .btn')).toBeDisabled()
  await expect(page.locator('.tb-center .cmd-center')).toBeDisabled()
  const diagText = await page.locator('.off-diag').innerText()
  expect(diagText).toContain('pid 4242')
  expect(diagText).toContain('v0.11.1')
  expect(diagText).toContain('core_unavailable')
  expect(diagText).toContain(`127.0.0.1:${port}`)
  expect(diagText).not.toContain(dummyToken)

  await page.getByRole('button', { name: '复制诊断信息' }).click()
  await expect(page.locator('.toast').filter({ hasText: '诊断信息已复制' })).toBeVisible()
  const clipboard = await app.evaluate(({ clipboard }) => clipboard.readText())
  expect(clipboard).toContain('core_unavailable')
  expect(clipboard).toContain(registrationPath)
  expect(clipboard).not.toContain(dummyToken)

  await page.getByRole('button', { name: '启动 Core 并重试' }).click()
  await expect(page.locator('.off-diag')).toContainText('启动 Core')
  await expect(page.locator('.off-diag')).toContainText('grazing_binary_not_found')
  await page.getByRole('button', { name: '再次检测' }).click()
  await expect(page.locator('.off-title')).toBeVisible()

  const mock = await startMock({ port, registrationPath })
  try {
    await expect(page.locator('.ov-title')).toHaveText('总览', { timeout: 15000 })
    await expect(page.locator('.t-row')).toHaveCount(8)
    await expect(page.locator('.core-state')).toContainText('Core v0.11.1 已连接')
    await expect(page.locator('.ws-row')).toHaveCount(3)
  } finally {
    await mock.close()
  }
})

test('clears stale views during an outage and resyncs automatically after recovery', async () => {
  launched = await launchApp()
  const { page, mock, app } = launched
  await waitForOverview(page)
  await page.locator('.ws-row').nth(1).click()
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await mock!.control({ action: 'outage', value: true })
  await expect(page.locator('.off-title')).toHaveText('无法连接到 Core', { timeout: 8000 })
  await expect(page.locator('.wd-title')).toHaveCount(0)
  await expect(page.locator('.t-row')).toHaveCount(0)
  await expect(page.locator('.side-offline')).toBeVisible()
  await expect(page.locator('.off-diag')).toContainText('core_unavailable')
  const firstDiagnostics = await app.evaluate(({ clipboard }) => clipboard.readText()).catch(() => '')
  expect(firstDiagnostics).not.toContain('token')
  await page.getByRole('button', { name: '复制诊断信息' }).click()
  const copied = await app.evaluate(({ clipboard }) => clipboard.readText())
  expect(copied).toContain('core_unavailable')
  expect(copied).not.toContain(mock!.token)

  await mock!.control({ action: 'outage', value: false })
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能', { timeout: 15000 })
  await expect(page.locator('.side-offline')).toHaveCount(0)
  await expect(page.locator('.core-state')).toContainText('Core v0.11.1 已连接')
})

test('detects a Core restart, marks running jobs interrupted and notifies the user', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await mock!.control({ action: 'set', key: 'jobDelayMs', value: 8000 })
  await page.locator('.ws-row').nth(2).click()
  await expect(page.locator('.wd-title')).toHaveText('修复功能标签非引导作用的问题')
  await page.getByRole('button', { name: '添加项目' }).first().click()
  await page.locator('.wiz-row').getByRole('button', { name: '扫描项目' }).click()
  await page.getByRole('checkbox', { name: '选择项目 process' }).click()
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.base-row')).toHaveCount(1)
  await page.getByRole('button', { name: '下一步' }).click()
  await page.getByRole('button', { name: '添加 1 个项目' }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await page.getByRole('button', { name: '关闭向导' }).click()
  await page.getByRole('tab', { name: '活动' }).click()
  await expect(page.locator('.activity-item').first()).toContainText('运行中')

  await mock!.control({ action: 'set', key: 'infoPid', value: 777777 })
  await mock!.control({ action: 'set', key: 'infoVersion', value: '0.11.2' })
  await mock!.control({ action: 'dropStreams' })
  await expect(page.locator('.toast').filter({ hasText: 'Core 已重启' })).toBeVisible({ timeout: 12000 })
  await expect(page.locator('.activity-item').first()).toContainText('已中断')
  await expect(page.locator('.activity-item').first()).toContainText('Core 重启，任务已中断')
  await expect(page.locator('.core-state')).toContainText('Core v0.11.2 已连接')
  await expect(page.locator('.toast').filter({ hasText: 'core restarted' })).toHaveCount(0)
})
