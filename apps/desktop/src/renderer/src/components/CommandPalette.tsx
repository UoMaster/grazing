import { useEffect, useMemo, useRef, useState } from 'react'
import { Command } from 'cmdk'
import { useQueryClient } from '@tanstack/react-query'
import { CornerDownLeft, FileDiff, Search } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { TFunction } from 'i18next'
import type { DiffMode } from '@shared/types'
import { useCore } from '../state/coreContext'
import { useDiffUiStore } from '../state/diffUi'
import { useNavigation } from '../state/navigation'
import { usePrefs } from '../state/prefs'
import { useToast } from '../state/toasts'
import {
  useAgentToolsQuery,
  useDiffFilesQuery,
  useJobsQuery,
  usePatchQuery,
  useSnapshotQuery,
  useStatusQueries
} from '../state/queries'
import { callCore, errorParts } from '../lib/api'
import { filterCommands, type CommandItem } from '../lib/commands'
import { paletteGroupLabel, paletteGroupMeta } from '../lib/paletteLabels'
import { orderedWorkspaces, workspaceTitle } from '../lib/grouping'
import { queryKeys } from '../lib/queryFns'
import { dispatchDiffCommand } from '../lib/diffCommands'
import { isComposingEvent } from '../lib/ime'
import { Modal } from './ui'
import { PaletteRow } from './palette/PaletteRow'

function badgeForChanges(t: TFunction, count: number): string {
  return count > 0 ? t('overview.changeFiles', { count }) : t('overview.clean')
}

