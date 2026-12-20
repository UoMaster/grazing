import { useEffect, useRef, useState, type ReactNode } from 'react'
import { AlertTriangle, Square } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { JobSnapshot } from '@shared/types'
import { useCancelJob, useJobLogQuery, useJobQuery } from '../state/queries'
import { useToast } from '../state/toasts'
import { errorParts } from '../lib/api'
import { formatDateTime } from '../lib/format'
import { Button, Modal, Spinner } from './ui'

export interface JobFailureInfo {
  code: string
  message: string
  job: JobSnapshot | null
}

function statusLabelKey(status: string): string {
  if (status === 'queued') return 'wizard.execStatusQueued'
  if (status === 'running') return 'wizard.execStatusRunning'
  if (status === 'succeeded') return 'wizard.execStatusSucceeded'
  if (status === 'failed') return 'wizard.execStatusFailed'
  if (status === 'cancelled') return 'wizard.execStatusCancelled'
  return 'wizard.execStatusInterrupted'
}

export function JobExecutionPanel({
  jobId,
  title,
  workspaceLabel,
  note,
  onSucceeded,
  onFailure,
  failureActions
}: {
  jobId: string
  title: string
  workspaceLabel?: string
  note: string
  onSucceeded: (job: JobSnapshot) => void
  onFailure?: (info: JobFailureInfo) => void
  failureActions?: (info: JobFailureInfo) => ReactNode
}): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const jobQuery = useJobQuery(jobId, true)
  const job = jobQuery.data ?? null
  const jobMissing = jobQuery.isError && errorParts(jobQuery.error).code === 'job_not_found'
  const active = job ? job.status === 'queued' || job.status === 'running' : !jobMissing && !jobQuery.isError
  const logQuery = useJobLogQuery(jobId, true, active)
  const cancelMutation = useCancelJob()
  const toast = useToast()
  const [confirmOpen, setConfirmOpen] = useState(false)
  const [cancelError, setCancelError] = useState<string | null>(null)
  const succeededRef = useRef(false)
  const failureRef = useRef(false)
  const keepRef = useRef<HTMLButtonElement>(null)

  const failure: JobFailureInfo | null = jobMissing
    ? { code: 'job_not_found', message: t('wizard.execJobNotFound'), job: null }
    : job && job.status === 'failed'
      ? { code: 'job_failed', message: job.error ?? t('wizard.jobError', { message: job.exit_code !== null ? `exit ${job.exit_code}` : 'failed' }), job }
      : job && job.status === 'cancelled'
        ? { code: 'job_cancelled', message: t('wizard.execStatusCancelled'), job }
        : jobQuery.isError
          ? { code: errorParts(jobQuery.error).code, message: errorParts(jobQuery.error).message, job: null }
          : null

  useEffect(() => {
    if (succeededRef.current) return
    if (job && job.status === 'succeeded') {
      succeededRef.current = true
      onSucceeded(job)
    }
  }, [job, onSucceeded])

  useEffect(() => {
    if (!failure || failureRef.current) return
    failureRef.current = true
    onFailure?.(failure)
  }, [failure, onFailure])

  const lines = logQuery.data?.lines ?? []
  const lang = i18n.language
  const displayStatus = jobMissing ? 'interrupted' : job?.status ?? 'queued'
  return (
    <div className="exec-panel">
      <div className="exec-head">
        <div className="exec-title">{title}</div>
        <span className={`job-pill ${displayStatus}`}>
          {active ? <Spinner /> : <span className="dot" aria-hidden="true" />}
          {t(statusLabelKey(displayStatus))}
        </span>
      </div>
      <div className="exec-meta">
        <span className="mono">{jobId}</span>
        {workspaceLabel ? <span>{workspaceLabel}</span> : null}
        {job ? <span>{t('wizard.jobStarted', { time: formatDateTime(Math.floor(job.started_at / 1000), lang) })}</span> : null}
        {job?.finished_at ? <span>{t('wizard.jobFinished', { time: formatDateTime(Math.floor(job.finished_at / 1000), lang) })}</span> : null}
        {job?.exit_code !== null && job?.exit_code !== undefined ? <span>{t('wizard.exitCode', { code: job.exit_code })}</span> : null}
      </div>

      {jobQuery.isError && !jobMissing ? (
        <div className="error-box" role="alert">
          <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
          <div className="msg">
            <span className="code">{errorParts(jobQuery.error).code}</span> · {errorParts(jobQuery.error).message}
          </div>
        </div>
      ) : null}
      {failure ? (
        <div className="error-box" role="alert">
          <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
          <div className="msg">
            <span className="code">{failure.code}</span> · {failure.message}
          </div>
        </div>
      ) : null}
      {jobMissing ? (
        <div className="notice amber">
          <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
          <span>{t('wizard.execInterruptedDesc')}</span>
        </div>
      ) : null}

      <div>
        <div className="sec-head" style={{ marginBottom: 6 }}>
          <span className="sec-label">{t('wizard.execLogTitle')}</span>
          {active ? <Spinner /> : null}
        </div>
        <div className="exec-log" tabIndex={0} role="log" aria-label={t('wizard.execLogTitle')}>
          {logQuery.isPending ? (
            <span className="exec-log-empty">{t('loading')}</span>
          ) : logQuery.isError ? (
            <span className="exec-log-empty">{errorParts(logQuery.error).code} · {errorParts(logQuery.error).message}</span>
          ) : lines.length === 0 ? (
            <span className="exec-log-empty">{t('wizard.execLogEmpty')}</span>
          ) : (
            lines.slice(-400).map((line, index) => (
              <span key={index} className="log-line">
                <span className="log-stream">{line.stream || 'out'}</span>
                {line.text}
              </span>
            ))
          )}
        </div>
      </div>

      {cancelError ? <div className="inline-error" role="alert">{cancelError}</div> : null}

      <div className="exec-foot">
        <span className="exec-note">{note}</span>
        {active ? (
          <Button
            variant="dangerQuiet"
            icon={<Square size={11} aria-hidden="true" />}
            onClick={() => {
              setCancelError(null)
              setConfirmOpen(true)
            }}
          >
            {t('wizard.execCancel')}
          </Button>
        ) : failure && failureActions ? (
          failureActions(failure)
        ) : null}
      </div>

      <Modal
        open={confirmOpen}
        onOpenChange={setConfirmOpen}
        srTitle={t('workspace.activityCancelConfirmTitle')}
        srDescription={t('workspace.activityCancelConfirmDesc', { title })}
        className="sheet confirm-sheet panel-motion"
        onOpenAutoFocus={(event) => {
          event.preventDefault()
          keepRef.current?.focus()
        }}
      >
        <div className="dialog-head">
          <div className="dh-text">
            <div className="dialog-title">{t('workspace.activityCancelConfirmTitle')}</div>
            <div className="dialog-sub">{t('workspace.activityCancelConfirmDesc', { title })}</div>
          </div>
        </div>
        <div className="dialog-foot">
          <button ref={keepRef} type="button" className="btn btn-secondary" onClick={() => setConfirmOpen(false)}>
            {t('workspace.activityKeepRunning')}
          </button>
          <button
            type="button"
            className="btn btn-danger"
            disabled={cancelMutation.isPending}
            onClick={() => {
              cancelMutation.mutate(jobId, {
                onSuccess: () => {
                  setConfirmOpen(false)
                  toast.toast({ kind: 'success', title: t('wizard.execStatusCancelled') })
                },
                onError: (error) => {
                  const parts = errorParts(error)
                  setCancelError(`${parts.code} · ${parts.message}`)
                  setConfirmOpen(false)
                }
              })
            }}
          >
            {cancelMutation.isPending ? <Spinner /> : null}
            {cancelMutation.isPending ? t('wizard.execCancelling') : t('workspace.activityCancelConfirm')}
          </button>
        </div>
      </Modal>
    </div>
  )
}
