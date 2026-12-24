import { expect, test } from '@playwright/test'
import { launchApp, settle, waitForOverview, type LaunchedApp } from './helpers'

const WS2_ID = '143d44c22c2d'
const NUXT_PATCH_KEY = 'working|web-table-ssr|nuxt.config.ts'

let launched: LaunchedApp

test.afterEach(async () => {
  if (launched) {
    expect(launched.errors.filter((entry) => entry.startsWith('pageerror'))).toEqual([])
    await launched.close()
  }
})

async function openFixtureDiff(app: LaunchedApp): Promise<void> {
  const { page } = app
  await waitForOverview(page)
  await page.locator('.ws-row').nth(1).click()
  await expect(page.locator('.wd-title')).toHaveText('探索前台创建技能')
  await page.getByRole('button', { name: /打开改动/ }).first().click()
  await expect(page.locator('.hunk-row').first()).toBeVisible()
  await expect(page.locator('.code-row').first()).toBeVisible()
}

test('renders the split diff reader with hunks, omitted lines and tree', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFixtureDiff(launched)
  await expect(page.locator('.mb-title')).toHaveText('探索前台创建技能')
  await expect(page.locator('.mb-ref')).toHaveText('mindengine/feat-frontend-skill-creation')
  await expect(page.getByRole('radio', { name: /未暂存/ })).toHaveAttribute('aria-checked', 'true')
  await expect(page.locator('.tree-file')).toHaveCount(2)
  await expect(page.locator('.tree-clean')).toHaveCount(2)
  await expect(page.locator('.df-path')).toContainText('nuxt.config.ts')
  await expect(page.locator('.df-path .tag')).toHaveText('TypeScript')
  await expect(page.locator('.df-cols')).toContainText(/修改前\s*e88b76e111/)
  await expect(page.locator('.df-cols')).toContainText(/修改后\s*e461ede771/)
  await expect(page.locator('.hunk-row')).toHaveCount(3)
  await expect(page.locator('.collapse-row')).toHaveCount(2)
  await expect(page.locator('.collapse-row').first()).toContainText('27 行未更改')
  await expect(page.locator('.df-status')).toContainText('省略 361 行未更改')
  await expect(page.locator('.df-status')).toContainText('TypeScript · 只读')
  await expect(page.locator('.hunk-nav-label')).toHaveText('改动 1 / 3')
  const highlighted = await page.locator('.code-text .tk-k').count()
  expect(highlighted).toBeGreaterThan(0)
  const wordMarks = await page.locator('.code-text .w-add, .code-text .w-del').count()
  expect(wordMarks).toBeGreaterThan(0)
  await expect(page.locator('.code-row .side.add').first()).toBeVisible()
  await expect(page.locator('.code-row .side.del').first()).toBeVisible()
})

test('switches modes, keeps per-mode file selection, and handles empty staged mode', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFixtureDiff(launched)
  await page.locator('.tree-file').filter({ hasText: 'appConfig.ts' }).click()
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
  await expect(page.locator('.hunk-nav-label')).toHaveText('改动 1 / 1')
  await page.keyboard.press('Alt+Digit3')
  await expect(page.getByRole('radio', { name: /基准/ })).toHaveAttribute('aria-checked', 'true')
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
  await page.getByRole('radio', { name: /已暂存/ }).click()
  await expect(page.locator('.diff-state')).toContainText('没有已暂存改动')
  await expect(page.locator('.tree-empty')).toContainText('没有改动文件')
  await page.keyboard.press('Alt+Digit1')
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
  await expect(page.locator('.hunk-row')).toHaveCount(1)
  await expect(page.locator('.code-row')).not.toHaveCount(0)
})

