import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import { AlertTriangle, Check, ChevronDown, Columns2, FolderGit2, Maximize2, Minimize2, Rows2, Search, WrapText } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { DiffMode, FileEntry } from '@shared/types'
import { useDiffUiStore } from '../../state/diffUi'
import { useNavigation } from '../../state/navigation'
import { useDiffFilesQuery, usePatchQuery, useSnapshotQuery } from '../../state/queries'
import { errorParts } from '../../lib/api'
import { workspaceTitle } from '../../lib/grouping'
import { buildFileTree } from '../../lib/diff/fileTree'
import { formatClock } from '../../lib/format'
import { useNow } from '../../lib/hooks'
import { languageFromPath } from '../../lib/languages'
import { dispatchDiffCommand } from '../../lib/diffCommands'
import { consumeFocusReturn, markFocusReturn } from '../../lib/focusReturn'
import { DiffTree } from './DiffTree'
import { DiffReader } from './DiffReader'
import { EmptyState, IconButton, Keycap } from '../ui'

const MODES: DiffMode[] = ['working', 'staged', 'base']

function modeLabel(t: (key: string) => string, mode: DiffMode): string {
  return mode === 'working' ? t('diff.modeWorking') : mode === 'staged' ? t('diff.modeStaged') : t('diff.modeBase')
}

