import { expect, test, type Page } from '@playwright/test'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

const WS1_ID = '693e009474e7'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function openRemoveDialog(page: Page): Promise<void> {
  await waitForOverview(page)
  await page.locator('.ws-row').first().click()
  await expect(page.locator('.wd-title')).toHaveText('升级云端浏览器功能')
  await page.locator('.wd-rail').getByRole('button', { name: '移除工作区…' }).click()
  await expect(page.getByRole('dialog')).toBeVisible()
  await expect(page.locator('.rm-table')).toBeVisible()
}

function dialog(page: Page) {
  return page.getByRole('dialog')
}

test('shows the blocked removal plan with safe initial focus and live option changes', async () => {
  launched = await launchApp()
  const { page } = launched
  await openRemoveDialog(page)
  await expect(page.locator('.rm-alert .t')).toHaveText('2 个工作树包含未提交改动')
  await expect(page.locator('.rm-alert .d')).toContainText('web-table-ssr、zhilin-agent')
  await expect(page.locator('.rm-scope .lead')).toContainText('将永久删除 1 个工作区目录、3 个工作树与 3 个项目分支，无法撤销。')
  await expect(page.locator('.rm-row')).toHaveCount(3)
  await expect(page.locator('.rm-branch').first()).toContainText(/删除\s*feat-cloud-browser-upgrade/)
  await expect(page.locator('.rm-chg').nth(1)).toHaveText('1 个未暂存')
  await expect(page.locator('.rm-blocker-text')).toContainText('已阻止 · 2 个工作树有未提交改动')
  const confirm = dialog(page).getByRole('button', { name: '移除工作区', exact: true })
  await expect(confirm).toBeDisabled()
  await expect(dialog(page).getByRole('button', { name: '取消' })).toBeFocused()
  await page.screenshot({ path: 'test-results/remove-blocked.png' })

  await page.getByRole('switch', { name: '保留分支' }).click()
  await expect(page.locator('.rm-branch').first()).toHaveText('保留')
  await expect(page.locator('.rm-opt').first().locator('.switch')).toBeChecked()
  await expect(confirm).toBeDisabled()
  await expect(page.locator('.rm-options')).not.toContainText('强制删除分支')

  await page.getByRole('switch', { name: '强制移除有改动的工作树' }).click()
  await expect(page.locator('.rm-alert .t')).toHaveText('将强制移除 2 个有改动的工作树')
  await expect(page.locator('.rm-blocker-text')).toContainText('可以移除')
  await expect(confirm).toBeEnabled()
  await expect(page.locator('.rm-scope .lead')).toContainText('并保留项目分支')

  await page.getByRole('switch', { name: '保留分支' }).click()
  await expect(page.locator('.rm-branch').first()).toContainText(/删除\s*feat-cloud-browser-upgrade/)
  await expect(page.locator('.rm-scope .lead')).toContainText('3 个项目分支')
  await expect(confirm).toBeEnabled()
  await page.getByRole('switch', { name: '强制移除有改动的工作树' }).click()
  await expect(confirm).toBeDisabled()
  await expect(page.locator('.rm-blocker-text')).toContainText('已阻止')
})

