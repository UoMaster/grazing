import { useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject } from 'react'
import { Keyboard, Plus, Search, Settings, X } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { WorkspaceDetails } from '@shared/types'
import { useCore } from '../state/coreContext'
import { usePrefs } from '../state/prefs'
import { useNavigation } from '../state/navigation'
import { useStatusQueries, useSnapshotQuery, useUsageQuery } from '../state/queries'
import { useToast } from '../state/toasts'
import { groupWorkspaces, workspaceTitle } from '../lib/grouping'
import { formatBytes, formatClock } from '../lib/format'
import { errorParts } from '../lib/api'
import { BrandMark } from './BrandMark'
import { Keycap } from './ui'

const MIN_WIDTH = 200
const MAX_WIDTH = 320

function matchesQuery(workspace: WorkspaceDetails, query: string): boolean {
  if (!query) return true
  const needle = query.trim().toLowerCase()
  if (!needle) return true
  const fields = [
    workspace.intent ?? '',
    workspace.reference,
    workspace.name,
    workspace.branch,
    workspace.group ?? '',
    ...workspace.projects.flatMap((project) => [project.name, project.branch ?? '', project.base ?? ''])
  ]
  return fields.some((field) => field.toLowerCase().includes(needle))
}

export function Sidebar({ filterRef }: { filterRef: RefObject<HTMLInputElement | null> }): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const core = useCore()
  const { prefs, update } = usePrefs()
  const nav = useNavigation()
  const toast = useToast()
  const connected = core.status === 'connected'
  const [query, setQuery] = useState('')
  const [width, setWidth] = useState(prefs.sidebarWidth)
  const [dragging, setDragging] = useState(false)
  const [focusedId, setFocusedId] = useState<string | null>(null)
  const rowRefs = useRef(new Map<string, HTMLButtonElement>())

  const snapshotQuery = useSnapshotQuery()
  const ordered = useMemo(() => snapshotQuery.data?.workspaces ?? [], [snapshotQuery.data])
  const statusResults = useStatusQueries(ordered.map((workspace) => workspace.id))
  const usageQuery = useUsageQuery()
  const statusById = new Map<string, (typeof statusResults)[number] | undefined>()
  ordered.forEach((workspace, index) => statusById.set(workspace.id, statusResults[index]))
  const visible = ordered.filter((workspace) => matchesQuery(workspace, query))
  const groups = groupWorkspaces(visible)

  const commitWidth = async (next: number): Promise<void> => {
    try {
      await update({ sidebarWidth: next })
    } catch (error) {
      const parts = errorParts(error)
      toast.toast({ kind: 'error', title: t('toolbar.settingsFailed'), description: `${parts.code} · ${parts.message}` })
      setWidth(prefs.sidebarWidth)
    }
  }

  const startDrag = (event: PointerEvent<HTMLDivElement>): void => {
    if (event.button !== 0) return
    event.preventDefault()
    const startX = event.clientX
    const startWidth = width
    let latest = width
    setDragging(true)
    const onMove = (moveEvent: globalThis.PointerEvent): void => {
      latest = Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, Math.round(startWidth + moveEvent.clientX - startX)))
      setWidth(latest)
    }
    const onUp = (): void => {
      window.removeEventListener('pointermove', onMove)
      window.removeEventListener('pointerup', onUp)
      setDragging(false)
      void commitWidth(latest)
    }
    window.addEventListener('pointermove', onMove)
    window.addEventListener('pointerup', onUp)
  }

  const resizeByKey = (event: KeyboardEvent<HTMLDivElement>): void => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
    event.preventDefault()
    const delta = event.key === 'ArrowLeft' ? -8 : 8
    const next = Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, width + delta))
    setWidth(next)
    void commitWidth(next)
  }

  const focusRow = (id: string): void => {
    setFocusedId(id)
    const element = rowRefs.current.get(id)
    element?.focus()
  }

  const handleRowKey = (event: KeyboardEvent<HTMLButtonElement>, index: number): void => {
    if (event.nativeEvent.isComposing) return
    const key = event.key
    let nextIndex: number | null = null
    if (key === 'ArrowDown' || key === 'j') nextIndex = Math.min(visible.length - 1, index + 1)
    else if (key === 'ArrowUp' || key === 'k') nextIndex = Math.max(0, index - 1)
    else if (key === 'Home' || key === 'g') nextIndex = 0
    else if (key === 'End' || key === 'G') nextIndex = visible.length - 1
    if (nextIndex !== null) {
      event.preventDefault()
      const target = visible[nextIndex]
      if (target) focusRow(target.id)
      return
    }
    if (key === 'Enter' || key === ' ') {
      event.preventDefault()
      const target = visible[index]
      if (target) nav.openWorkspace(target.id)
    }
  }

  const activeId = nav.activeWorkspaceId ?? ordered[0]?.id ?? null
  const tabbableId = focusedId && visible.some((workspace) => workspace.id === focusedId) ? focusedId : (activeId && visible.some((w) => w.id === activeId) ? activeId : visible[0]?.id ?? null)
  const usage = usageQuery.data
  const lastResponse = core.lastResponseAt ?? core.stream.lastResponseAt ?? core.diagnostics?.lastResponseAt ?? null

  return (
    <aside className="sidebar" style={{ width, flexBasis: width, ['--sidebar-width' as string]: `${width}px` }} aria-label={t('sidebar.workspaceList')}>
      <div className="lights" aria-hidden="true" />
      <div className="brand-row">
        <div className="brand">
          <BrandMark />
          <span className="brand-name">grazing</span>
        </div>
        <button
          type="button"
          className="icon-btn subtle"
          aria-label={t('sidebar.newWorkspace')}
          title={t('sidebar.newWorkspace')}
          disabled={!connected}
          onClick={() => nav.openWizard({ mode: 'create' })}
        >
          <Plus size={15} aria-hidden="true" />
        </button>
      </div>
      <div className={`side-search ${connected ? '' : 'off'}`}>
        <Search size={13} aria-hidden="true" />
        <input
          ref={filterRef}
          type="search"
          value={query}
          disabled={!connected}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.nativeEvent.isComposing) return
            if (event.key === 'Escape') {
              event.preventDefault()
              if (query) setQuery('')
              else filterRef.current?.blur()
            }
          }}
          placeholder={t('sidebar.filterPlaceholder')}
          aria-label={t('sidebar.filterLabel')}
          spellCheck={false}
        />
        {query ? (
          <button type="button" className="clear-btn" aria-label={t('sidebar.clearFilter')} onClick={() => setQuery('')}>
            <X size={12} aria-hidden="true" />
          </button>
        ) : (
          <Keycap>/</Keycap>
        )}
      </div>

      {!connected ? (
        <div className="side-scroll">
          <div className="side-offline">
            <span className="ico" aria-hidden="true">
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
                <path d="M9 7H7a5 5 0 0 0 0 10h3" />
                <path d="M15 7h2a5 5 0 0 1 0 10h-3" />
                <path d="m4 4 16 16" />
              </svg>
            </span>
            <div>
              <div className="t">{t('sidebar.offlineTitle')}</div>
              <div className="d">{t('sidebar.offlineDesc')}</div>
            </div>
          </div>
        </div>
      ) : (
        <div className="side-scroll" role="listbox" aria-label={t('sidebar.workspaceList')}>
          {visible.length === 0 && query ? (
            <div className="side-empty" role="status">
              <div className="t">{t('sidebar.noMatchesTitle')}</div>
              <div className="d">{t('sidebar.noMatchesDesc')}</div>
              <button type="button" className="btn btn-secondary" onClick={() => setQuery('')}>
                {t('sidebar.clearFilter')}
              </button>
            </div>
          ) : visible.length === 0 ? (
            <div className="side-empty">
              <div className="t">{t('overview.emptyTitle')}</div>
              <div className="d">{t('overview.emptyDesc')}</div>
            </div>
          ) : (
            groups.map((group) => (
              <div key={group.key || '__ungrouped'} role="group" aria-label={group.label ?? t('sidebar.ungrouped')}>
                <div className="group-head">
                  <span>{group.label ?? t('sidebar.ungrouped')}</span>
                  <span className="count">{group.items.length}</span>
                </div>
                {group.items.map((workspace) => {
                  const index = visible.indexOf(workspace)
                  const status = statusById.get(workspace.id)
                  const data = status?.data
                  const changes = data ? data.summary.dirty : workspace.projects.reduce((sum, project) => sum + project.changes, 0)
                  const hasError = status?.isError || data?.projects.some((project) => project.error)
                  const conflicts = data?.summary.conflicts ?? 0
                  const unpushed = data?.summary.unpushed ?? 0
                  const dot = hasError ? 'red' : conflicts > 0 || changes > 0 || unpushed > 0 ? 'amber' : status?.isPending ? 'hollow' : 'green'
                  const badge = hasError
                    ? { text: t('overview.statusUnavailable'), cls: 'red' }
                    : changes > 0
                      ? { text: t('overview.changeFiles', { count: changes }), cls: 'amber' }
                      : { text: t('sidebar.clean'), cls: '' }
                  const active = workspace.id === activeId
                  return (
                    <button
                      key={workspace.id}
                      ref={(element) => {
                        if (element) rowRefs.current.set(workspace.id, element)
                        else rowRefs.current.delete(workspace.id)
                      }}
                      type="button"
                      role="option"
                      aria-selected={active}
                      tabIndex={workspace.id === tabbableId ? 0 : -1}
                      className={`ws-row ${active ? 'active' : ''}`}
                      onClick={() => {
                        setFocusedId(workspace.id)
                        nav.openWorkspace(workspace.id)
                      }}
                      onKeyDown={(event) => handleRowKey(event, index)}
                    >
                      <span className={`ws-dot ${dot}`} aria-hidden="true" />
                      <span className="ws-main">
                        <span className="ws-top">
                          <span className="ws-intent">{workspaceTitle(workspace)}</span>
                        </span>
                        <span className="ws-sub">
                          <span className="ws-branch">{workspace.branch}</span>
                          <span className={`ws-badge ${badge.cls}`}>{badge.text}</span>
                        </span>
                      </span>
                    </button>
                  )
                })}
              </div>
            ))
          )}
        </div>
      )}

      <div className="side-foot">
        <button type="button" className="foot-link" onClick={() => nav.openSettings('appearance')}>
          <Settings size={14} aria-hidden="true" />
          <span>{t('sidebar.settings')}</span>
          <Keycap>⌘,</Keycap>
        </button>
        <button type="button" className="foot-link" onClick={() => nav.setShortcutsOpen(true)}>
          <Keyboard size={14} aria-hidden="true" />
          <span>{t('sidebar.shortcuts')}</span>
          <Keycap>?</Keycap>
        </button>
        <div className="foot-divider" />
        {connected ? (
          <>
            <div className="core-state">
              <span className="dot green" aria-hidden="true" />
              <span>{t('sidebar.coreConnected', { version: core.info?.version ?? '—' })}</span>
            </div>
            <div className="usage-line">
              <span>{t('sidebar.usage', { size: usage ? formatBytes(usage.disk.total) : '—' })}</span>
              <span>{t('sidebar.coreRss', { size: usage ? formatBytes(usage.runtime.rss) : '—' })}</span>
            </div>
          </>
        ) : (
          <>
            <div className="core-state">
              <span className="dot amber" aria-hidden="true" />
              <span>{core.status === 'booting' ? t('sidebar.coreConnecting') : t('sidebar.coreDisconnected')}</span>
            </div>
            <div className="usage-line">
              <span>{t('sidebar.lastResponse', { time: lastResponse ? formatClock(lastResponse, lang) : '—' })}</span>
              <span>{t('sidebar.retrying')}</span>
            </div>
          </>
        )}
      </div>
      <div
        className={`sidebar-resize ${dragging ? 'dragging' : ''}`}
        role="separator"
        aria-orientation="vertical"
        aria-label={t('sidebar.resizeHandle')}
        aria-valuemin={MIN_WIDTH}
        aria-valuemax={MAX_WIDTH}
        aria-valuenow={width}
        tabIndex={0}
        onPointerDown={startDrag}
        onKeyDown={resizeByKey}
      />
    </aside>
  )
}
