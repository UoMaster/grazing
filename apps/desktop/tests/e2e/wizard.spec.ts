import { expect, test, type Page } from '@playwright/test'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

const SOURCE_DIR = '/Users/wuhongbin/qilin/project/mindengine'
const WS3_ID = '2b1f844868ad'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function scanAndSelect(page: Page, projects: string[]): Promise<void> {
  await page.locator('#wizard-directory').fill(SOURCE_DIR)
  await page.locator('.wiz-row').getByRole('button', { name: '扫描项目' }).click()
  await expect(page.locator('.project-row').first()).toBeVisible()
  for (const project of projects) {
    await page.getByRole('checkbox', { name: `选择项目 ${project}` }).click()
  }
}

async function reachPreview(page: Page, projects = ['web-table-ssr', 'zhilin-agent']): Promise<void> {
  await scanAndSelect(page, projects)
  await page.getByRole('button', { name: '下一步' }).click()
  await page.locator('#wizard-intent').fill('云端浏览器接入三方接管 SDK')
  await page.locator('#wizard-name').fill('feat-browser-sdk-origin')
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.base-row')).toHaveCount(projects.length)
  await expect(page.locator('.select-trigger').first()).toContainText(/\w/)
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.sum-panel')).toBeVisible()
}

test('completes the four-step create wizard, creates the workspace and opens attach', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await page.getByRole('button', { name: '新建工作区' }).first().click()
  await expect(page.locator('.create-sheet')).toBeVisible()
  await expect(page.locator('.create-title')).toHaveText('项目')
  await expect(page.getByRole('button', { name: '下一步' })).toBeDisabled()
  await expect(page.locator('.foot-reason')).toHaveText('输入目录并扫描项目后才能继续。')

  await page.locator('#wizard-directory').fill('/tmp/missing-dir')
  await page.locator('.wiz-row').getByRole('button', { name: '扫描项目' }).click()
  await expect(page.locator('.error-box')).toContainText('directory_not_found')
  await page.locator('#wizard-directory').fill('/tmp/empty-dir')
  await page.locator('.wiz-row').getByRole('button', { name: '扫描项目' }).click()
  await expect(page.locator('.empty-state')).toContainText('没有发现 Git 项目')
  await scanAndSelect(page, ['web-table-ssr', 'zhilin-agent'])
  await expect(page.locator('.step.current .step-sub')).toHaveText('2 个项目已选')
  await page.getByRole('button', { name: '下一步' }).click()

  await expect(page.locator('.create-title')).toHaveText('意图与名称')
  await expect(page.locator('.foot-reason')).toHaveText('请输入工作区名称。')
  await page.locator('#wizard-intent').fill('请帮我生成 fail 建议')
  await page.getByRole('button', { name: '建议分支名' }).click()
  await expect(page.locator('.inline-error')).toContainText('model_not_configured')
  await page.locator('#wizard-intent').fill('云端浏览器接入三方接管 SDK')
  await page.getByRole('button', { name: '建议分支名' }).click()
  await expect(page.locator('.suggest-chip')).toHaveCount(3)
  await page.locator('.suggest-chip').first().click()
  await expect(page.locator('#wizard-name')).toHaveValue('feat-browser-sdk-origin')
  await page.locator('#wizard-name').fill('bad name')
  await expect(page.locator('#wizard-name-help .field-error')).toContainText('不是合法的 Git 分支名')
  await page.locator('#wizard-name').fill('feat-cloud-browser-upgrade')
  await expect(page.locator('#wizard-name-help .field-error')).toContainText('已有同名工作区')
  await page.locator('#wizard-name').fill('feat-browser-sdk-origin')
  await expect(page.locator('#wizard-name-help .field-hint')).toContainText('feat-browser-sdk-origin')
  await page.getByRole('button', { name: '下一步' }).click()

  await expect(page.locator('.create-title')).toHaveText('基准分支')
  await expect(page.locator('.base-row')).toHaveCount(2)
  await expect(page.locator('.base-row').first().locator('.select-trigger')).toContainText('bupt_hr_1105')
  await page.locator('.base-row').first().locator('.select-trigger').click()
  await page.getByRole('option', { name: 'master' }).click()
  await expect(page.locator('.base-row').first().locator('.select-trigger')).toContainText('master')
  await page.getByRole('button', { name: '下一步' }).click()

  await expect(page.locator('.create-title')).toHaveText('预览与确认')
  await expect(page.locator('.sum-panel')).toContainText('feat-browser-sdk-origin')
  await expect(page.locator('.sum-panel')).toContainText('云端浏览器接入三方接管 SDK')
  await expect(page.locator('.cp-row')).toHaveCount(2)
  await expect(page.locator('.check-item')).toHaveCount(4)
  await expect(page.locator('.conflict-item')).toHaveCount(0)
  await expect(page.locator('.task-note')).toContainText('由 Core 作为后台任务执行')
  await page.getByRole('radio', { name: '附加到 Orca…' }).click()
  await page.getByRole('button', { name: '创建 2 个项目的工作区' }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await expect(page.locator('.wd-title')).toHaveText('云端浏览器接入三方接管 SDK', { timeout: 8000 })
  await expect(page.locator('.toast')).toContainText('已创建')
  await expect(page.locator('.attach-sheet')).toBeVisible()
  await expect(page.locator('.attach-preview')).toContainText('创建 Orca 项目')
  await page.keyboard.press('Escape')
  await expect(page.locator('.attach-sheet')).toHaveCount(0)
  await expect(page.locator('.ws-row')).toHaveCount(4)
  await expect(page.locator('.wd-ref, .wd-meta')).toContainText('mindengine/feat-browser-sdk-origin')
  const requests = await mock!.requests()
  const createRequest = requests.find((entry) => entry.method === 'POST' && entry.path === '/api/jobs')
  const body = createRequest?.body as { workspace: string; args: string[]; title: string; client_id: number }
  expect(body.workspace).toBe('mindengine/feat-browser-sdk-origin')
  expect(body.args.slice(0, 6)).toEqual(['create', 'feat-browser-sdk-origin', '--dir', SOURCE_DIR, '--yes', '--no-copy'])
  expect(body.args).toContain('--intent')
  expect(body.args).toContain('--base')
  expect(body.args).toContain('web-table-ssr=master')
  expect(body.args).toContain('zhilin-agent=zhilin_master')
  expect(body.client_id).toBeGreaterThan(0)
  const previewRequests = requests.filter((entry) => entry.path === '/api/build/preview')
  expect(previewRequests.length).toBeGreaterThanOrEqual(2)
})