test('supports unpushed and branch-in-use variants with force branch and keep branches', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'unpushed' })
  await openRemoveDialog(page)
  const confirm = dialog(page).getByRole('button', { name: '移除工作区', exact: true })
  await expect(page.locator('.notice.red')).toContainText('当前选项下无法移除')
  await expect(page.locator('.notice.red')).toContainText('未推送提交')
  await expect(page.locator('.notice.red')).toContainText('尚未合并到基准')
  await expect(page.locator('.notice.red')).toHaveCount(1)
  await expect(page.locator('.rm-alert')).toHaveCount(0)
  const forceBranch = page.getByRole('switch', { name: '强制删除分支' })
  await expect(forceBranch).toBeVisible()
  await expect(confirm).toBeDisabled()
  await forceBranch.click()
  await expect(confirm).toBeEnabled()
  await forceBranch.click()
  await page.getByRole('switch', { name: '保留分支' }).click()
  await expect(confirm).toBeEnabled()
  await expect(page.getByRole('switch', { name: '强制删除分支' })).toHaveCount(0)
  await expect(page.locator('.rm-branch').first()).toHaveText('保留')

  await page.keyboard.press('Escape')
  await expect(dialog(page)).toHaveCount(0)
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'branch_in_use' })
  await page.locator('.wd-rail').getByRole('button', { name: '移除工作区…' }).click()
  await expect(page.locator('.rm-table')).toBeVisible()
  await expect(page.locator('.notice.red')).toContainText('已在 /Users/bench/other-worktree 检出')
  await expect(page.getByRole('switch', { name: '强制删除分支' })).toHaveCount(0)
  await expect(confirm).toBeDisabled()
  await page.getByRole('switch', { name: '保留分支' }).click()
  await expect(confirm).toBeEnabled()
})

test('shows source-missing blockers until branches are kept', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'source_missing' })
  await openRemoveDialog(page)
  await expect(page.locator('.notice.red')).toContainText('源项目目录')
  const confirm = dialog(page).getByRole('button', { name: '移除工作区', exact: true })
  await expect(confirm).toBeDisabled()
  await page.getByRole('switch', { name: '保留分支' }).click()
  await expect(confirm).toBeEnabled()
  await expect(page.locator('.rm-branch').first()).toHaveText('保留')
  await page.getByRole('button', { name: '取消' }).click()
  await expect(dialog(page)).toHaveCount(0)
})

test('defaults to keeping branches for a missing workspace and removes only the registry entry', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'missing' })
  await openRemoveDialog(page)
  const confirm = dialog(page).getByRole('button', { name: '移除工作区', exact: true })
  const keep = page.getByRole('switch', { name: '保留分支' })
  const missingNotice = page.locator('.rm-body .notice').filter({ hasText: '工作树缺失，只移除注册记录，保留分支。' })
  await expect(keep).toBeChecked()
  await expect(missingNotice).toBeVisible()
  await expect(page.locator('.rm-chg').first()).toHaveText('工作树缺失')
  await expect(page.locator('.rm-row').first()).toContainText('保留')
  await expect(confirm).toBeEnabled()
  await keep.click()
  await expect(keep).not.toBeChecked()
  await expect(confirm).toBeDisabled()
  await expect(missingNotice).toHaveCount(0)
  await expect(page.locator('.notice.red')).toContainText('已在 /Users/bench/other-worktree 检出')
  await expect(page.locator('.notice.red')).toContainText('保留分支')
  await keep.click()
  await expect(keep).toBeChecked()
  await expect(missingNotice).toBeVisible()
  await expect(confirm).toBeEnabled()
  await confirm.click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await expect(page.locator('.ws-row')).toHaveCount(2, { timeout: 8000 })
  const requests = await mock!.requests()
  const jobRequest = requests.find((entry) => entry.method === 'POST' && entry.path === '/api/jobs')
  const body = jobRequest?.body as { workspace: string; args: string[] }
  expect(body.args).toEqual(['ws', 'rm', 'mindengine/feat-cloud-browser-upgrade', '--yes', '--keep-branches'])
})

test('revalidates the plan on confirm and shows an updated notice on SSE refresh', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'clean' })
  await openRemoveDialog(page)
  const confirm = dialog(page).getByRole('button', { name: '移除工作区', exact: true })
  await expect(confirm).toBeEnabled()
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'branch_in_use' })
  await confirm.click()
  await expect(page.locator('.notice.amber.rm-notice')).toContainText('计划已更新')
  await expect(confirm).toBeDisabled()
  await expect(page.locator('.notice.red')).toContainText('检出')
  const jobsAfterBlocked = (await mock!.requests()).filter((entry) => entry.method === 'POST' && entry.path === '/api/jobs')
  expect(jobsAfterBlocked).toHaveLength(0)
  await page.getByRole('button', { name: '关闭提示' }).click()
  await expect(page.locator('.notice.amber.rm-notice')).toHaveCount(0)

  await mock!.control({ action: 'set', key: 'removalVariant', value: 'clean' })
  await mock!.control({ action: 'emit', type: 'workspace.updated', data: { id: WS1_ID } })
  await expect(page.locator('.notice.amber.rm-notice')).toContainText('计划已更新')
  await expect(confirm).toBeEnabled()
})

