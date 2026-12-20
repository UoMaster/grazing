import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import { AlertTriangle, ChevronDown } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { ProjectDetails, ProjectStatus, WorkspaceDetails } from '@shared/types'
import type { OverviewSort, StatusEntry } from '../../lib/overview'
import { formatRelative, shortHash } from '../../lib/format'
import { workspaceTitle } from '../../lib/grouping'

interface OverviewTableProps {
  workspaces: WorkspaceDetails[]
  statuses: Map<string, StatusEntry>
  selectedId: string | null
  collapsed: Set<string>
  onToggleGroup: (id: string) => void
  onSelect: (id: string) => void
  onOpen: (id: string) => void
  onRetryStatus: (id: string) => void
  sort: OverviewSort
  onSortChange: (sort: OverviewSort) => void
  now: number
  coreVersion: string
}

interface FocusRow {
  key: string
  workspaceId: string
}

export function OverviewTable(props: OverviewTableProps): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const { workspaces, statuses, selectedId, collapsed } = props
  const [focusKey, setFocusKey] = useState<string | null>(null)
  const rowRefs = useRef(new Map<string, HTMLDivElement>())

  const focusRows = useMemo<FocusRow[]>(() => {
    const rows: FocusRow[] = []
    for (const workspace of workspaces) {
      rows.push({ key: `g:${workspace.id}`, workspaceId: workspace.id })
      if (!collapsed.has(workspace.id)) {
        for (const project of workspace.projects) {
          rows.push({ key: `p:${workspace.id}:${project.name}`, workspaceId: workspace.id })
        }
      }
    }
    return rows
  }, [workspaces, collapsed])

  useEffect(() => {
    if (focusRows.length === 0) {
      setFocusKey(null)
      return
    }
    if (!focusKey || !focusRows.some((row) => row.key === focusKey)) {
      const preferred = focusRows.find((row) => row.key === `g:${selectedId}`) ?? focusRows[0]
      setFocusKey(preferred.key)
    }
  }, [focusRows, focusKey, selectedId])

  const moveFocus = (key: string): void => {
    setFocusKey(key)
    const element = rowRefs.current.get(key)
    element?.focus()
    const row = focusRows.find((item) => item.key === key)
    if (row) props.onSelect(row.workspaceId)
  }

  const handleRowKey = (event: KeyboardEvent<HTMLDivElement>, row: FocusRow): void => {
    if (event.nativeEvent.isComposing) return
    const key = event.key
    const index = focusRows.findIndex((item) => item.key === row.key)
    if (key === 'ArrowDown' || key === 'j') {
      event.preventDefault()
      if (index >= 0 && index + 1 < focusRows.length) moveFocus(focusRows[index + 1].key)
      return
    }
    if (key === 'ArrowUp' || key === 'k') {
      event.preventDefault()
      if (index > 0) moveFocus(focusRows[index - 1].key)
      return
    }
    if (key === 'Home' || key === 'g') {
      event.preventDefault()
      if (focusRows[0]) moveFocus(focusRows[0].key)
      return
    }
    if (key === 'End' || key === 'G') {
      event.preventDefault()
      if (focusRows.length > 0) moveFocus(focusRows[focusRows.length - 1].key)
      return
    }
    if (key === 'Enter') {
      event.preventDefault()
      props.onOpen(row.workspaceId)
      return
    }
    if (key === ' ') {
      event.preventDefault()
      props.onSelect(row.workspaceId)
    }
  }

  const sortHeader = (target: OverviewSort) => {
    props.onSortChange(props.sort === target ? 'default' : target)
  }

  const tabbableKey = focusKey ?? focusRows[0]?.key ?? null
  let rowIndex = 2

  return (
    <div className="ws-table">
      <div role="grid" aria-label={t('overview.tableLabel')} aria-rowcount={1 + focusRows.length + workspaces.filter((w) => statuses.get(w.id)?.isError && !collapsed.has(w.id)).length} aria-colcount={6}>
        <div className="t-grid t-head" role="row" aria-rowindex={1}>
          <div role="columnheader">{t('overview.colProject')}</div>
          <div role="columnheader" className="r" aria-sort={props.sort === 'changes' ? 'descending' : 'none'}>
            <button type="button" title={t('overview.sortChanges')} onClick={() => sortHeader('changes')}>
              {t('overview.colChanges')}
              {props.sort === 'changes' ? <span className="sort-arrow" aria-hidden="true">↓</span> : null}
            </button>
          </div>
          <div role="columnheader" className="r" aria-sort={props.sort === 'behind' ? 'descending' : 'none'}>
            <button type="button" title={t('overview.sortBehind')} onClick={() => sortHeader('behind')}>
              {t('overview.colSync')}
              {props.sort === 'behind' ? <span className="sort-arrow" aria-hidden="true">↓</span> : null}
            </button>
          </div>
          <div role="columnheader" className="r">{t('overview.colUnpushed')}</div>
          <div role="columnheader" className="r">{t('overview.colConflicts')}</div>
          <div role="columnheader" aria-sort={props.sort === 'updated' ? 'descending' : 'none'} style={{ paddingLeft: 4 }}>
            <button type="button" title={t('overview.sortUpdated')} onClick={() => sortHeader('updated')}>
              {t('overview.colLastCommit')}
              {props.sort === 'updated' ? <span className="sort-arrow" aria-hidden="true">↓</span> : null}
            </button>
          </div>
        </div>

        {workspaces.map((workspace) => {
          const entry = statuses.get(workspace.id)
          const status = entry?.data
          const loading = !status && !entry?.isError
          const isCollapsed = collapsed.has(workspace.id)
          const selected = workspace.id === selectedId
          const groupKey = `g:${workspace.id}`
          const snapshotChanges = workspace.projects.reduce((sum, project) => sum + project.changes, 0)
          const changes = status ? status.summary.dirty : snapshotChanges
          const dirty = changes > 0 || (status ? status.summary.conflicts > 0 || status.summary.unpushed > 0 : false)
          const behind = status?.summary.behind ?? 0
          const ahead = status?.summary.ahead ?? 0
          const conflicts = status?.summary.conflicts ?? 0
          const unpushed = status?.summary.unpushed ?? 0
          const groupRowIndex = rowIndex
          rowIndex += 1
          const groupContent = (
            <div className="group-row-cell">
              <button
                type="button"
                className="group-chev"
                aria-label={isCollapsed ? t('diff.expandAll') : t('diff.collapseAll')}
                aria-expanded={!isCollapsed}
                tabIndex={-1}
                onClick={(event) => {
                  event.stopPropagation()
                  props.onToggleGroup(workspace.id)
                }}
              >
                <ChevronDown size={13} aria-hidden="true" />
              </button>
              <span className="group-intent">{workspaceTitle(workspace)}</span>
              <span className="group-ref">{workspace.reference}</span>
              <div className="group-right">
                {loading ? (
                  <span className="stat">{t('overview.groupLoading')}</span>
                ) : entry?.isError ? (
                  <span className="stat" style={{ color: 'var(--red)' }}>
                    <span className="dot red" aria-hidden="true" />
                    {t('overview.groupError')}
                  </span>
                ) : (
                  <>
                    <span className={`stat ${dirty ? 'amber' : ''}`}>
                      <span className={`dot ${dirty ? 'amber' : 'green'}`} aria-hidden="true" />
                      {changes > 0 ? t('overview.changeFiles', { count: changes }) : t('overview.clean')}
                    </span>
                    {conflicts > 0 ? (
                      <>
                        <span className="g-dot" aria-hidden="true" />
                        <span style={{ color: 'var(--red)' }}>{t('overview.colConflicts')} {conflicts}</span>
                      </>
                    ) : null}
                    {unpushed > 0 ? (
                      <>
                        <span className="g-dot" aria-hidden="true" />
                        <span style={{ color: 'var(--amber)' }}>{t('overview.colUnpushed')} {unpushed}</span>
                      </>
                    ) : null}
                    {behind > 0 ? (
                      <>
                        <span className="g-dot" aria-hidden="true" />
                        <span>{t('overview.behindShort', { n: behind })}</span>
                      </>
                    ) : changes === 0 && conflicts === 0 && unpushed === 0 && ahead === 0 ? (
                      <>
                        <span className="g-dot" aria-hidden="true" />
                        <span style={{ color: 'var(--green)' }}>{t('overview.colSync')}</span>
                      </>
                    ) : null}
                    <span className="g-dot" aria-hidden="true" />
                    <span>{t('overview.groupProjects', { n: workspace.projects.length })}</span>
                  </>
                )}
              </div>
            </div>
          )
          return (
            <div key={workspace.id} role="rowgroup">
              <div
                ref={(element) => {
                  if (element) rowRefs.current.set(groupKey, element)
                  else rowRefs.current.delete(groupKey)
                }}
                role="row"
                aria-rowindex={groupRowIndex}
                aria-selected={selected}
                tabIndex={groupKey === tabbableKey ? 0 : -1}
                className={`group-row ${selected ? 'current' : ''} ${isCollapsed ? 'collapsed' : ''}`}
                onClick={() => {
                  setFocusKey(groupKey)
                  props.onSelect(workspace.id)
                }}
                onDoubleClick={() => props.onOpen(workspace.id)}
                onFocus={() => {
                  setFocusKey(groupKey)
                  props.onSelect(workspace.id)
                }}
                onKeyDown={(event) => handleRowKey(event, { key: groupKey, workspaceId: workspace.id })}
              >
                <div role="gridcell" aria-colspan={6}>
                  {groupContent}
                </div>
              </div>
              {!isCollapsed && entry?.isError ? (
                <div className="group-error-row" role="row" aria-rowindex={rowIndex++}>
                  <div role="gridcell" aria-colspan={6} style={{ display: 'flex', alignItems: 'center', gap: 8, width: '100%' }}>
                    <AlertTriangle size={13} aria-hidden="true" />
                    <span className="grow">
                      {t('overview.statusErrorTitle')}
                      {entry.data ? '' : ''}
                    </span>
                    <button type="button" className="btn btn-secondary btn-sm" onClick={() => props.onRetryStatus(workspace.id)}>
                      {t('overview.rowRetry')}
                    </button>
                  </div>
                </div>
              ) : null}
              {!isCollapsed
                ? workspace.projects.map((project) => {
                    const projectStatus = status?.projects.find((item) => item.name === project.name)
                    const projectKey = `p:${workspace.id}:${project.name}`
                    const rowIdx = rowIndex
                    rowIndex += 1
                    return (
                      <ProjectRow
                        key={projectKey}
                        rowRef={(element) => {
                          if (element) rowRefs.current.set(projectKey, element)
                          else rowRefs.current.delete(projectKey)
                        }}
                        workspace={workspace}
                        project={project}
                        status={projectStatus}
                        loading={loading}
                        selected={selected}
                        tabbable={projectKey === tabbableKey}
                        rowIndex={rowIdx}
                        now={props.now}
                        lang={lang}
                        onSelect={() => {
                          setFocusKey(projectKey)
                          props.onSelect(workspace.id)
                        }}
                        onOpen={() => props.onOpen(workspace.id)}
                        onKeyDown={(event) => handleRowKey(event, { key: projectKey, workspaceId: workspace.id })}
                      />
                    )
                  })
                : null}
            </div>
          )
        })}
      </div>
      <div className="table-foot">
        <span>{t('overview.tableFootNote')}</span>
        <span className="foot-right">{t('overview.tableFootSource', { version: props.coreVersion })}</span>
      </div>
    </div>
  )
}