export function DiffView({ workspaceId, embedded = false }: { workspaceId: string; embedded?: boolean }): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const now = useNow()
  const nav = useNavigation()
  const snapshotQuery = useSnapshotQuery()
  const workspace = snapshotQuery.data?.workspaces.find((item) => item.id === workspaceId)
  const navView = nav.view
  const diffState = navView.kind === 'diff' ? navView : navView.kind === 'workspace' && navView.tab === 'changes' ? navView : null
  const mode: DiffMode = diffState?.mode ?? 'working'
  const storePath = diffState?.path ?? null
  const storeProject = diffState?.project ?? null

  const workingQuery = useDiffFilesQuery(workspaceId, 'working', Boolean(workspace))
  const stagedQuery = useDiffFilesQuery(workspaceId, 'staged', Boolean(workspace))
  const baseQuery = useDiffFilesQuery(workspaceId, 'base', Boolean(workspace))
  const queries: Record<DiffMode, typeof workingQuery> = { working: workingQuery, staged: stagedQuery, base: baseQuery }
  const currentQuery = queries[mode]
  const modeFiles: FileEntry[] = currentQuery.isError ? [] : (currentQuery.data?.files ?? [])
  const errors: [string, string][] = currentQuery.data?.errors ?? []
  const modeCounts: Record<DiffMode, number | null> = {
    working: workingQuery.data ? workingQuery.data.files.length : null,
    staged: stagedQuery.data ? stagedQuery.data.files.length : null,
    base: baseQuery.data ? baseQuery.data.files.length : null
  }
  const filesLoading = currentQuery.isPending && !currentQuery.isError
  const filesError = currentQuery.isError ? errorParts(currentQuery.error) : null
  const bases = currentQuery.data?.bases ?? []
  const stagedCount = currentQuery.data?.staged ?? 0
  const baseLabels = mode === 'base'
    ? Array.from(new Set(bases.map(({ resolved }) => {
        const name = resolved.ref_name && resolved.ref_name !== resolved.recorded ? `${resolved.recorded}→${resolved.ref_name}` : resolved.recorded
        return `${name}@${resolved.merge_base.slice(0, 12)}`
      })))
    : []
  const baseWarning = mode === 'base' ? (bases.find((item) => item.resolved.warning)?.resolved.warning ?? '') : ''
  const notice = mode === 'base' && baseLabels.length > 0
    ? `${t('diff.baseNotice', { base: baseLabels.join(' · ') })}${baseWarning ? ` · ${baseWarning}` : ''}`
    : mode === 'working' && stagedCount > 0
      ? t('diff.stagedNotice', { count: stagedCount })
      : ''

  const wrap = useDiffUiStore((state) => state.wrap)
  const viewMode = useDiffUiStore((state) => state.viewMode)
  const toggleWrap = useDiffUiStore((state) => state.toggleWrap)
  const toggleView = useDiffUiStore((state) => state.toggleView)
  const [findOpen, setFindOpen] = useState(false)
  const [filterQuery, setFilterQuery] = useState('')
  const [rangeProject, setRangeProject] = useState<string | null>(null)
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set())
  const [selectionByMode, setSelectionByMode] = useState<Partial<Record<DiffMode, { project: string; path: string }>>>(() =>
    storePath && storeProject ? { [mode]: { project: storeProject, path: storePath } } : {}
  )
  const filterRef = useRef<HTMLInputElement>(null)
  const focusButtonRef = useRef<HTMLButtonElement>(null)
  const lastModeRef = useRef<DiffMode>(mode)

  const projectNames = useMemo(() => workspace?.projects.map((project) => project.name) ?? [], [workspace])
  const built = useMemo(
    () => buildFileTree(projectNames, modeFiles, filterQuery, rangeProject),
    [projectNames, modeFiles, filterQuery, rangeProject]
  )
  const visibleFiles = built.visibleFiles
  const visibleKey = visibleFiles.map((file) => `${file.project}:${file.path}`).join('|')
  const filterActive = filterQuery.trim().length > 0 || rangeProject !== null

  useEffect(() => {
    if (lastModeRef.current !== mode) {
      lastModeRef.current = mode
      return
    }
    if (storePath && storeProject) {
      setSelectionByMode((prev) => {
        const current = prev[mode]
        if (current && current.project === storeProject && current.path === storePath) return prev
        return { ...prev, [mode]: { project: storeProject, path: storePath } }
      })
    }
  }, [mode, storePath, storeProject])

  useEffect(() => {
    if (visibleFiles.length === 0) return
    const preferred = selectionByMode[mode]
    const matched = preferred ? visibleFiles.find((file) => file.project === preferred.project && file.path === preferred.path) : undefined
    const stored = storeProject && storePath ? visibleFiles.find((file) => file.project === storeProject && file.path === storePath) : undefined
    const chosen = matched ?? stored ?? visibleFiles[0]
    if (!preferred || !matched) {
      setSelectionByMode((prev) => ({ ...prev, [mode]: { project: chosen.project, path: chosen.path } }))
    }
    if (storeProject !== chosen.project || storePath !== chosen.path) {
      nav.setDiffState({ project: chosen.project, path: chosen.path })
    }
  }, [visibleKey, mode, selectionByMode, storeProject, storePath, nav, visibleFiles])

  const preferred = selectionByMode[mode]
  const storedSelection = storeProject && storePath ? visibleFiles.find((file) => file.project === storeProject && file.path === storePath) : undefined
  const currentFile =
    (preferred ? visibleFiles.find((file) => file.project === preferred.project && file.path === preferred.path) : undefined) ??
    storedSelection ??
    visibleFiles[0] ??
    null

  const patchQuery = usePatchQuery(
    currentFile && !currentFile.binary
      ? { id: workspaceId, project: currentFile.project, path: currentFile.path, mode, oldPath: currentFile.old_path }
      : null,
    Boolean(currentFile && !currentFile.binary)
  )

  const changeMode = useCallback(
    (next: DiffMode) => {
      if (next === mode) return
      setFindOpen(false)
      nav.setDiffState({ mode: next })
    },
    [mode, nav]
  )

  const selectFile = useCallback(
    (project: string, path: string) => {
      setSelectionByMode((prev) => ({ ...prev, [mode]: { project, path } }))
      nav.setDiffState({ project, path })
    },
    [mode, nav]
  )

  const clearFilters = useCallback(() => {
    setFilterQuery('')
    setRangeProject(null)
  }, [])

  const enterFocus = useCallback(() => {
    const project = currentFile?.project ?? storeProject
    const path = currentFile?.path ?? storePath
    nav.openDiff(workspaceId, { mode, project, path })
  }, [currentFile, mode, nav, storePath, storeProject, workspaceId])

  const exitFocus = useCallback(() => {
    markFocusReturn()
    const project = currentFile?.project ?? storeProject
    const path = currentFile?.path ?? storePath
    nav.openWorkspaceChanges(workspaceId, { mode, project, path })
  }, [currentFile, mode, nav, storePath, storeProject, workspaceId])

  useEffect(() => {
    if (!embedded || !consumeFocusReturn()) return
    focusButtonRef.current?.focus()
  }, [embedded])

  useEffect(() => {
    const handler = (event: KeyboardEvent): void => {
      if (event.isComposing || event.keyCode === 229) return
      const target = event.target as HTMLElement | null
      const textEntry = Boolean(
        target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT' || target.isContentEditable)
      )
      const dialogOpen = document.querySelector('[role="dialog"]') !== null
      const mod = event.metaKey || event.ctrlKey
      if (event.key === 'Escape' && !mod && !event.altKey) {
        if (textEntry) return
        if (dialogOpen) return
        if (findOpen) {
          event.preventDefault()
          setFindOpen(false)
          return
        }
        event.preventDefault()
        if (embedded) nav.setWorkspaceTab('overview')
        else exitFocus()
        return
      }
      if (dialogOpen) return
      if (event.altKey && !mod && !event.shiftKey && !textEntry) {
        if (event.code === 'Digit1') {
          event.preventDefault()
          changeMode('working')
          return
        }
        if (event.code === 'Digit2') {
          event.preventDefault()
          changeMode('staged')
          return
        }
        if (event.code === 'Digit3') {
          event.preventDefault()
          changeMode('base')
          return
        }
        if (event.code === 'KeyW') {
          event.preventDefault()
          toggleWrap()
          return
        }
      }
      if (mod && !event.altKey && event.code === 'KeyF') {
        event.preventDefault()
        if (findOpen) {
          setFindOpen(false)
          filterRef.current?.focus()
        } else {
          setFindOpen(true)
        }
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [changeMode, embedded, exitFocus, findOpen, nav, toggleWrap])

  if (!workspace) {
    return (
      <div className="wd-tabpanel">
        <EmptyState
          icon={<FolderGit2 size={19} aria-hidden="true" />}
          title={t('workspace.notFoundTitle')}
          desc={t('workspace.notFoundDesc')}
          action={
            <button type="button" className="btn btn-secondary" onClick={() => nav.navigateOverview()}>
              {t('workspace.notFoundAction')}
            </button>
          }
        />
      </div>
    )
  }

  const additions = modeFiles.reduce((sum, file) => sum + file.additions, 0)
  const deletions = modeFiles.reduce((sum, file) => sum + file.deletions, 0)
  const countsByProject = new Map<string, number>()
  for (const file of modeFiles) countsByProject.set(file.project, (countsByProject.get(file.project) ?? 0) + 1)
  const updatedAt = currentQuery.dataUpdatedAt
  const updatedText = currentQuery.isFetching
    ? t('diff.diffUpdating')
    : updatedAt > 0
      ? now - updatedAt < 45000
        ? t('diff.diffJustUpdated')
        : t('diff.diffUpdatedAt', { time: formatClock(updatedAt, lang) })
      : ''
  const parsed = patchQuery.data?.parsed
  const omitted = parsed?.omitted ?? 0
  const langInfo = currentFile ? languageFromPath(currentFile.path) : null
  const statusLanguage = currentFile?.binary
    ? t('diff.statusBinary')
    : langInfo
      ? t('diff.statusLanguage', { language: langInfo.id === 'plain' ? t('diff.plainText') : langInfo.label })
      : ''

  const cycleMode = (delta: number): void => {
    const index = MODES.indexOf(mode)
    const next = MODES[(index + delta + MODES.length) % MODES.length]
    changeMode(next)
  }

  return (
    <div className={`diff-view ${embedded ? 'embedded' : ''}`}>
      <div className="modebar">
        <button type="button" className="mb-title" onClick={() => nav.openWorkspace(workspace.id)} title={t('workspace.notFoundAction') === '' ? '' : t('diff.workspaceLabel')}>
          {workspaceTitle(workspace)}
        </button>
        <span className="mb-ref">{workspace.reference}</span>
        <span className="mb-div" aria-hidden="true" />
        <div className="seg" role="radiogroup" aria-label={t('diff.modeLabel')}>
          {MODES.map((item) => (
            <button
              key={item}
              type="button"
              role="radio"
              aria-checked={mode === item}
              className={`seg-item ${mode === item ? 'active' : ''}`}
              onClick={() => changeMode(item)}
              onKeyDown={(event) => {
                if (event.nativeEvent.isComposing) return
                if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
                  event.preventDefault()
                  cycleMode(1)
                } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
                  event.preventDefault()
                  cycleMode(-1)
                }
              }}
            >
              {modeLabel(t, item)} <span className="n">{modeCounts[item] === null ? '…' : modeCounts[item]}</span>
            </button>
          ))}
        </div>
        <DropdownMenu.Root>
          <DropdownMenu.Trigger asChild>
            <button type="button" className="scope-btn">
              <span>{rangeProject ?? t('diff.scopeAll')}</span>
              <ChevronDown size={12} aria-hidden="true" />
            </button>
          </DropdownMenu.Trigger>
          <DropdownMenu.Portal>
            <DropdownMenu.Content className="menu-content" align="start" sideOffset={6}>
              <DropdownMenu.Item className="menu-item" onSelect={() => setRangeProject(null)}>
                <span className="mi-check" aria-hidden="true">{rangeProject === null ? <Check size={12} /> : null}</span>
                {t('diff.scopeAll')}
                <span className="mi-hint">{modeFiles.length}</span>
              </DropdownMenu.Item>
              {(workspace.projects.map((project) => project.name).filter((name, index, list) => list.indexOf(name) === index)).map((name) => (
                <DropdownMenu.Item key={name} className="menu-item" onSelect={() => setRangeProject(name)}>
                  <span className="mi-check" aria-hidden="true">{rangeProject === name ? <Check size={12} /> : null}</span>
                  {name}
                  <span className="mi-hint">{countsByProject.get(name) ?? 0}</span>
                </DropdownMenu.Item>
              ))}
            </DropdownMenu.Content>
          </DropdownMenu.Portal>
        </DropdownMenu.Root>
        <div className="mb-right">
          <span>{updatedText}</span>
          <span className="stat">
            {modeFiles.length > 0 ? (
              <>
                {t('diff.filesCount', { n: modeFiles.length })}{' '}
                <span className="add">+{additions}</span> <span className="del">−{deletions}</span>
              </>
            ) : null}
          </span>
          <IconButton label={t('diff.findOpen')} tooltip={t('diff.findOpen')} className={findOpen ? 'on' : ''} disabled={!currentFile || currentFile.binary} onClick={() => setFindOpen(true)}>
            <Search size={14} aria-hidden="true" />
          </IconButton>
          <IconButton label={wrap ? t('diff.wrapOn') : t('diff.wrapOff')} tooltip={t('diff.toggleWrap')} className={wrap ? 'on' : ''} onClick={toggleWrap}>
            <WrapText size={14} aria-hidden="true" />
          </IconButton>
          <IconButton label={viewMode === 'split' ? t('diff.splitView') : t('diff.unifiedView')} tooltip={t('diff.toggleSplit')} onClick={toggleView}>
            {viewMode === 'split' ? <Columns2 size={14} aria-hidden="true" /> : <Rows2 size={14} aria-hidden="true" />}
          </IconButton>
          <button
            ref={focusButtonRef}
            type="button"
            className="df-focus-btn"
            onClick={embedded ? enterFocus : exitFocus}
            title={embedded ? t('diff.focusEnterTooltip') : t('diff.focusExitTooltip')}
            aria-keyshortcuts={embedded ? 'Shift+Meta+D' : 'Escape'}
          >
            {embedded ? <Maximize2 size={13} aria-hidden="true" /> : <Minimize2 size={13} aria-hidden="true" />}
            <span>{embedded ? t('diff.focusEnter') : t('diff.focusExit')}</span>
          </button>
        </div>
      </div>

      {notice ? <div className="df-notice" role="status">{notice}</div> : null}
      {errors.length > 0 ? (
        <div className="df-errors" role="alert">
          <div className="df-errors-head">
            <AlertTriangle size={13} aria-hidden="true" />
            <span>{t('diff.partialErrors', { count: errors.length })}</span>
            <button type="button" className="link-btn" onClick={() => void currentQuery.refetch()}>{t('diff.filesRetry')}</button>
          </div>
          {errors.slice(0, 4).map(([project, message], index) => (
            <div className="df-error-row" key={`${project}-${index}`}>
              <span className="mono">{project}</span> · {message}
            </div>
          ))}
          {errors.length > 4 ? <div className="df-error-row">{t('diff.moreErrors', { n: errors.length - 4 })}</div> : null}
        </div>
      ) : null}
      <div className="diff-body">
        <DiffTree
          workspace={workspace}
          modeFiles={currentQuery.data?.files}
          errors={errors}
          filesLoading={filesLoading}
          filesError={filesError}
          onRetryFiles={() => void currentQuery.refetch()}
          filterQuery={filterQuery}
          onFilterChange={setFilterQuery}
          filterRef={filterRef}
          rangeProject={rangeProject}
          selectedKey={currentFile ? `${currentFile.project}:${currentFile.path}` : null}
          onSelectFile={selectFile}
          collapsed={collapsed}
          onCollapsedChange={setCollapsed}
          onClearFilters={clearFilters}
        />
        <DiffReader
          workspace={workspace}
          mode={mode}
          onModeChange={changeMode}
          currentFile={currentFile}
          files={modeFiles}
          errors={errors}
          visibleFiles={visibleFiles}
          modeFilesLoading={filesLoading}
          modeFilesError={filesError}
          onRetryFiles={() => void currentQuery.refetch()}
          modeCounts={modeCounts}
          patchQuery={patchQuery}
          onSelectFile={selectFile}
          wrap={wrap}
          onToggleWrap={toggleWrap}
          viewMode={viewMode}
          onToggleView={toggleView}
          findOpen={findOpen}
          onFindOpenChange={setFindOpen}
          filterActive={filterActive}
          onClearFilters={clearFilters}
          treeFilterRef={filterRef}
        />
      </div>

      <div className="df-status">
        <div className="grp">
          <button type="button" className="status-hunk" onClick={() => dispatchDiffCommand({ type: 'prev-hunk' })} aria-label={t('diff.previousHunk')}>
            <Keycap>⌥↑</Keycap>
          </button>
          <button type="button" className="status-hunk" onClick={() => dispatchDiffCommand({ type: 'next-hunk' })} aria-label={t('diff.nextHunk')}>
            <Keycap>⌥↓</Keycap>
          </button>
          <span className="mid">{t('diff.statusFooterHint')}</span>
        </div>
        <span className="mid">{parsed ? (omitted > 0 ? t('diff.statusOmitted', { count: omitted }) : t('diff.statusNoOmitted')) : ''}</span>
        <div className="grp">
          <span>{statusLanguage}</span>
        </div>
      </div>
    </div>
  )
}