test('filters files, auto-selects the first visible file, and navigates the tree by keyboard', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFixtureDiff(launched)
  const filter = page.locator('.ft-search input')
  await filter.fill('appConfig')
  await expect(page.locator('.tree-file')).toHaveCount(1)
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
  await filter.fill('zzz-not-found')
  await expect(page.locator('.tree-empty')).toContainText('没有匹配的文件')
  await expect(page.locator('.diff-state')).toContainText('没有匹配的文件')
  await page.getByRole('button', { name: '清除筛选', exact: true }).last().click()
  await expect(page.locator('.tree-file')).toHaveCount(2)
  await filter.fill('')
  const firstItem = page.locator('.tree-file').first()
  await firstItem.focus()
  let active = ''
  for (let index = 0; index < 8; index += 1) {
    active = await page.evaluate(() => document.activeElement?.textContent ?? '')
    if (active.includes('appConfig.ts')) break
    await page.keyboard.press('ArrowDown')
  }
  expect(active).toContain('appConfig.ts')
  await page.keyboard.press('Enter')
  await expect(page.locator('.df-path')).toContainText('appConfig.ts')
  await page.keyboard.press('ArrowLeft')
  await page.keyboard.press('ArrowLeft')
  expect(await page.locator('.tree-dir[aria-expanded="false"]').count()).toBeGreaterThan(0)
  await page.locator('.ft-head .icon-btn').click()
  await expect(page.locator('.tree-group[aria-expanded="true"]')).toHaveCount(0)
  await page.locator('.ft-head .icon-btn').click()
  await expect(page.locator('.tree-group[aria-expanded="true"]')).toHaveCount(1)
})

test('supports hunk navigation, in-file find, wrap, unified view, copy and text dialog', async () => {
  launched = await launchApp()
  const { page, app } = launched
  await openFixtureDiff(launched)
  await page.locator('.df-actions').getByRole('button', { name: '下一处改动' }).click()
  await expect(page.locator('.hunk-nav-label')).toHaveText('改动 2 / 3')
  await page.keyboard.press('Alt+ArrowDown')
  await expect(page.locator('.hunk-nav-label')).toHaveText('改动 3 / 3')
  await page.keyboard.press('Alt+ArrowUp')
  await expect(page.locator('.hunk-nav-label')).toHaveText('改动 2 / 3')

  await page.keyboard.press('Meta+f')
  const findInput = page.getByRole('textbox', { name: '在当前文件中查找' })
  await expect(findInput).toBeFocused()
  await findInput.fill('apiProtocol')
  await expect(page.locator('.find-count')).toHaveText('1 / 2')
  await expect(page.locator('.f-match')).not.toHaveCount(0)
  await expect(page.locator('.f-match.current')).toHaveCount(2)
  await findInput.press('Enter')
  await expect(page.locator('.find-count')).toHaveText('2 / 2')
  await findInput.press('Shift+Enter')
  await expect(page.locator('.find-count')).toHaveText('1 / 2')
  await findInput.press('Escape')
  await expect(page.locator('.df-find')).toHaveCount(0)

  await page.locator('.diff-scroll').click()
  await page.keyboard.press('Alt+KeyW')
  await expect(page.locator('.code-text.wrap').first()).toBeVisible()
  await expect(page.locator('.mb-right .icon-btn.on').first()).toBeVisible()
  await page.keyboard.press('Alt+KeyW')
  await expect(page.locator('.code-text.wrap')).toHaveCount(0)

  await page.locator('.mb-right .icon-btn').last().click()
  await expect(page.locator('.code-row.unified')).not.toHaveCount(0)
  await expect(page.locator('.df-cols')).toContainText('统一视图')
  await page.locator('.mb-right .icon-btn').last().click()
  await expect(page.locator('.code-row.unified')).toHaveCount(0)

  await page.getByRole('button', { name: '复制文件路径' }).click()
  await settle(page, 150)
  expect(await app.evaluate(({ clipboard }) => clipboard.readText())).toBe('web-table-ssr/nuxt.config.ts')
  await page.locator('.df-actions').getByRole('button', { name: '更多', exact: true }).click()
  await page.getByRole('menuitem', { name: '复制 patch 文本' }).click()
  await settle(page, 300)
  const clipboardPatch = await app.evaluate(({ clipboard }) => clipboard.readText())
  expect(clipboardPatch).toContain('diff --git a/nuxt.config.ts b/nuxt.config.ts')
  expect(clipboardPatch).toContain('@@ -1,5 +1,5 @@')
  await page.locator('.df-actions').getByRole('button', { name: '更多', exact: true }).click()
  await page.getByRole('menuitem', { name: '按文本朗读当前文件改动' }).click()
  const dialog = page.getByRole('dialog')
  await expect(dialog).toContainText('当前文件改动文本')
  await expect(dialog.locator('pre')).toContainText('diff --git a/nuxt.config.ts b/nuxt.config.ts')
  await page.keyboard.press('Escape')
  await expect(page.getByRole('dialog')).toHaveCount(0)
})

