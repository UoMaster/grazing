import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { computeBlockers, defaultKeepBranches, deletedBranchCount, presentWorktreeCount, resolveKeepBranches } from '../../src/renderer/src/lib/blockers'
import { buildRemoveArgs, buildCreateArgs, buildAddArgs, createJobRequest, isValidBranchName } from '../../src/renderer/src/lib/jobs'
import { formatBytes, formatListBranches, formatRelative, formatLineRange } from '../../src/renderer/src/lib/format'
import { filterCommands, type CommandItem } from '../../src/renderer/src/lib/commands'
import { buildFileTree, flattenTree, fileKey } from '../../src/renderer/src/lib/diff/fileTree'
import { applyLanguage } from '../../src/renderer/src/i18n'
import i18n from '../../src/renderer/src/i18n'
import type { RemovalPlan } from '@shared/types'

const fixture = JSON.parse(readFileSync(join(process.cwd(), 'tests/fixtures/core-real.json'), 'utf8'))
const plan = fixture.workspaces['693e009474e7'].removalPlan as RemovalPlan
const t = i18n.getFixedT('zh-CN')

describe('removal blockers', () => {
  it('mirrors Core blocker rules for dirty worktrees', () => {
    const base = { keepBranches: false, force: false, forceBranch: false }
    const blockers = computeBlockers(plan, base, t)
    expect(blockers.map((item) => item.code)).toEqual(['uncommitted', 'uncommitted'])
    expect(computeBlockers(plan, { ...base, force: true }, t)).toHaveLength(0)
    expect(computeBlockers(plan, { ...base, keepBranches: true }, t)).toHaveLength(2)
    expect(deletedBranchCount(plan, base)).toBe(3)
    expect(deletedBranchCount(plan, { ...base, keepBranches: true })).toBe(0)
    expect(presentWorktreeCount(plan)).toBe(3)
  })

  it('supports unpushed, unmerged, source missing and branch in use variants', () => {
    const unpushed: RemovalPlan = {
      ...plan,
      projects: plan.projects.map((project, index) => ({
        ...project,
        changes: 0,
        unpushed: index === 0 ? 2 : 0,
        unmerged: index === 0 ? 3 : 0
      }))
    }
    const options = { keepBranches: false, force: false, forceBranch: false }
    expect(computeBlockers(unpushed, options, t).map((item) => item.code)).toEqual(['unpushed', 'unmerged'])
    expect(computeBlockers(unpushed, { ...options, forceBranch: true }, t)).toHaveLength(0)
    expect(computeBlockers(unpushed, { ...options, keepBranches: true }, t)).toHaveLength(0)
    const missing: RemovalPlan = {
      ...plan,
      projects: plan.projects.map((project, index) => ({ ...project, changes: 0, unpushed: 0, unmerged: 0, source_missing: index === 0 }))
    }
    expect(computeBlockers(missing, options, t).map((item) => item.code)).toEqual(['source_missing'])
    expect(computeBlockers(missing, { ...options, keepBranches: true }, t)).toHaveLength(0)
    const inUse: RemovalPlan = {
      ...plan,
      projects: plan.projects.map((project, index) => ({ ...project, changes: 0, unpushed: 0, unmerged: 0, branch_in_use: index === 0 ? '/tmp/other' : null }))
    }
    expect(computeBlockers(inUse, options, t).map((item) => item.code)).toEqual(['branch_in_use'])
  })

  it('defaults to keeping branches for missing workspaces without overriding manual choices', () => {
    const missing: RemovalPlan = { ...plan, present: false }
    const inUse: RemovalPlan = {
      ...missing,
      projects: missing.projects.map((project, index) => ({
        ...project,
        changes: 0,
        present: false,
        branch_in_use: index === 0 ? '/tmp/other' : null,
        unpushed: index === 0 ? 2 : 0,
        unmerged: index === 0 ? 3 : 0
      }))
    }
    expect(defaultKeepBranches(plan)).toBe(false)
    expect(defaultKeepBranches(missing)).toBe(true)
    expect(defaultKeepBranches(undefined)).toBe(false)
    expect(resolveKeepBranches(missing, null)).toBe(true)
    expect(resolveKeepBranches(missing, false)).toBe(false)
    expect(resolveKeepBranches(missing, true)).toBe(true)
    expect(resolveKeepBranches(plan, true)).toBe(true)
    expect(resolveKeepBranches(plan, false)).toBe(false)
    expect(resolveKeepBranches(undefined, null)).toBe(false)
    expect(computeBlockers(inUse, { keepBranches: false, force: false, forceBranch: false }, t).map((item) => item.code)).toEqual(['branch_in_use', 'unpushed', 'unmerged'])
    expect(computeBlockers(inUse, { keepBranches: true, force: false, forceBranch: false }, t)).toHaveLength(0)
    expect(computeBlockers(inUse, { keepBranches: false, force: false, forceBranch: false }, t)[0].message).toContain('保留分支')
  })

  it('builds remove job args from options and validates branch names', () => {
    expect(buildRemoveArgs(plan, { keepBranches: false, force: true, forceBranch: true })).toEqual([
      'ws',
      'rm',
      plan.workspace,
      '--yes',
      '--force',
      '--force-branch'
    ])
    expect(buildRemoveArgs(plan, { keepBranches: true, force: false, forceBranch: true })).toEqual([
      'ws',
      'rm',
      plan.workspace,
      '--yes',
      '--keep-branches'
    ])
    const args = buildCreateArgs('/src', 'feat-x', 'intent', [{ name: 'a', base: 'main' }])
    expect(args).toContain('--intent')
    expect(args.slice(-4)).toEqual(['--project', 'a', '--base', 'a=main'])
    expect(buildAddArgs('g/feat-x', '/src', [{ name: 'b', base: 'dev' }])).toEqual([
      'add',
      '--workspace',
      'g/feat-x',
      '--dir',
      '/src',
      '--yes',
      '--project',
      'b',
      '--base',
      'b=dev'
    ])
    expect(createJobRequest('g/feat-x', args, 1).workspace).toBe('g/feat-x')
    expect(isValidBranchName('feat-browser-sdk-origin')).toBe(true)
    expect(isValidBranchName('bad name')).toBe(false)
    expect(isValidBranchName('bad..name')).toBe(false)
    expect(isValidBranchName('.hidden')).toBe(false)
    expect(isValidBranchName('-dash')).toBe(false)
  })
})

