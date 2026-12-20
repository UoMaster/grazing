import { useState } from 'react'
import { AlertTriangle, Link2, RefreshCw } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { StatusOutput, WorkspaceDetails } from '@shared/types'
import { useCore } from '../../state/coreContext'
import { useAgentToolsQuery, useFetchRemotes, useUsageQuery } from '../../state/queries'
import { useToast } from '../../state/toasts'
import { errorParts } from '../../lib/api'
import { formatBytes, formatDateTime, formatDateTimeWithRelative } from '../../lib/format'
import { useNow } from '../../lib/hooks'
import { Spinner } from '../ui'

interface WorkspaceRailProps {
  workspace: WorkspaceDetails
  status: StatusOutput | undefined
  statusLoading: boolean
  onAttach: () => void
  onRemove: () => void
}

export function WorkspaceRail({ workspace, status, statusLoading, onAttach, onRemove }: WorkspaceRailProps): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const now = useNow()
  const connected = useCore().status === 'connected'
  const usageQuery = useUsageQuery()
  const toolsQuery = useAgentToolsQuery()
  const fetchMutation = useFetchRemotes()
  const toast = useToast()
  const [fetchError, setFetchError] = useState<{ code: string; message: string } | null>(null)
  const diskBytes = usageQuery.data?.disk.workspaces.find((item) => item.id === workspace.id)?.bytes ?? null
  const tool = toolsQuery.data?.tools.find((item) => item.id === 'orca') ?? toolsQuery.data?.tools[0]
  const summary = status?.summary

  const runFetch = (): void => {
    setFetchError(null)
    fetchMutation.mutate(workspace.id, {
      onSuccess: (data) => {
        const failed = data.projects.find((project) => project.error)
        if (failed?.error) {
          toast.toast({ kind: 'error', title: t('workspace.railFetchError', { message: failed.error }) })
        } else {
          toast.toast({ kind: 'success', title: t('workspace.railFetchDone') })
        }
      },
      onError: (error) => {
        const parts = errorParts(error)
        setFetchError(parts)
        toast.toast({ kind: 'error', title: t('workspace.railFetchError', { message: `${parts.code} · ${parts.message}` }) })
      }
    })
  }

  const rowValue = (value: number | undefined | null): string => (status ? String(value ?? '—') : '—')

  return (
    <aside className="wd-rail" aria-label={t('workspace.railInfoTitle')}>
      <section className="rail-card" aria-labelledby="rail-info-title">
        <div className="rail-head">
          <span className="rail-title" id="rail-info-title">{t('workspace.railInfoTitle')}</span>
        </div>
        <div className="kv-row"><span className="k">{t('workspace.railCreated')}</span><span className="v">{formatDateTime(workspace.created_at, lang)}</span></div>
        <div className="kv-row"><span className="k">{t('workspace.railUpdated')}</span><span className="v" title={formatDateTime(workspace.updated_at, lang)}>{formatDateTimeWithRelative(workspace.updated_at, now, lang, t)}</span></div>
        <div className="kv-row"><span className="k">{t('workspace.railGroup')}</span><span className="v">{workspace.group ?? '—'}</span></div>
        <div className="kv-row"><span className="k">{t('workspace.railBranch')}</span><span className="v mono">{workspace.branch}</span></div>
        <div className="kv-row"><span className="k">{t('workspace.railAgents')}</span><span className="v">{workspace.agents ? t('workspace.railAgentsCopied') : t('workspace.railAgentsNone')}</span></div>
        <div className="kv-row"><span className="k">{t('workspace.railDisk')}</span><span className="v">{usageQuery.isPending ? '…' : diskBytes !== null ? formatBytes(diskBytes, 2) : '—'}</span></div>
      </section>

      <section className="rail-card" aria-labelledby="rail-sync-title">
        <div className="rail-head">
          <span className="rail-title" id="rail-sync-title">{t('workspace.railSyncTitle')}</span>
        </div>
        <div className="kv-row">
          <span className="k">{t('workspace.railAhead')}</span>
          <span className="v">↑ {rowValue(summary?.ahead)}</span>
        </div>
        <div className="kv-row">
          <span className="k">{t('workspace.railBehind')}</span>
          <span className="v" style={summary && summary.behind > 0 ? { color: 'var(--amber)' } : undefined}>↓ {rowValue(summary?.behind)}</span>
        </div>
        <div className="kv-row">
          <span className="k">{t('workspace.railUnpushed')}</span>
          <span className="v" style={summary && summary.unpushed > 0 ? { color: 'var(--amber)' } : undefined}>{rowValue(summary?.unpushed)}</span>
        </div>
        <div className="kv-row">
          <span className="k">{t('workspace.railConflicts')}</span>
          <span className="v" style={summary && summary.conflicts > 0 ? { color: 'var(--red)' } : undefined}>{rowValue(summary?.conflicts)}</span>
        </div>
        <div className="rail-note">{t('workspace.railSyncNote')}</div>
        {fetchError ? (
          <div className="inline-error" role="alert" style={{ marginTop: 8 }}>
            <AlertTriangle size={13} aria-hidden="true" />
            <span className="grow">{fetchError.code} · {fetchError.message}</span>
            <button type="button" className="link-btn" onClick={runFetch}>{t('retry')}</button>
          </div>
        ) : null}
        <button
          type="button"
          className="btn btn-secondary btn-block"
          onClick={runFetch}
          disabled={!connected || fetchMutation.isPending || statusLoading}
        >
          {fetchMutation.isPending ? <Spinner /> : <RefreshCw size={13} aria-hidden="true" />}
          <span style={{ flex: 1, textAlign: 'left' }}>{fetchMutation.isPending ? t('workspace.railFetching') : t('workspace.railFetch')}</span>
          <span className="keycap" aria-hidden="true">⇧⌘R</span>
        </button>
      </section>

      <section className="rail-card" aria-labelledby="rail-agents-title">
        <div className="rail-head">
          <span className="rail-title" id="rail-agents-title">{t('workspace.railAgentsTitle')}</span>
          {toolsQuery.isFetching ? <Spinner /> : null}
        </div>
        {toolsQuery.isPending ? (
          <div className="rail-note">{t('workspace.railAgentsLoading')}</div>
        ) : toolsQuery.isError ? (
          <div className="inline-error" role="alert">
            <AlertTriangle size={13} aria-hidden="true" />
            <span className="grow">{t('workspace.railAgentsError')}</span>
            <button type="button" className="link-btn" onClick={() => void toolsQuery.refetch()}>{t('retry')}</button>
          </div>
        ) : tool ? (
          <>
            <div className="tool-state">
              <span className={`dot ${tool.available ? 'green' : 'amber'}`} aria-hidden="true" />
              <span>{tool.name}</span>
              <span className="ok" style={tool.available ? undefined : { color: 'var(--amber)' }}>
                {tool.available ? t('workspace.railAvailable') : t('workspace.railUnavailable')}
              </span>
            </div>
            {!tool.available ? (
              <div className="rail-note" style={{ color: 'var(--amber)' }}>{tool.reason ?? t('attach.toolUnavailableGeneric')}</div>
            ) : null}
          </>
        ) : (
          <div className="rail-note">{t('workspace.railAgentsError')}</div>
        )}
        <div className="rail-note">{t('workspace.railAgentsDesc')}</div>
        <button
          type="button"
          className="btn btn-secondary btn-block center"
          onClick={onAttach}
          disabled={!connected || !tool?.available}
          title={!tool?.available ? (tool?.reason ?? t('attach.toolUnavailableGeneric')) : undefined}
        >
          <Link2 size={13} aria-hidden="true" />
          <span>{t('workspace.railAttach')}</span>
        </button>
      </section>

      <section className="rail-card danger-card" aria-labelledby="rail-remove-title">
        <div className="txt">
          <div className="t" id="rail-remove-title">{t('workspace.railRemoveTitle')}</div>
          <div className="d">{t('workspace.railRemoveDesc')}</div>
        </div>
        <button type="button" className="btn btn-danger-quiet" onClick={onRemove} disabled={!connected}>
          {t('workspace.railRemoveButton')}
        </button>
      </section>
    </aside>
  )
}