test('shows binary, oversize, patch error and file list error states with retry and recovery', async () => {
  launched = await launchApp()
  const { page, mock } = launched
  await openFixtureDiff(launched)
  await mock!.control({ action: 'set', key: 'binaryPath', value: 'nuxt.config.ts' })
  await mock!.control({ action: 'emit', type: 'workspace.updated', data: { id: WS2_ID } })
  await expect(page.locator('.diff-state')).toContainText('二进制文件')
  await mock!.control({ action: 'set', key: 'binaryPath', value: null })
  await mock!.control({ action: 'set', key: 'oversizePath', value: 'nuxt.config.ts' })
  await mock!.control({ action: 'emit', type: 'workspace.updated', data: { id: WS2_ID } })
  await expect(page.locator('.df-patch-notice')).toContainText('截断', { timeout: 12000 })
  await mock!.control({ action: 'set', key: 'oversizePath', value: null })
  await mock!.control({ action: 'set', key: 'patchError', value: { path: 'nuxt.config.ts' } })
  await mock!.control({ action: 'emit', type: 'workspace.updated', data: { id: WS2_ID } })
  await expect(page.locator('.diff-state.error')).toContainText('无法读取文件改动')
  await expect(page.locator('.diff-state.error')).toContainText('patch_failed')
  await mock!.control({ action: 'set', key: 'patchError', value: null })
  await page.locator('.diff-state.error').getByRole('button', { name: '重试' }).click()
  await expect(page.locator('.hunk-row').first()).toBeVisible()
  await mock!.control({ action: 'set', key: 'diffError', value: { id: WS2_ID, mode: 'working' } })
  await mock!.control({ action: 'emit', type: 'workspace.updated', data: { id: WS2_ID } })
  await expect(page.locator('.diff-state.error')).toContainText('无法读取改动文件列表')
  await expect(page.locator('.tree-empty')).toContainText('无法读取改动文件列表')
  await mock!.control({ action: 'set', key: 'diffError', value: null })
  await page.locator('.diff-state.error').getByRole('button', { name: '重试' }).click()
  await expect(page.locator('.hunk-row').first()).toBeVisible()
  expect(NUXT_PATCH_KEY).toContain('nuxt')
})

test('supports palette context commands, scope filter and empty workspace state', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFixtureDiff(launched)
  await page.keyboard.press('Meta+k')
  await expect(page.locator('.pal-group-head')).toHaveCount(6)
  await expect(page.locator('.pal-body')).toContainText('当前文件的改动处')
  await expect(page.locator('.pal-body')).toContainText('当前文件')
  await page.keyboard.press('Meta+k')
  await expect(page.locator('.palette')).toHaveCount(0)
  await page.locator('.scope-btn').click()
  await page.getByRole('menuitem', { name: /process/ }).click()
  await expect(page.locator('.diff-state')).toContainText('没有匹配的文件')
  await expect(page.locator('.tree-empty')).toContainText('没有匹配的文件')
  await page.locator('.diff-state').getByRole('button', { name: '清除筛选' }).click()
  await expect(page.locator('.tree-file')).toHaveCount(2)
  await page.locator('.tree-file').filter({ hasText: 'appConfig.ts' }).click()
  await page.locator('.crumbs .crumb').first().click()
  await page.locator('.ws-row').nth(2).click()
  await page.getByRole('button', { name: /打开改动/ }).first().click()
  await expect(page.locator('.diff-state')).toContainText('没有未暂存改动')
  await page.getByRole('radio', { name: /基准/ }).click()
  await expect(page.locator('.diff-state')).toContainText('分支相对基准没有改动')
})

