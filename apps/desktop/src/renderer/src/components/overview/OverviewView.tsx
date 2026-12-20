import { useEffect, useMemo, useRef, useState } from 'react'
import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import { AlertTriangle, ChevronDown, Check, FolderGit2, Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useCore } from '../../state/coreContext'
import { useNavigation } from '../../state/navigation'
import { useSnapshotQuery, useStatusQueries, useUsageQuery } from '../../state/queries'
import {
  computeMetrics,
  filterWorkspaces,
  isWorkspaceDirty,
  latestStatusUpdate,
  sortWorkspaces,
  type OverviewFilter,
  type OverviewSort,
  type StatusEntry
} from '../../lib/overview'
import { formatBytes, formatClock } from '../../lib/format'
import { useNow } from '../../lib/hooks'
import { OverviewTable } from './OverviewTable'
import { OverviewInspector } from './OverviewInspector'

export function OverviewView(): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const nav = useNavigation()
  const core = useCore()
  const now = useNow()
  const snapshotQuery = useSnapshotQuery()
  const usageQuery = useUsageQuery()
  const workspaces = useMemo(() => snapshotQuery.data?.workspaces ?? [], [snapshotQuery.data])
  const statusResults = useStatusQueries(workspaces.map((workspace) => workspace.id))
  const [filter, setFilter] = useState<OverviewFilter>('all')
  const [sort, setSort] = useState<OverviewSort>('default')
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set())
  const perfMarkedRef = useRef(false)

  useEffect(() => {
    if (perfMarkedRef.current || !snapshotQuery.data || snapshotQuery.data.workspaces.length === 0) return
    perfMarkedRef.current = true
    let second = 0
    const first = window.requestAnimationFrame(() => {
      second = window.requestAnimationFrame(() => {
        void window.grazing.perfMark({ name: 'list-ready', data: { rows: snapshotQuery.data?.workspaces.length ?? 0 } })
      })
    })
    return () => {
      window.cancelAnimationFrame(first)
      if (second) window.cancelAnimationFrame(second)
    }
  }, [snapshotQuery.data])

  const statuses = useMemo(() => {
    const map = new Map<string, StatusEntry>()
    workspaces.forEach((workspace, index) => {
      const result = statusResults[index]
      if (!result) return
      map.set(workspace.id, {
        data: result.data,
        isPending: result.isPending,
        isFetching: result.isFetching,
        isError: result.isError,
        dataUpdatedAt: result.dataUpdatedAt
      })
    })
    return map
  }, [workspaces, statusResults])

  const dirtyCount = workspaces.filter((workspace) => isWorkspaceDirty(workspace, statuses.get(workspace.id)?.data)).length
  const cleanCount = workspaces.length - dirtyCount
  const filtered = useMemo(() => sortWorkspaces(filterWorkspaces(workspaces, statuses, filter), statuses, sort), [workspaces, statuses, filter, sort])
  const selectedId = nav.activeWorkspaceId
  const selectedWorkspace = filtered.find((workspace) => workspace.id === selectedId) ?? null

  useEffect(() => {
    if (workspaces.length === 0) return
    if (!selectedId || !workspaces.some((workspace) => workspace.id === selectedId)) {
      nav.selectWorkspace(workspaces[0].id)
      return
    }
    if (filtered.length > 0 && !filtered.some((workspace) => workspace.id === selectedId)) {
      nav.selectWorkspace(filtered[0].id)
    }
  }, [workspaces, filtered, selectedId, nav])

  const metricsInfo = computeMetrics(workspaces, statuses, usageQuery.data)
  const { metrics, anyPending, anyError } = metricsInfo
  const latest = latestStatusUpdate(statuses)
  const refreshing = snapshotQuery.isFetching || statusResults.some((result) => result.isFetching)
  const statusText =
    anyPending || refreshing
      ? t('overview.statusUpdating')
      : anyError
        ? t('overview.statusPartial')
        : latest > 0
          ? t('overview.statusUpdatedAt', { time: formatClock(latest, i18n.language) })
          : t('overview.statusUpdating')
  const groups = useMemo(() => {
    const set = new Set<string>()
    for (const workspace of workspaces) if (workspace.group) set.add(workspace.group)
    return [...set]
  }, [workspaces])
  const scope = groups.length === 1 ? groups[0] : t('overview.allGroups')
  const projectCount = workspaces.reduce((sum, workspace) => sum + workspace.projects.length, 0)

  const retryStatus = (id: string): void => {
    const index = workspaces.findIndex((workspace) => workspace.id === id)
    if (index >= 0) void statusResults[index]?.refetch()
  }

  const toggleGroup = (id: string): void => {
    setCollapsed((current) => {
      const next = new Set(current)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const metricValue = (value: number | null, format?: (input: number) => string): React.ReactNode => {
    if (value === null) {
      return anyPending && !anyError ? <span className="skeleton metric-skeleton" aria-hidden="true" /> : '—'
    }
    return format ? format(value) : value
  }

  const sortLabels: Record<OverviewSort, string> = {
    default: t('overview.sortDefault'),
    updated: t('overview.sortUpdated'),
    changes: t('overview.sortChanges'),
    behind: t('overview.sortBehind')
  }
  const filters: { key: OverviewFilter; label: string; count: number }[] = [
    { key: 'all', label: t('overview.filterAll'), count: workspaces.length },
    { key: 'dirty', label: t('overview.filterDirty'), count: dirtyCount },
    { key: 'clean', label: t('overview.filterClean'), count: cleanCount }
  ]

  return (
    <div className="ov-body">
      <div className="ov-head">
        <div>
          <h1 className="ov-title">{t('overview.title')}</h1>
          <div className="ov-sub" aria-live="polite">
            <span>{scope}</span>
            <span className="sep" aria-hidden="true">·</span>
            <span>{t('overview.scopeLine', { groups: '', workspaces: workspaces.length, projects: projectCount, status: statusText }).replace(/^ · /, '')}</span>
          </div>
        </div>
        <div className="ov-tools">
          <DropdownMenu.Root>
            <DropdownMenu.Trigger asChild>
              <button type="button" className="sort-btn" aria-label={`${t('overview.sortLabel')}：${sortLabels[sort]}`}>
                <span>{sortLabels[sort]}</span>
                <ChevronDown size={12} aria-hidden="true" />
              </button>
            </DropdownMenu.Trigger>
            <DropdownMenu.Portal>
              <DropdownMenu.Content className="menu-content" align="end" sideOffset={6}>
                {(Object.keys(sortLabels) as OverviewSort[]).map((key) => (
                  <DropdownMenu.Item key={key} className="menu-item" onSelect={() => setSort(key)}>
                    <span className="mi-check" aria-hidden="true">{sort === key ? <Check size={12} /> : null}</span>
                    {sortLabels[key]}
                  </DropdownMenu.Item>
                ))}
              </DropdownMenu.Content>
            </DropdownMenu.Portal>
          </DropdownMenu.Root>
          <div className="seg" role="group" aria-label={t('overview.filterLabel')}>
            {filters.map((item) => (
              <button
                key={item.key}
                type="button"
                className={`seg-item ${filter === item.key ? 'active' : ''}`}
                aria-pressed={filter === item.key}
                onClick={() => setFilter(item.key)}
              >
                {item.label} <span className="n">{item.count}</span>
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="ov-metrics" aria-label="metrics">
        <div className="metric"><span className="lbl">{t('overview.metricWorkspaces')}</span><span className="val">{metrics.workspaces}</span></div>
        <div className="metric"><span className="lbl">{t('overview.metricProjects')}</span><span className="val">{metrics.projects}</span></div>
        <div className="metric"><span className="lbl">{t('overview.metricChangedFiles')}</span><span className={`val ${metrics.changedFiles && metrics.changedFiles > 0 ? 'amber' : 'dim'}`}>{metricValue(metrics.changedFiles)}</span></div>
        <div className="metric"><span className="lbl">{t('overview.metricBehind')}</span><span className="val dim">{metricValue(metrics.behind)}</span></div>
        <div className="metric"><span className="lbl">{t('overview.metricUnpushed')}</span><span className={`val ${metrics.unpushed && metrics.unpushed > 0 ? 'amber' : 'dim'}`}>{metricValue(metrics.unpushed)}</span></div>
        <div className="metric"><span className="lbl">{t('overview.metricConflicts')}</span><span className="val dim" style={metrics.conflicts && metrics.conflicts > 0 ? { color: 'var(--red)' } : undefined}>{metricValue(metrics.conflicts)}</span></div>
        <div className="metric"><span className="lbl">{t('overview.metricDisk')}</span><span className="val dim">{usageQuery.isPending ? <span className="skeleton metric-skeleton" aria-hidden="true" /> : usageQuery.data ? formatBytes(usageQuery.data.disk.total) : '—'}</span></div>
      </div>

      {snapshotQuery.data && snapshotQuery.data.warnings.length > 0 ? (
        <details className="ov-warnings notice amber">
          <summary style={{ cursor: 'default', listStyle: 'none' }}>
            <AlertTriangle size={13} className="notice-ico" aria-hidden="true" />
            <span className="notice-title">{t('overview.warningsTitle', { count: snapshotQuery.data.warnings.length })}</span>
          </summary>
          <ul>
            {snapshotQuery.data.warnings.map((warning, index) => (
              <li key={index}>{warning}</li>
            ))}
          </ul>
        </details>
      ) : null}

      {workspaces.length === 0 ? (
        <div className="ov-empty">
          <div className="empty-state">
            <div className="es-ico"><FolderGit2 size={19} aria-hidden="true" /></div>
            <div className="es-title">{t('overview.emptyTitle')}</div>
            <div className="es-desc">{t('overview.emptyDesc')}</div>
            <button type="button" className="btn btn-primary" onClick={() => nav.openWizard({ mode: 'create' })}>
              <Plus size={14} aria-hidden="true" />
              {t('overview.emptyAction')}
            </button>
          </div>
        </div>
      ) : filtered.length === 0 ? (
        <div className="ov-empty">
          <div className="empty-state">
            <div className="es-ico"><FolderGit2 size={19} aria-hidden="true" /></div>
            <div className="es-title">{t('overview.noMatchesTitle')}</div>
            <div className="es-desc">{t('overview.noMatchesDesc')}</div>
            <button type="button" className="btn btn-secondary" onClick={() => setFilter('all')}>{t('overview.clearFilters')}</button>
          </div>
        </div>
      ) : (
        <div className="ov-grid">
          <OverviewTable
            workspaces={filtered}
            statuses={statuses}
            selectedId={selectedWorkspace?.id ?? selectedId}
            collapsed={collapsed}
            onToggleGroup={toggleGroup}
            onSelect={(id) => nav.selectWorkspace(id)}
            onOpen={(id) => nav.openWorkspace(id)}
            onRetryStatus={retryStatus}
            sort={sort}
            onSortChange={setSort}
            now={now}
            coreVersion={core.info?.version ?? '—'}
          />
          {selectedWorkspace ? (
            <OverviewInspector
              workspace={selectedWorkspace}
              entry={statuses.get(selectedWorkspace.id)}
              statusesComplete={!anyPending && !anyError}
              diskBytes={usageQuery.data?.disk.workspaces.find((item) => item.id === selectedWorkspace.id)?.bytes ?? null}
              now={now}
              onOpenReader={(options) => nav.openWorkspaceChanges(selectedWorkspace.id, { mode: 'working', project: options?.project ?? null, path: options?.path ?? null })}
              onOpenDetail={() => nav.openWorkspace(selectedWorkspace.id)}
            />
          ) : null}
        </div>
      )}
    </div>
  )
}