test('removes the workspace through a real job, updates snapshot, and logs the request args', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await openRemoveDialog(page)
  await page.getByRole('switch', { name: '强制移除有改动的工作树' }).click()
  await page.screenshot({ path: 'test-results/remove-forced.png' })
  await dialog(page).getByRole('button', { name: '移除工作区', exact: true }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await expect(page.locator('.ws-row')).toHaveCount(2, { timeout: 8000 })
  await expect(page.locator('.toast').filter({ hasText: '已移除工作区' })).toBeVisible()
  await expect(page.locator('.ov-title')).toHaveText('总览')
  await expect(page.locator('.ws-row').filter({ hasText: '升级云端浏览器功能' })).toHaveCount(0)
  const requests = await mock!.requests()
  const jobRequest = requests.find((entry) => entry.method === 'POST' && entry.path === '/api/jobs')
  const body = jobRequest?.body as { workspace: string; args: string[]; title: string }
  expect(body.workspace).toBe('mindengine/feat-cloud-browser-upgrade')
  expect(body.args).toEqual(['ws', 'rm', 'mindengine/feat-cloud-browser-upgrade', '--yes', '--force'])
  const plans = requests.filter((entry) => entry.path.includes('/removal-plan'))
  expect(plans.length).toBeGreaterThanOrEqual(2)
})

test('offers viewing pending changes from the blocked footer link', async () => {
  launched = await launchApp()
  const { page } = launched
  await openRemoveDialog(page)
  await page.getByRole('button', { name: /查看这 2 处改动/ }).click()
  await expect(page.locator('.modebar')).toBeVisible()
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
})

test('handles failed removal jobs and reloads the plan', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'clean' })
  await mock!.control({ action: 'set', key: 'failNextJob', value: true })
  await openRemoveDialog(page)
  await dialog(page).getByRole('button', { name: '移除工作区', exact: true }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await expect(page.locator('.error-box').first()).toContainText('job_failed')
  await expect(page.locator('.exec-log')).toContainText('mock job failure')
  await page.getByRole('button', { name: '重新读取计划' }).click()
  await expect(page.locator('.rm-table')).toBeVisible()
  await expect(page.locator('.rm-foot')).toBeVisible()
  await expect(dialog(page).getByRole('button', { name: '移除工作区', exact: true })).toBeEnabled()
  await settle(page, 150)
})

test('cancels a running removal job after explicit confirmation', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await mock!.control({ action: 'set', key: 'removalVariant', value: 'clean' })
  await mock!.control({ action: 'set', key: 'jobDelayMs', value: 4500 })
  await openRemoveDialog(page)
  await dialog(page).getByRole('button', { name: '移除工作区', exact: true }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await page.getByRole('button', { name: '取消任务' }).click()
  const confirmDialog = page.getByRole('dialog', { name: '取消运行中的任务？' })
  await expect(confirmDialog).toContainText('不会回滚')
  await confirmDialog.getByRole('button', { name: '取消任务' }).click()
  await expect(page.locator('.job-pill')).toContainText('已取消')
  await expect(page.locator('.toast').filter({ hasText: '已取消' })).toBeVisible()
  await page.getByRole('button', { name: '重新读取计划' }).click()
  await expect(page.locator('.rm-table')).toBeVisible()
  const cancels = (await mock!.requests()).filter((entry) => entry.path.includes('/cancel'))
  expect(cancels.length).toBe(1)
})
