import { useEffect, useMemo, useRef, useState } from 'react'
import { FileText, History, RefreshCw, Square } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { WorkspaceDetails } from '@shared/types'
import { useActivityStore, useWorkspaceActivity, type ActivityJob, type ActivityJobStatus } from '../../state/activity'
import { useCancelJob, useJobLogQuery, useJobsQuery } from '../../state/queries'
import { useToast } from '../../state/toasts'
import { errorParts } from '../../lib/api'
import { formatClock, formatDateTime } from '../../lib/format'
import { Button, EmptyState, Modal, Spinner } from '../ui'

function statusKey(status: ActivityJobStatus): string {
  if (status === 'interrupted') return 'workspace.activityStatusInterrupted'
  if (status === 'queued') return 'workspace.activityStatusQueued'
  if (status === 'running') return 'workspace.activityStatusRunning'
  if (status === 'succeeded') return 'workspace.activityStatusSucceeded'
  if (status === 'failed') return 'workspace.activityStatusFailed'
  return 'workspace.activityStatusCancelled'
}

function JobLog({ job, expanded, active }: { job: ActivityJob; expanded: boolean; active: boolean }): React.JSX.Element | null {
  const { t } = useTranslation()
  const logQuery = useJobLogQuery(job.id, expanded, active)
  if (!expanded) return null
  if (logQuery.isPending) {
    return <div className="activity-log"><span className="log-line">{t('workspace.activityLogLoading')}</span></div>
  }
  if (logQuery.isError) {
    const parts = errorParts(logQuery.error)
    return <div className="activity-log"><span className="log-line">{t('workspace.activityLogError', { message: `${parts.code} · ${parts.message}` })}</span></div>
  }
  const lines = logQuery.data?.lines ?? []
  if (lines.length === 0) {
    return <div className="activity-log"><span className="log-line">{t('workspace.activityLogEmpty')}</span></div>
  }
  return (
    <div className="activity-log" tabIndex={0} role="log" aria-label={t('workspace.activityLog')}>
      {lines.slice(-400).map((line, index) => (
        <span key={index} className="log-line">
          <span className="log-stream">{line.stream || 'out'}</span>
          {line.text}
        </span>
      ))}
    </div>
  )
}