test('handles scan refresh, branches error retry, and preview conflicts that block creating', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await mock!.control({ action: 'set', key: 'branchesError', value: true })
  await page.getByRole('button', { name: '新建工作区' }).first().click()
  await scanAndSelect(page, ['web-table-ssr'])
  await page.locator('#wizard-directory').fill(`${SOURCE_DIR}/other`)
  await expect(page.locator('.field-error')).toContainText('目录已修改，请重新扫描')
  await page.locator('#wizard-directory').fill(SOURCE_DIR)
  await page.getByRole('button', { name: '下一步' }).click()
  await page.locator('#wizard-intent').fill('conflict test')
  await page.locator('#wizard-name').fill('feat-conflict')
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.error-box')).toContainText('branches_failed')
  await mock!.control({ action: 'set', key: 'branchesError', value: false })
  await page.getByRole('button', { name: '重试' }).click()
  await expect(page.locator('.base-row')).toHaveCount(1)
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.sum-panel')).toBeVisible()
  await page.getByRole('button', { name: '上一步' }).click()
  await expect(page.locator('.create-title')).toHaveText('基准分支')
  await mock!.control({
    action: 'set',
    key: 'buildConflicts',
    value: [{ code: 'branch_exists', project: 'web-table-ssr', branch: 'feat-conflict', path: null, message: 'branch feat-conflict already exists in web-table-ssr' }]
  })
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.conflict-item')).toHaveCount(1)
  await expect(page.locator('.conflict-item')).toContainText('branch_exists')
  await expect(page.locator('.check-panel')).toHaveClass(/warn/)
  await expect(page.getByRole('button', { name: '创建 1 个项目的工作区' })).toBeDisabled()
  await expect(page.locator('.foot-reason')).toContainText('存在冲突')
  await page.getByRole('button', { name: '上一步' }).click()
  await mock!.control({ action: 'set', key: 'buildConflicts', value: [] })
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.conflict-item')).toHaveCount(0)
  await expect(page.getByRole('button', { name: '创建 1 个项目的工作区' })).toBeEnabled()
})