export function CommandPalette(): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  const core = useCore()
  const toast = useToast()
  const queryClient = useQueryClient()
  const { prefs, update } = usePrefs()
  const connected = core.status === 'connected'
  const snapshotQuery = useSnapshotQuery()
  const workspaces = useMemo(() => orderedWorkspaces(snapshotQuery.data?.workspaces ?? []), [snapshotQuery.data])
  const statusResults = useStatusQueries(workspaces.map((workspace) => workspace.id))
  const agentToolsQuery = useAgentToolsQuery()
  const jobsQuery = useJobsQuery()
  const view = nav.view
  const currentWorkspaceId = view.kind === 'workspace' || view.kind === 'diff' ? view.workspaceId : nav.activeWorkspaceId
  const currentWorkspace = workspaces.find((workspace) => workspace.id === currentWorkspaceId) ?? null
  const workingDiffQuery = useDiffFilesQuery(currentWorkspace?.id ?? '', 'working', Boolean(currentWorkspace && connected))
  const inDiff = view.kind === 'diff' || (view.kind === 'workspace' && view.tab === 'changes')
  const diffWorkspace = inDiff ? workspaces.find((workspace) => workspace.id === view.workspaceId) ?? null : null
  const diffMode: DiffMode = inDiff ? view.mode ?? 'working' : 'working'
  const diffFilesQuery = useDiffFilesQuery(diffWorkspace?.id ?? '', diffMode, Boolean(diffWorkspace && inDiff && connected))
  const diffFiles = diffFilesQuery.data?.files ?? []
  const diffCurrent = inDiff && view.path && view.project ? diffFiles.find((file) => file.project === view.project && file.path === view.path) ?? null : null
  const diffPatchQuery = usePatchQuery(
    inDiff && diffWorkspace && diffCurrent && !diffCurrent.binary
      ? { id: diffWorkspace.id, project: diffCurrent.project, path: diffCurrent.path, mode: diffMode, oldPath: diffCurrent.old_path }
      : null,
    Boolean(diffCurrent)
  )
  const wrap = useDiffUiStore((state) => state.wrap)
  const viewMode = useDiffUiStore((state) => state.viewMode)

  const [search, setSearch] = useState('')
  const [selectedId, setSelectedId] = useState<string>('')
  const inputRef = useRef<HTMLInputElement>(null)

  const statusById = new Map<string, (typeof statusResults)[number] | undefined>()
  workspaces.forEach((workspace, index) => statusById.set(workspace.id, statusResults[index]))
  const orcaTool = agentToolsQuery.data?.tools.find((tool) => tool.id === 'orca') ?? agentToolsQuery.data?.tools[0]
  const recentIds = prefs.recentCommands
  const activeJob = currentWorkspace
    ? jobsQuery.data?.jobs.some(
        (job) =>
          (job.status === 'queued' || job.status === 'running') &&
          (job.workspace === currentWorkspace.reference ||
            job.workspace === currentWorkspace.id ||
            job.workspace === currentWorkspace.name)
      ) === true
    : false

  const items: CommandItem[] = []
  workspaces.forEach((workspace, index) => {
    const status = statusById.get(workspace.id)
    const data = status?.data
    const changes = data ? data.summary.dirty : workspace.projects.reduce((sum, project) => sum + project.changes, 0)
    const hasError = status?.isError
    const dirty = changes > 0 || (data ? data.summary.conflicts > 0 || data.summary.unpushed > 0 : false)
    items.push({
      id: `ws:${workspace.id}`,
      group: 'workspaces',
      title: workspaceTitle(workspace),
      description: `${workspace.reference} ${workspace.branch}`,
      searchText: [
        workspace.reference,
        workspace.name,
        workspace.branch,
        workspace.group ?? '',
        workspace.path,
        ...workspace.projects.flatMap((project) => [project.name, project.branch ?? '', project.base ?? ''])
      ].join(' '),
      shortcutLabel: index < 9 ? `⌘${index + 1}` : undefined,
      badge: hasError ? t('overview.statusUnavailable') : badgeForChanges(t, changes),
      badgeKind: hasError ? 'normal' : dirty ? 'amber' : 'clean',
      dot: hasError ? 'red' : dirty ? 'amber' : status?.isPending ? 'hollow' : 'green',
      run: () => nav.openWorkspace(workspace.id),
      data: { kind: 'workspace', reference: workspace.reference }
    })
  })

  const openDiffItem: CommandItem = {
    id: 'cmd.open-diff',
    group: 'current',
    title: t('palette.cmdOpenDiff'),
    description: workingDiffQuery.data
      ? t('palette.cmdOpenDiffDescStats', {
          count: workingDiffQuery.data.files.length,
          add: workingDiffQuery.data.files.reduce((sum, file) => sum + file.additions, 0),
          del: workingDiffQuery.data.files.reduce((sum, file) => sum + file.deletions, 0)
        })
      : t('palette.cmdOpenDiffDesc'),
    searchText: 'open changes diff reader unstaged 打开 改动 阅读器 未暂存',
    shortcutLabel: '⌘D',
    disabledReason: !connected ? t('palette.reasonDisconnected') : null,
    run: () => {
      if (currentWorkspace) nav.openWorkspaceChanges(currentWorkspace.id, { mode: 'working' })
    }
  }

  const focusDiffItem: CommandItem = {
    id: 'cmd.focus-diff',
    group: 'current',
    title: t('palette.cmdFocusDiff'),
    description: t('palette.cmdFocusDiffDesc'),
    searchText: 'focus reading fullscreen 专注 全屏 阅读 改动',
    shortcutLabel: '⇧⌘D',
    disabledReason: !connected ? t('palette.reasonDisconnected') : null,
    run: () => {
      if (!currentWorkspace) return
      const state = nav.view
      if (state.kind === 'diff' || (state.kind === 'workspace' && state.tab === 'changes')) {
        nav.openDiff(currentWorkspace.id, { mode: state.mode ?? 'working', project: state.project ?? null, path: state.path ?? null })
      } else {
        nav.openDiff(currentWorkspace.id, { mode: 'working' })
      }
    }
  }

  const fetchItem: CommandItem = {
    id: 'cmd.fetch',
    group: 'current',
    title: t('palette.cmdFetch'),
    description: t('palette.cmdFetchDesc'),
    searchText: 'fetch remotes refresh 获取 远端更新 同步',
    shortcutLabel: '⇧⌘R',
    disabledReason: !connected ? t('palette.reasonDisconnected') : null,
    run: async () => {
      if (!currentWorkspace) return
      try {
        const data = await callCore('workspaceStatus', { id: currentWorkspace.id, fetch: true })
        queryClient.setQueryData(queryKeys.status(currentWorkspace.id), data)
        void queryClient.invalidateQueries({ queryKey: ['core', 'snapshot'] })
        void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
        const failed = data.projects.find((project) => project.error)
        if (failed?.error) toast.toast({ kind: 'error', title: t('workspace.railFetchError', { message: failed.error }) })
        else toast.toast({ kind: 'success', title: t('workspace.railFetchDone') })
      } catch (error) {
        const parts = errorParts(error)
        toast.toast({ kind: 'error', title: t('workspace.railFetchError', { message: `${parts.code} · ${parts.message}` }) })
      }
    }
  }

  const attachItem: CommandItem = {
    id: 'cmd.attach',
    group: 'current',
    title: t('palette.cmdAttach'),
    description: t('palette.cmdAttachDesc'),
    searchText: 'attach orca agent tool 附加 代理工具',
    disabledReason: !connected
      ? t('palette.reasonDisconnected')
      : !orcaTool?.available
        ? t('palette.reasonOrcaUnavailable')
        : null,
    run: () => {
      if (currentWorkspace) nav.setAttachWorkspaceId(currentWorkspace.id)
    }
  }

  const addProjectItem: CommandItem = {
    id: 'cmd.add-project',
    group: 'current',
    title: t('palette.cmdAddProject'),
    description: t('palette.cmdAddProjectDesc'),
    searchText: 'add project 添加 项目',
    disabledReason: !connected ? t('palette.reasonDisconnected') : null,
    run: () => {
      if (currentWorkspace) nav.openWizard({ mode: 'add', workspaceId: currentWorkspace.id })
    }
  }

  const removeItem: CommandItem = {
    id: 'cmd.remove',
    group: 'current',
    title: t('palette.cmdRemove'),
    description: t('palette.cmdRemoveDesc'),
    searchText: 'remove delete workspace 移除 删除 工作区',
    disabledReason: !connected ? t('palette.reasonDisconnected') : activeJob ? t('palette.reasonBusy') : null,
    run: () => {
      if (currentWorkspace) nav.setRemoveWorkspaceId(currentWorkspace.id)
    }
  }

  if (currentWorkspace) {
    items.push(openDiffItem, focusDiffItem, fetchItem, attachItem, addProjectItem, removeItem)
  }

  items.push(
    {
      id: 'cmd.new-workspace',
      group: 'global',
      title: t('palette.cmdNewWorkspace'),
      description: t('palette.cmdNewWorkspaceDesc'),
      searchText: 'new create workspace 新建 创建 工作区',
      shortcutLabel: '⌘N',
      disabledReason: !connected ? t('palette.reasonDisconnected') : null,
      run: () => nav.openWizard({ mode: 'create' })
    },
    {
      id: 'cmd.refresh',
      group: 'global',
      title: t('palette.cmdRefresh'),
      description: t('palette.cmdRefreshDesc'),
      searchText: 'refresh reload snapshot 刷新 快照 刷新快照',
      shortcutLabel: '⌘R',
      disabledReason: !connected ? t('palette.reasonDisconnected') : null,
      run: async () => {
        try {
          await core.refreshAll()
          toast.toast({ kind: 'success', title: t('refreshDone') })
        } catch (error) {
          const parts = errorParts(error)
          toast.toast({ kind: 'error', title: t('refreshFailed'), description: `${parts.code} · ${parts.message}` })
        }
      }
    },
    {
      id: 'cmd.settings',
      group: 'global',
      title: t('palette.cmdSettings'),
      description: t('palette.cmdSettingsDesc'),
      searchText: 'settings preferences appearance theme language 设置 外观 主题 语言',
      shortcutLabel: '⌘,',
      run: () => nav.openSettings('appearance')
    },
    {
      id: 'cmd.shortcuts',
      group: 'global',
      title: t('palette.cmdShortcuts'),
      description: t('palette.cmdShortcutsDesc'),
      searchText: 'keyboard shortcuts keys help 键盘 快捷键 帮助',
      shortcutLabel: '?',
      run: () => nav.setShortcutsOpen(true)
    }
  )

  if (inDiff && diffWorkspace) {
    const parsed = diffPatchQuery.data?.parsed
    if (parsed) {
      parsed.hunkRows.forEach((rowIndex, hunkIndex) => {
        const row = parsed.rows[rowIndex]
        if (!row || row.type !== 'hunk') return
        items.push({
          id: `hunk:${diffWorkspace.id}:${diffMode}:${view.project}:${view.path}:${hunkIndex}`,
          group: 'hunks',
          title: t('diff.hunkNav', { index: hunkIndex + 1, count: parsed.hunkRows.length }),
          description: row.hunk.header,
          searchText: `${row.hunk.header} ${row.hunk.section} hunk 改动`,
          data: { kind: 'hunk', header: row.hunk.header },
          run: () => dispatchDiffCommand({ type: 'goto-hunk', index: hunkIndex })
        })
      })
    }
    diffFiles.forEach((file) => {
      items.push({
        id: `file:${diffWorkspace.id}:${diffMode}:${file.project}:${file.path}`,
        group: 'files',
        title: file.path,
        description: `${file.project} +${file.additions} −${file.deletions}`,
        searchText: `${file.project} ${file.path} ${diffMode} file 文件`,
        data: { kind: 'file', project: file.project },
        run: () => nav.setDiffState({ project: file.project, path: file.path })
      })
    })
    const hasFile = Boolean(diffCurrent)
    const fileActions: CommandItem[] = [
      {
        id: 'cmd.prev-hunk',
        group: 'fileActions',
        title: t('palette.cmdPrevHunk'),
        description: t('palette.cmdPrevHunkDesc'),
        searchText: 'previous hunk 上一处 改动 上一处改动',
        shortcutLabel: '⌥↑',
        disabledReason: !hasFile ? t('palette.reasonNoFile') : (parsed?.hunkRows.length ?? 0) === 0 ? t('palette.reasonNoHunks') : null,
        run: () => dispatchDiffCommand({ type: 'prev-hunk' })
      },
      {
        id: 'cmd.next-hunk',
        group: 'fileActions',
        title: t('palette.cmdNextHunk'),
        description: t('palette.cmdNextHunkDesc'),
        searchText: 'next hunk 下一处 改动 下一处改动',
        shortcutLabel: '⌥↓',
        disabledReason: !hasFile ? t('palette.reasonNoFile') : (parsed?.hunkRows.length ?? 0) === 0 ? t('palette.reasonNoHunks') : null,
        run: () => dispatchDiffCommand({ type: 'next-hunk' })
      },
      {
        id: 'cmd.toggle-wrap',
        group: 'fileActions',
        title: t('palette.cmdToggleWrap'),
        description: t('palette.cmdToggleWrapDesc', { state: wrap ? t('diff.wrapOn') : t('diff.wrapOff') }),
        searchText: 'wrap line 自动换行 换行',
        shortcutLabel: '⌥W',
        disabledReason: !hasFile ? t('palette.reasonNoFile') : null,
        run: () => dispatchDiffCommand({ type: 'toggle-wrap' })
      },
      {
        id: 'cmd.toggle-view',
        group: 'fileActions',
        title: t('palette.cmdToggleView'),
        description: t('palette.cmdToggleViewDesc', { state: viewMode === 'split' ? t('diff.splitView') : t('diff.unifiedView') }),
        searchText: 'split unified view 并排 统一 视图',
        disabledReason: !hasFile ? t('palette.reasonNoFile') : null,
        run: () => dispatchDiffCommand({ type: 'toggle-view' })
      },
      {
        id: 'cmd.copy-file-path',
        group: 'fileActions',
        title: t('palette.cmdCopyFilePath'),
        description: diffCurrent ? t('palette.cmdCopyFilePathDesc', { path: `${diffCurrent.project}/${diffCurrent.path}` }) : t('palette.cmdCopyFilePath'),
        searchText: 'copy path 复制 路径',
        disabledReason: !hasFile ? t('palette.reasonNoFile') : null,
        run: () => dispatchDiffCommand({ type: 'copy-path' })
      },
      {
        id: 'cmd.copy-patch',
        group: 'fileActions',
        title: t('palette.cmdCopyPatch'),
        description: t('palette.cmdCopyPatchDesc'),
        searchText: 'copy patch unified diff 复制 patch',
        disabledReason: !hasFile ? t('palette.reasonNoFile') : null,
        run: () => dispatchDiffCommand({ type: 'copy-patch' })
      }
    ]
    items.push(...fileActions)
  }

  const hitItems = new Set(items.map((item) => item.id))
  const enriched = items.map((item) => ({ ...item, recent: recentIds.includes(item.id) && hitItems.has(item.id) }))
  const groups = filterCommands(enriched, search, recentIds)
  const flat = groups.flatMap((group) => group.items)

  useEffect(() => {
    if (flat.length === 0) {
      setSelectedId('')
      return
    }
    if (!flat.some((item) => item.id === selectedId)) setSelectedId(flat[0].id)
  }, [flat, selectedId])

  const selectedItem = flat.find((item) => item.id === selectedId) ?? null
  const currentWorkspaceTitle = currentWorkspace ? workspaceTitle(currentWorkspace) : null
  const metaContext = { workspaces: workspaces.length, diffHunkCount: diffPatchQuery.data?.parsed.hunkRows.length ?? 0, diffFiles: diffFiles.length }

  const execute = (item: CommandItem): void => {
    if (item.disabledReason) return
    nav.setPaletteOpen(false)
    const nextRecent = [item.id, ...prefs.recentCommands.filter((id) => id !== item.id)].slice(0, 8)
    void update({ recentCommands: nextRecent }).catch(() => undefined)
    try {
      const result = item.run?.()
      if (result && typeof (result as Promise<void>).catch === 'function') {
        ;(result as Promise<void>).catch((error) => {
          const parts = errorParts(error)
          toast.toast({ kind: 'error', title: t('unknownError'), description: `${parts.code} · ${parts.message}` })
        })
      }
    } catch (error) {
      const parts = errorParts(error)
      toast.toast({ kind: 'error', title: t('unknownError'), description: `${parts.code} · ${parts.message}` })
    }
  }

  return (
    <Modal
      open={nav.paletteOpen}
      onOpenChange={(open) => nav.setPaletteOpen(open)}
      srTitle={t('palette.searchLabel')}
      className="palette panel-motion"
      overlayClassName="palette-overlay"
      onOpenAutoFocus={(event) => {
        event.preventDefault()
        inputRef.current?.focus()
      }}
    >
      <Command shouldFilter={false} loop value={selectedId} onValueChange={setSelectedId} label={t('palette.searchLabel')} className="palette-command">
        <div className="pal-search">
          <Search size={15} aria-hidden="true" />
          <Command.Input
            ref={inputRef}
            value={search}
            onValueChange={setSearch}
            className="pal-search-input"
            placeholder={t('palette.placeholder')}
            aria-label={t('palette.searchLabel')}
            onKeyDownCapture={(event) => {
              if (isComposingEvent(event.nativeEvent)) event.stopPropagation()
            }}
            onKeyDown={(event) => {
              if (event.nativeEvent.isComposing || event.keyCode === 229) {
                event.stopPropagation()
                return
              }
              if (event.key === 'Escape') {
                event.preventDefault()
                event.stopPropagation()
                nav.setPaletteOpen(false)
              }
            }}
            spellCheck={false}
          />
          <span className="keycap">{t('palette.escHint')}</span>
        </div>
        <Command.List className="pal-body">
          {groups.length === 0 ? (
            <div className="pal-empty" role="status">
              <div className="pe-ico"><FileDiff size={17} aria-hidden="true" /></div>
              <div className="pe-title">{t('palette.emptyTitle')}</div>
              <div className="pe-desc">{t('palette.emptyDesc')}</div>
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                style={{ marginTop: 8 }}
                onClick={() => {
                  setSearch('')
                  inputRef.current?.focus()
                }}
              >
                {t('palette.emptyClear')}
              </button>
            </div>
          ) : (
            groups.map((group) => (
              <Command.Group key={group.group} className="pal-group">
                <div className="pal-group-head">
                  <span>{paletteGroupLabel(t, group.group, currentWorkspaceTitle)}</span>
                  <span className="meta">{paletteGroupMeta(t, group.group, metaContext)}</span>
                </div>
                {group.items.map((item) => (
                  <PaletteRow key={item.id} item={item} selectedId={selectedId} onExecute={execute} />
                ))}
              </Command.Group>
            ))
          )}
        </Command.List>
        <div className="pal-foot">
          <div className="pal-hints">
            <span className="pal-hint"><span className="keycap">↑</span><span className="keycap">↓</span> {t('palette.footerSelect')}</span>
            <span className="pal-hint"><span className="keycap"><CornerDownLeft size={10} aria-hidden="true" /></span> {t('palette.footerOpen')}</span>
            <span className="pal-hint"><span className="keycap">esc</span> {t('palette.footerClose')}</span>
            {selectedItem?.disabledReason ? <span className="pal-reason">{selectedItem.disabledReason}</span> : null}
          </div>
          <span className="pal-meta">
            {t('palette.footerMeta', {
              workspaces: workspaces.length,
              projects: workspaces.reduce((sum, workspace) => sum + workspace.projects.length, 0)
            })}
          </span>
        </div>
      </Command>
    </Modal>
  )
}