interface ProjectRowProps {
  rowRef: (element: HTMLDivElement | null) => void
  workspace: WorkspaceDetails
  project: ProjectDetails
  status: ProjectStatus | undefined
  loading: boolean
  selected: boolean
  tabbable: boolean
  rowIndex: number
  now: number
  lang: string
  onSelect: () => void
  onOpen: () => void
  onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void
}

function ProjectRow(props: ProjectRowProps): React.JSX.Element {
  const { t } = useTranslation()
  const { project, status, loading } = props
  const present = status ? status.present : project.present
  const dirtyCount = status ? status.dirty : project.changes
  const error = status?.error ?? null
  const baseError = status?.base_error ?? null
  const commit = status?.last_commit ?? null
  const subParts: string[] = []
  if (status) {
    if (status.unstaged > 0) subParts.push(t('overview.unstagedShort', { n: status.unstaged }))
    if (status.staged > 0) subParts.push(t('overview.stagedShort', { n: status.staged }))
    if (status.untracked > 0) subParts.push(t('overview.untrackedShort', { n: status.untracked }))
  }
  const ahead = status?.ahead ?? null
  const behind = status?.behind ?? null
  return (
    <div
      ref={props.rowRef}
      role="row"
      aria-rowindex={props.rowIndex}
      tabIndex={props.tabbable ? 0 : -1}
      className={`t-grid t-row ${props.selected ? 'selected' : ''}`}
      onClick={props.onSelect}
      onDoubleClick={props.onOpen}
      onFocus={props.onSelect}
      onKeyDown={props.onKeyDown}
    >
      <div role="gridcell">
        <div className="pj-name">{project.name}</div>
        <div className="pj-base" title={baseError ?? project.base ?? ''}>
          <span className="bk">{t('overview.baseLabel')}</span>
          <span className="mono">{project.base ?? '—'}</span>
        </div>
      </div>
      <div role="gridcell" className="r">
        {loading ? (
          <span className="skeleton skeleton-line" style={{ display: 'inline-block', width: 52 }} />
        ) : !present ? (
          <div className="cell-main c-muted">{t('overview.missingWorktree')}</div>
        ) : dirtyCount > 0 ? (
          <>
            <div className="cell-main c-amber">{t('overview.changeFiles', { count: dirtyCount })}</div>
            {subParts.length > 0 ? <div className="cell-sub">{subParts.join(' · ')}</div> : null}
          </>
        ) : (
          <>
            <div className="cell-main c-muted">{t('overview.clean')}</div>
            {error ? <div className="cell-sub c-red truncate" title={error}>{error}</div> : null}
          </>
        )}
      </div>
      <div role="gridcell" className="r">
        {loading || !status ? (
          <span className="skeleton skeleton-line" style={{ display: 'inline-block', width: 64 }} />
        ) : (
          <div className="sync-line">
            <span className={`up ${ahead && ahead > 0 ? 'warn' : ''}`}>↑ {ahead ?? '—'}</span>&nbsp;&nbsp;
            <span className={`down ${behind && behind > 0 ? 'warn' : ''}`}>↓ {behind ?? '—'}</span>
          </div>
        )}
      </div>
      <div role="gridcell" className="r">
        {loading || !status ? (
          <span className="skeleton skeleton-line" style={{ display: 'inline-block', width: 16 }} />
        ) : (
          <span className={`num-cell ${(status.unpushed ?? 0) > 0 ? 'warn' : ''}`}>{status.unpushed ?? '—'}</span>
        )}
      </div>
      <div role="gridcell" className="r">
        {loading || !status ? (
          <span className="skeleton skeleton-line" style={{ display: 'inline-block', width: 16 }} />
        ) : (
          <span className={`num-cell ${status.conflicts > 0 ? 'warn' : ''}`} style={status.conflicts > 0 ? { color: 'var(--red)' } : undefined}>
            {status.conflicts}
          </span>
        )}
      </div>
      <div role="gridcell" className="commit-cell">
        {loading ? (
          <span className="skeleton skeleton-line" style={{ display: 'block', width: '70%' }} />
        ) : commit ? (
          <>
            <div className="cm-subject" title={commit.subject}>{commit.subject}</div>
            <div className="cm-meta">
              <span className="hash">{shortHash(commit.hash)}</span> · {formatRelative(commit.timestamp, props.now, props.lang, t)}
            </div>
          </>
        ) : (
          <>
            <div className="cm-subject c-muted">{baseError ? t('overview.groupError') : t('overview.commitNone')}</div>
            {baseError ? <div className="cm-meta c-red truncate" title={baseError}>{baseError}</div> : null}
          </>
        )}
      </div>
    </div>
  )
}