describe('formatting', () => {
  it('formats bytes, ranges and branch lists', () => {
    expect(formatBytes(9532968960)).toBe('8.9 GB')
    expect(formatBytes(3687735296, 2)).toBe('3.43 GB')
    expect(formatBytes(25968640)).toBe('24.8 MB')
    expect(formatLineRange(3, 0)).toBe('3')
    expect(formatLineRange(6, 27)).toBe('6-32')
    expect(formatListBranches(['a', 'a', 'b'])).toBe('a ×2 · b ×1')
  })

  it('formats relative times in zh and en', () => {
    const now = 1_797_000_000_000
    const zhT = i18n.getFixedT('zh-CN')
    const enT = i18n.getFixedT('en')
    expect(formatRelative(Math.floor(now / 1000) - 10, now, 'zh-CN', zhT)).toBe('刚刚')
    expect(formatRelative(Math.floor(now / 1000) - 7200, now, 'zh-CN', zhT)).toBe('2 小时前')
    expect(formatRelative(Math.floor(now / 1000) - 7200, now, 'en', enT)).toBe('2 hours ago')
  })
})

describe('file tree', () => {
  const files = fixture.workspaces['143d44c22c2d'].diff.working.files
  it('builds directory hierarchy and supports filter, range and collapse', () => {
    const tree = buildFileTree(['web-table-ssr', 'process', 'zhilin-agent'], files, '', null)
    expect(tree.projects.map((project) => project.name)).toEqual(['web-table-ssr', 'process', 'zhilin-agent'])
    expect(tree.projects[1].fileCount).toBe(0)
    const web = tree.projects[0]
    expect(web.children[0].kind).toBe('dir')
    const flat = flattenTree(tree.projects, new Set())
    expect(flat.some((entry) => entry.node.kind === 'file' && entry.node.project === 'web-table-ssr' && entry.node.path === 'nuxt.config.ts' && entry.node.id === `f:${fileKey('web-table-ssr', 'nuxt.config.ts')}`)).toBe(true)
    const collapsed = flattenTree(tree.projects, new Set([web.id]))
    expect(collapsed.filter((entry) => entry.node.kind === 'file')).toHaveLength(0)
    const filtered = buildFileTree(['web-table-ssr'], files, 'nuxt', 'web-table-ssr')
    expect(filtered.visibleFiles.map((file) => file.path)).toEqual(['nuxt.config.ts'])
    expect(buildFileTree(['web-table-ssr'], files, 'zzz', null).visibleFiles).toHaveLength(0)
  })
})

describe('command palette search', () => {
  const items: CommandItem[] = [
    { id: 'ws:1', group: 'workspaces', title: '升级云端浏览器功能', description: 'mindengine/feat-cloud-browser-upgrade', searchText: 'cloud browser' },
    { id: 'cmd.open-diff', group: 'current', title: '打开改动', description: '打开并排改动阅读器', searchText: 'diff changes' },
    { id: 'cmd.settings', group: 'global', title: '设置与外观', description: '主题、界面语言与动态效果', searchText: 'settings theme language' },
    { id: 'cmd.copy-patch', group: 'fileActions', title: '复制 patch 文本', description: '复制当前文件的 unified patch', searchText: 'copy patch diff' },
    { id: 'cmd.toggle-view', group: 'fileActions', title: '切换并排 / 统一视图', description: '当前：并排视图', searchText: 'split unified view 并排 统一' }
  ]
  it('filters and ranks Chinese and English queries with context precedence', () => {
    const zh = filterCommands(items, '改动', [])
    expect(zh[0].items[0].id).toBe('cmd.open-diff')
    expect(zh[0].items[0].group).toBe('current')
    const en = filterCommands(items, 'theme', [])
    expect(en[0].items[0].id).toBe('cmd.settings')
    const unified = filterCommands(items, 'unified', [])
    expect(unified[0].items[0].id).toBe('cmd.toggle-view')
    expect(filterCommands(items, 'nothing-matches', [])).toHaveLength(0)
  })

  it('boosts recently used commands within the same group', () => {
    const recent = filterCommands(items, '复制', ['cmd.copy-patch'])
    expect(recent[0].items[0].id).toBe('cmd.copy-patch')
    const emptyQuery = filterCommands(items, '', [])
    expect(emptyQuery.map((group) => group.group)).toEqual(['workspaces', 'current', 'global', 'fileActions'])
  })
})

describe('i18n resources', () => {
  it('loads both languages with identical key sets', async () => {
    applyLanguage('zh-CN')
    expect(i18n.t('overview.title')).toBe('总览')
    const en = i18n.getFixedT('en')
    expect(en('overview.title')).toBe('Overview')
    expect(en('count.project', { count: 1 })).toBe('1 project')
    expect(en('count.project', { count: 3 })).toBe('3 projects')
    applyLanguage('en')
    expect(i18n.t('workspace.metaProjects', { count: 2 })).toBe('2 projects')
    expect(i18n.t('diff.hunkNav', { index: 1, count: 3 })).toBe('Hunk 1 / 3')
  })
})