test('recovers from a failed creation job and supports cancel and background close', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await mock!.control({ action: 'set', key: 'failNextJob', value: true })
  await page.getByRole('button', { name: '新建工作区' }).first().click()
  await reachPreview(page, ['web-table-ssr'])
  await page.getByRole('button', { name: '创建 1 个项目的工作区' }).click()
  await expect(page.locator('.error-box').first()).toContainText('job_failed')
  await expect(page.locator('.exec-log')).toContainText('mock job failure')
  await page.getByRole('button', { name: '返回修改' }).click()
  await expect(page.locator('.create-title')).toHaveText('预览与确认')
  await expect(page.locator('.check-item')).toHaveCount(4)

  await mock!.control({ action: 'set', key: 'jobDelayMs', value: 4500 })
  await page.getByRole('button', { name: '创建 1 个项目的工作区' }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await page.getByRole('button', { name: '取消任务' }).click()
  await expect(page.getByRole('dialog')).toContainText('取消运行中的任务')
  await page.getByRole('button', { name: '继续运行' }).click()
  await page.getByRole('button', { name: '取消任务' }).click()
  await page.getByRole('dialog').getByRole('button', { name: '取消任务' }).click()
  await expect(page.locator('.job-pill')).toContainText('已取消')
  const cancelRequests = (await mock!.requests()).filter((entry) => entry.path.includes('/cancel'))
  expect(cancelRequests.length).toBeGreaterThanOrEqual(1)
  await page.getByRole('button', { name: '关闭向导' }).click()
  await expect(page.locator('.create-sheet')).toHaveCount(0)
  await page.getByRole('button', { name: '新建工作区' }).first().click()
  await mock!.control({ action: 'set', key: 'jobDelayMs', value: 1200 })
  await reachPreview(page, ['zhilin-agent'])
  await page.getByRole('button', { name: '创建 1 个项目的工作区' }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await page.getByRole('button', { name: '关闭向导' }).click()
  await expect(page.locator('.create-sheet')).toHaveCount(0)
  await expect(page.locator('.toast').last()).toContainText('任务已开始')
  await expect(page.locator('.ws-row')).toHaveCount(4, { timeout: 7000 })
})

test('adds a project to an existing workspace through the shared wizard', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await page.locator('.ws-row').nth(2).click()
  await expect(page.locator('.wd-title')).toHaveText('修复功能标签非引导作用的问题')
  await expect(page.locator('.pt-row')).toHaveCount(2)
  await page.getByRole('button', { name: '添加项目' }).first().click()
  await expect(page.locator('.step')).toHaveCount(3)
  await scanAndSelect(page, ['process'])
  await expect(page.getByRole('checkbox', { name: '选择项目 web-table-ssr' })).toBeDisabled()
  await expect(page.locator('.project-row').filter({ hasText: 'web-table-ssr' })).toContainText('已在工作区')
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.base-row')).toHaveCount(1)
  await expect(page.locator('.base-row .select-trigger')).toContainText('master')
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.sum-panel')).toContainText('mindengine/fix-feature-tag-non-guided')
  await expect(page.locator('.block-note').first()).toContainText('复用分支 fix-feature-tag-non-guided')
  await expect(page.getByRole('radio', { name: /附加到 Orca/ })).toHaveCount(0)
  await page.getByRole('button', { name: '添加 1 个项目' }).click()
  await expect(page.locator('.exec-panel')).toBeVisible()
  await expect(page.locator('.pt-row')).toHaveCount(3, { timeout: 8000 })
  await expect(page.locator('.wd-title')).toHaveText('修复功能标签非引导作用的问题')
  const requests = await mock!.requests()
  const jobRequest = requests.find((entry) => entry.method === 'POST' && entry.path === '/api/jobs')
  const body = jobRequest?.body as { workspace: string; args: string[] }
  expect(body.workspace).toBe('mindengine/fix-feature-tag-non-guided')
  expect(body.args).toEqual(['add', '--workspace', 'mindengine/fix-feature-tag-non-guided', '--dir', SOURCE_DIR, '--yes', '--project', 'process', '--base', 'process=master'])
  await page.getByRole('tab', { name: '活动' }).click()
  await expect(page.locator('.activity-item')).toContainText('Add projects to mindengine/fix-feature-tag-non-guided')
  await page.getByRole('button', { name: '显示日志' }).click()
  await expect(page.locator('.activity-log')).toContainText('grazing add --workspace mindengine/fix-feature-tag-non-guided')
})

test('blocks add preview conflicts and navigates away cleanly', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await waitForOverview(page)
  await page.locator('.ws-row').nth(2).click()
  await mock!.control({
    action: 'set',
    key: 'buildConflicts',
    value: [{ code: 'dest_exists', project: 'process', branch: null, path: '/tmp/x', message: 'target directory already exists' }]
  })
  await page.getByRole('button', { name: '添加项目' }).first().click()
  await scanAndSelect(page, ['process'])
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.base-row')).toHaveCount(1)
  await page.getByRole('button', { name: '下一步' }).click()
  await expect(page.locator('.conflict-item')).toContainText('target directory already exists')
  await expect(page.getByRole('button', { name: '添加 1 个项目' })).toBeDisabled()
  await page.keyboard.press('Escape')
  await expect(page.locator('.create-sheet')).toHaveCount(0)
  expect(WS3_ID).toBe('2b1f844868ad')
  await settle(page, 100)
})