test('keeps split panes equal inside the viewport and syncs per-pane horizontal scrolling', async () => {
  launched = await launchApp()
  const { page } = launched
  await openFixtureDiff(launched)
  await page.waitForTimeout(150)
  const geometry = async () =>
    page.evaluate(() => {
      const scroll = document.querySelector('.diff-scroll') as HTMLElement
      const row = scroll.querySelector('.code-row:not(.unified)') as HTMLElement
      const sides = [...row.querySelectorAll(':scope > .side')].map((element) => {
        const box = element.getBoundingClientRect()
        return { left: box.left, right: box.right, width: box.width }
      })
      const scrollBox = scroll.getBoundingClientRect()
      const tracks = [...document.querySelectorAll('.diff-hscroll-track')].map((element) => {
        const track = element as HTMLElement
        return { clientWidth: track.clientWidth, scrollWidth: track.scrollWidth, scrollLeft: track.scrollLeft }
      })
      const longLineOverflow = [...scroll.querySelectorAll('.code-row:not(.unified) .code-inner')].some((inner) => {
        const parent = inner.parentElement as HTMLElement
        return inner.scrollWidth > parent.clientWidth
      })
      return {
        scrollLeft: scrollBox.left,
        scrollRight: scrollBox.right,
        scrollWidth: scrollBox.width,
        clientWidth: scroll.clientWidth,
        scrollWidthTotal: scroll.scrollWidth,
        docClientWidth: document.documentElement.clientWidth,
        docScrollWidth: document.documentElement.scrollWidth,
        bodyScrollWidth: document.body.scrollWidth,
        windowWidth: window.innerWidth,
        sides,
        tracks,
        longLineOverflow
      }
    })
  const assertGeometry = (geo: Awaited<ReturnType<typeof geometry>>): void => {
    expect(geo.scrollWidthTotal).toBeLessThanOrEqual(geo.clientWidth + 1)
    expect(geo.docScrollWidth).toBeLessThanOrEqual(geo.docClientWidth + 1)
    expect(geo.bodyScrollWidth).toBeLessThanOrEqual(geo.windowWidth + 1)
    expect(geo.sides).toHaveLength(2)
    expect(geo.sides[0].width).toBeGreaterThan(200)
    expect(Math.abs(geo.sides[0].width - geo.sides[1].width)).toBeLessThanOrEqual(1)
    expect(geo.sides[0].left).toBeGreaterThanOrEqual(geo.scrollLeft - 0.5)
    expect(geo.sides[1].left).toBeGreaterThanOrEqual(geo.sides[0].right - 0.5)
    expect(geo.sides[1].right).toBeLessThanOrEqual(geo.scrollRight + 0.5)
  }

  const embedded = await geometry()
  assertGeometry(embedded)
  expect(embedded.longLineOverflow).toBe(true)
  expect(embedded.tracks).toHaveLength(2)
  expect(embedded.tracks[0].scrollWidth).toBeGreaterThan(embedded.tracks[0].clientWidth)
  expect(embedded.tracks[1].scrollWidth).toBeGreaterThan(embedded.tracks[1].clientWidth)

  await page.evaluate(() => {
    const track = document.querySelector('.diff-hscroll-track') as HTMLElement
    track.scrollLeft = 120
    track.dispatchEvent(new Event('scroll', { bubbles: true }))
  })
  await page.waitForTimeout(120)
  const scrolled = await page.evaluate(() => {
    const scroll = document.querySelector('.diff-scroll') as HTMLElement
    const tracks = [...document.querySelectorAll('.diff-hscroll-track')] as HTMLElement[]
    const inner = document.querySelector('.diff-scroll .code-row:not(.unified) .code-inner') as HTMLElement
    return {
      variable: scroll.style.getPropertyValue('--diff-hscroll'),
      data: scroll.dataset.hscroll,
      tracks: tracks.map((track) => track.scrollLeft),
      transform: getComputedStyle(inner).transform
    }
  })
  expect(scrolled.variable).toBe('120px')
  expect(scrolled.data).toBe('true')
  expect(Math.abs(scrolled.tracks[0] - 120)).toBeLessThanOrEqual(1)
  expect(Math.abs(scrolled.tracks[1] - 120)).toBeLessThanOrEqual(1)
  expect(scrolled.transform).toContain('-120')
  assertGeometry(await geometry())

  await page.mouse.move(embedded.sides[0].left + 120, embedded.sides[0].left + 260)
  await page.mouse.wheel(40, 0)
  await page.waitForTimeout(120)
  const wheeled = await page.evaluate(() => {
    const scroll = document.querySelector('.diff-scroll') as HTMLElement
    return {
      variable: scroll.style.getPropertyValue('--diff-hscroll'),
      tracks: [...document.querySelectorAll('.diff-hscroll-track')].map((element) => (element as HTMLElement).scrollLeft)
    }
  })
  expect(parseFloat(wheeled.variable)).toBeGreaterThan(120)
  expect(Math.abs(wheeled.tracks[0] - parseFloat(wheeled.variable))).toBeLessThanOrEqual(1)
  expect(Math.abs(wheeled.tracks[1] - parseFloat(wheeled.variable))).toBeLessThanOrEqual(1)

  await page.getByRole('button', { name: '专注阅读', exact: true }).click()
  await expect(page.locator('.diff-view.embedded')).toHaveCount(0)
  await expect(page.locator('.diff-scroll')).toBeVisible()
  await page.waitForTimeout(150)
  assertGeometry(await geometry())
  await page.keyboard.press('Meta+Backslash')
  await expect(page.locator('.sidebar')).toBeVisible()
  await page.waitForTimeout(150)
  assertGeometry(await geometry())

  await page.keyboard.press('Escape')
  await expect(page.locator('.diff-view.embedded')).toBeVisible()
  await page.keyboard.press('Meta+Backslash')
  await expect(page.locator('.sidebar')).toHaveCount(0)
  await page.waitForTimeout(150)
  assertGeometry(await geometry())

  await page.evaluate(() => {
    const tree = document.querySelector('.diff-body .file-tree')
    if (tree instanceof HTMLElement) tree.style.display = 'none'
  })
  await page.waitForTimeout(200)
  assertGeometry(await geometry())
  await page.evaluate(() => {
    const tree = document.querySelector('.diff-body .file-tree')
    if (tree instanceof HTMLElement) tree.style.display = ''
  })
  await page.waitForTimeout(150)

  await page.getByRole('button', { name: '并排视图' }).click()
  await expect(page.locator('.code-row.unified').first()).toBeVisible()
  const unified = await page.evaluate(() => {
    const scroll = document.querySelector('.diff-scroll') as HTMLElement
    return {
      scrollWidth: scroll.scrollWidth,
      clientWidth: scroll.clientWidth,
      docWidth: document.documentElement.scrollWidth,
      docClientWidth: document.documentElement.clientWidth
    }
  })
  expect(unified.scrollWidth).toBeLessThanOrEqual(unified.clientWidth + 1)
  expect(unified.docWidth).toBeLessThanOrEqual(unified.docClientWidth + 1)
  await settle(page, 100)
})