export function WorkspaceActivity({ workspace }: { workspace: WorkspaceDetails }): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const jobsQuery = useJobsQuery()
  const upsertJobs = useActivityStore((state) => state.upsertJobs)
  const { jobs, attaches } = useWorkspaceActivity(workspace)
  const cancelMutation = useCancelJob()
  const toast = useToast()
  const [expanded, setExpanded] = useState<Set<string>>(new Set())
  const [cancelTarget, setCancelTarget] = useState<ActivityJob | null>(null)
  const [cancelError, setCancelError] = useState<{ id: string; message: string } | null>(null)
  const keepRef = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    if (jobsQuery.data) upsertJobs(jobsQuery.data.jobs)
  }, [jobsQuery.data, upsertJobs])

  const entries = useMemo(() => {
    const list: Array<{ kind: 'job'; time: number; job: ActivityJob } | { kind: 'attach'; time: number; attach: (typeof attaches)[number] }> = []
    for (const job of jobs) list.push({ kind: 'job', time: job.started_at, job })
    for (const attach of attaches) list.push({ kind: 'attach', time: attach.at, attach })
    return list.sort((a, b) => b.time - a.time)
  }, [jobs, attaches])

  const toggleLog = (id: string): void => {
    setExpanded((current) => {
      const next = new Set(current)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const confirmCancel = (): void => {
    if (!cancelTarget) return
    const target = cancelTarget
    cancelMutation.mutate(target.id, {
      onSuccess: () => {
        setCancelTarget(null)
        setCancelError(null)
        toast.toast({ kind: 'success', title: t('workspace.activityStatusCancelled') })
      },
      onError: (error) => {
        const parts = errorParts(error)
        setCancelError({ id: target.id, message: `${parts.code} · ${parts.message}` })
        setCancelTarget(null)
        toast.toast({ kind: 'error', title: t('workspace.activityCancelError', { message: `${parts.code} · ${parts.message}` }) })
      }
    })
  }

  return (
    <div className="activity-panel">
      <div className="sec-head-row">
        <span className="sec-title">{t('workspace.activityTitle')}</span>
        <div className="sec-head-actions">
          <span className="sec-note">{t('workspace.activityNote')}</span>
          <button
            type="button"
            className="icon-btn"
            aria-label={t('workspace.activityRefresh')}
            title={t('workspace.activityRefresh')}
            onClick={() => void jobsQuery.refetch()}
          >
            {jobsQuery.isFetching ? <Spinner /> : <RefreshCw size={14} aria-hidden="true" />}
          </button>
        </div>
      </div>

      {entries.length === 0 ? (
        <div className="panel">
          <EmptyState icon={<History size={18} aria-hidden="true" />} title={t('workspace.activityEmptyTitle')} desc={t('workspace.activityEmptyDesc')} />
        </div>
      ) : (
        <div className="activity-list">
          {entries.map((entry) => {
            if (entry.kind === 'attach') {
              const { attach } = entry
              return (
                <article key={attach.id} className="activity-item" aria-label={t('attach.localRecord', { name: attach.name })}>
                  <div className="activity-head">
                    <span className="activity-title">{t('attach.localRecord', { name: attach.name })}</span>
                    <span className="activity-kind">{t('workspace.activityLocal')}</span>
                    <span className="job-pill succeeded">
                      <span className="dot green" aria-hidden="true" />
                      {t('workspace.activityAttachStatus')}
                    </span>
                  </div>
                  <div className="activity-meta">
                    <span>{formatDateTime(Math.floor(attach.at / 1000), lang)}</span>
                    <span>{attach.tool} · {attach.attachmentId ?? '—'}</span>
                  </div>
                </article>
              )
            }
            const { job } = entry
            const active = job.status === 'queued' || job.status === 'running'
            const logOpen = expanded.has(job.id)
            return (
              <article key={job.id} className="activity-item" aria-label={job.title}>
                <div className="activity-head">
                  <span className="activity-title" title={job.title}>{job.title}</span>
                  <span className="activity-kind">{t('workspace.activityCoreRecord')}</span>
                  <span className={`job-pill ${job.status}`}>
                    {active ? <Spinner /> : <span className="dot" aria-hidden="true" />}
                    {t(statusKey(job.status))}
                  </span>
                </div>
                <div className="activity-meta">
                  <span className="mono">{job.id}</span>
                  <span>{t('workspace.activityStarted', { time: formatClock(job.started_at, lang) })}</span>
                  {job.finished_at ? <span>{t('workspace.activityFinished', { time: formatClock(job.finished_at, lang) })}</span> : null}
                  {job.exit_code !== null && job.exit_code !== undefined ? <span>{t('workspace.activityExitCode', { code: job.exit_code })}</span> : null}
                  {job.status === 'interrupted' ? <span className="c-red">{t('workspace.activityInterruptedNote')}</span> : null}
                  {job.error && job.status !== 'interrupted' ? <span className="c-red" title={job.error}>{job.error}</span> : null}
                </div>
                {cancelError && cancelError.id === job.id ? (
                  <div className="inline-error" role="alert" style={{ marginTop: 8 }}>{cancelError.message}</div>
                ) : null}
                <div className="activity-actions">
                  <Button size="sm" variant="secondary" icon={<FileText size={12} aria-hidden="true" />} onClick={() => toggleLog(job.id)} aria-expanded={logOpen}>
                    {logOpen ? t('workspace.activityLogHide') : t('workspace.activityLogShow')}
                  </Button>
                  {active ? (
                    <Button size="sm" variant="dangerQuiet" icon={<Square size={11} aria-hidden="true" />} onClick={() => setCancelTarget(job)}>
                      {t('workspace.activityCancel')}
                    </Button>
                  ) : null}
                </div>
                <JobLog job={job} expanded={logOpen} active={active} />
              </article>
            )
          })}
        </div>
      )}

      <Modal
        open={cancelTarget !== null}
        onOpenChange={(open) => {
          if (!open) setCancelTarget(null)
        }}
        srTitle={t('workspace.activityCancelConfirmTitle')}
        srDescription={t('workspace.activityCancelConfirmDesc', { title: cancelTarget?.title ?? '' })}
        className="sheet confirm-sheet panel-motion"
        onOpenAutoFocus={(event) => {
          event.preventDefault()
          keepRef.current?.focus()
        }}
      >
        <div className="dialog-head">
          <div className="dh-text">
            <div className="dialog-title">{t('workspace.activityCancelConfirmTitle')}</div>
            <div className="dialog-sub">{t('workspace.activityCancelConfirmDesc', { title: cancelTarget?.title ?? '' })}</div>
          </div>
        </div>
        <div className="dialog-foot">
          <button ref={keepRef} type="button" className="btn btn-secondary" onClick={() => setCancelTarget(null)}>
            {t('workspace.activityKeepRunning')}
          </button>
          <button type="button" className="btn btn-danger" onClick={confirmCancel} disabled={cancelMutation.isPending}>
            {cancelMutation.isPending ? <Spinner /> : null}
            {t('workspace.activityCancelConfirm')}
          </button>
        </div>
      </Modal>
    </div>
  )
}
