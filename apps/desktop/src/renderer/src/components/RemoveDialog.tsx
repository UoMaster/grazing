import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { AlertTriangle, Check, RefreshCw, Shield, Trash2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { RemovalPlan } from '@shared/types'
import { useNavigation } from '../state/navigation'
import { useToast } from '../state/toasts'
import { useActivityStore } from '../state/activity'
import { useCore } from '../state/coreContext'
import { useDiffFilesQuery, useRemovalPlanQuery, fetchFreshRemovalPlan } from '../state/queries'
import { callCore, errorParts } from '../lib/api'
import { createJobRequest, buildRemoveArgs } from '../lib/jobs'
import {
  blockerCodesKey,
  computeBlockers,
  deletedBranchCount,
  dirtyProjects,
  presentWorktreeCount,
  projectsNeedingForceBranch,
  resolveKeepBranches,
  type RemovalOptions
} from '../lib/blockers'
import { displayPath } from '../lib/paths'
import { JobExecutionPanel, type JobFailureInfo } from './JobExecutionPanel'
import { Button, ErrorBanner, IconButton, Modal, Spinner, Switch } from './ui'

export function RemoveDialog({ workspaceId, onClose }: { workspaceId: string; onClose: () => void }): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const nav = useNavigation()
  const toast = useToast()
  const queryClient = useQueryClient()
  const connected = useCore().status === 'connected'
  const planQuery = useRemovalPlanQuery(workspaceId, true)
  const diffQuery = useDiffFilesQuery(workspaceId, 'working', connected)
  const plan = planQuery.data
  const diff = diffQuery.data
  const [keepBranchesChoice, setKeepBranchesChoice] = useState<boolean | null>(null)
  const [force, setForce] = useState(false)
  const [forceBranch, setForceBranch] = useState(false)
  const [planUpdated, setPlanUpdated] = useState(false)
  const [noticeDismissed, setNoticeDismissed] = useState(false)
  const [submitting, setSubmitting] = useState(false)
  const [submitPhase, setSubmitPhase] = useState<'revalidating' | 'submitting' | null>(null)
  const [submitError, setSubmitError] = useState<{ code: string; message: string } | null>(null)
  const [exec, setExec] = useState<{ jobId: string; plan: RemovalPlan } | null>(null)
  const cancelRef = useRef<HTMLButtonElement>(null)
  const closeRef = useRef<HTMLButtonElement>(null)
  const planJsonRef = useRef<string | null>(null)
  const focusedOnceRef = useRef(false)
  const keepBranches = resolveKeepBranches(plan, keepBranchesChoice)
  const options: RemovalOptions = { keepBranches, force, forceBranch: keepBranches ? false : forceBranch }

  useEffect(() => {
    if (plan && !exec && !focusedOnceRef.current) {
      focusedOnceRef.current = true
      cancelRef.current?.focus()
    }
  }, [plan, exec])

  useEffect(() => {
    if (!plan) return
    const json = JSON.stringify(plan)
    if (planJsonRef.current !== null && planJsonRef.current !== json) {
      setPlanUpdated(true)
      setNoticeDismissed(false)
    }
    planJsonRef.current = json
  }, [plan])

  useEffect(() => {
    if (keepBranches) setForceBranch(false)
  }, [keepBranches])

  const dirty = useMemo(() => (plan ? dirtyProjects(plan) : []), [plan])
  const needsForceBranch = useMemo(() => (plan ? projectsNeedingForceBranch(plan) : []), [plan])
  const blockers = useMemo(() => (plan ? computeBlockers(plan, options, t) : []), [plan, options.keepBranches, options.force, options.forceBranch, t])
  const blockerCount = blockers.length
  const canConfirm = Boolean(plan) && !planQuery.isError && !submitting && !exec && blockerCount === 0
  const branchCount = plan ? deletedBranchCount(plan, options) : 0
  const worktreeCount = plan ? presentWorktreeCount(plan) : 0
  const changedFileCount = diff?.files.length ?? 0

  const primaryBlockerText = ((): string => {
    if (dirty.length > 0 && !force) return t('remove.blockerUncommitted', { n: dirty.length })
    if (blockers[0]) return blockers[0].message
    return ''
  })()
  const nonDirtyBlockers = blockers.filter((blocker) => blocker.code !== 'uncommitted')
  const extraBlockers = blockers.filter((blocker) => blocker.code !== 'uncommitted').length

  const handleClose = (): void => {
    if (exec) toast.toast({ kind: 'info', title: t('remove.execKeepOpen') })
    onClose()
  }

  const viewChanges = (): void => {
    nav.setRemoveWorkspaceId(null)
    nav.openWorkspaceChanges(workspaceId, { mode: 'working' })
  }

  const confirmRemove = useCallback(async () => {
    if (!plan || submitting || exec) return
    setSubmitting(true)
    setSubmitError(null)
    setSubmitPhase('revalidating')
    try {
      const fresh = await fetchFreshRemovalPlan(queryClient, workspaceId)
      const freshJson = JSON.stringify(fresh)
      if (planJsonRef.current !== null && planJsonRef.current !== freshJson) {
        setPlanUpdated(true)
        setNoticeDismissed(false)
        setSubmitting(false)
        setSubmitPhase(null)
        return
      }
      const freshBlockers = computeBlockers(fresh, options, t)
      if (freshBlockers.length > 0) {
        setSubmitting(false)
        setSubmitPhase(null)
        return
      }
      if (blockerCodesKey(fresh, options) !== blockerCodesKey(plan, options)) {
        setPlanUpdated(true)
        setNoticeDismissed(false)
      }
      setSubmitPhase('submitting')
      const args = buildRemoveArgs(fresh, options)
      const job = await callCore('createJob', createJobRequest(fresh.workspace, args, Date.now()))
      useActivityStore.getState().upsertJobs([job])
      void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
      setExec({ jobId: job.id, plan: fresh })
    } catch (error) {
      setSubmitError(errorParts(error))
    } finally {
      setSubmitting(false)
      setSubmitPhase(null)
    }
  }, [exec, options, plan, queryClient, submitting, t, workspaceId])

  useEffect(() => {
    const handler = (event: KeyboardEvent): void => {
      if (event.isComposing || event.keyCode === 229) return
      if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key === 'Enter') {
        if (!canConfirm) return
        event.preventDefault()
        void confirmRemove()
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [canConfirm, confirmRemove])

  const handleSucceeded = useCallback(async () => {
    const reference = exec?.plan.workspace ?? plan?.workspace ?? ''
    queryClient.removeQueries({ queryKey: ['core', 'status', workspaceId] })
    queryClient.removeQueries({ queryKey: ['core', 'diffFiles', workspaceId] })
    queryClient.removeQueries({ queryKey: ['core', 'patch', workspaceId] })
    queryClient.removeQueries({ queryKey: ['core', 'removalPlan', workspaceId] })
    void queryClient.invalidateQueries({ queryKey: ['core', 'snapshot'] })
    void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
    void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
    toast.toast({ kind: 'success', title: t('remove.removeSuccess', { reference }) })
    nav.setRemoveWorkspaceId(null)
    nav.navigateOverview()
  }, [exec, nav, plan, queryClient, t, toast, workspaceId])

  const reloadPlan = (): void => {
    setExec(null)
    setSubmitError(null)
    setSubmitting(false)
    void fetchFreshRemovalPlan(queryClient, workspaceId).catch(() => undefined)
  }

  const failureActions = (_info: JobFailureInfo): React.JSX.Element => (
    <Button variant="secondary" icon={<RefreshCw size={13} aria-hidden="true" />} onClick={reloadPlan}>
      {t('remove.execReloadPlan')}
    </Button>
  )

  const reference = plan?.workspace ?? workspaceId
  const separator = i18n.language.startsWith('zh') ? '、' : ', '

  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open) handleClose()
      }}
      srTitle={t('remove.title')}
      className="sheet remove-sheet rm-sheet panel-motion"
      onOpenAutoFocus={(event) => {
        event.preventDefault()
        ;(cancelRef.current ?? closeRef.current)?.focus()
      }}
    >
      <div className="rm-head">
        <div className="rm-ico"><Trash2 size={15} aria-hidden="true" /></div>
        <div>
          <div className="rm-title">{t('remove.title')}</div>
          <div className="rm-sub">{reference}</div>
        </div>
        <div className="rm-close">
          <IconButton ref={closeRef} label={t('remove.close')} onClick={handleClose}>
            <span aria-hidden="true">×</span>
          </IconButton>
        </div>
      </div>

      {planQuery.isPending ? (
        <div className="rm-body">
          <div className="panel" style={{ padding: 20, display: 'flex', alignItems: 'center', gap: 10, color: 'var(--text-2)', fontSize: 12.5 }} role="status">
            <Spinner /> {t('remove.loadingPlan')}
          </div>
        </div>
      ) : planQuery.isError || !plan ? (
        <div className="rm-body">
          <ErrorBanner
            code={errorParts(planQuery.error).code}
            message={errorParts(planQuery.error).message}
            onRetry={() => void planQuery.refetch()}
            retryLabel={t('remove.planRetry')}
          />
        </div>
      ) : exec ? (
        <div className="rm-exec">
          <JobExecutionPanel
            jobId={exec.jobId}
            title={t('remove.execTitle')}
            workspaceLabel={exec.plan.workspace}
            note={t('remove.execKeepOpen')}
            onSucceeded={() => void handleSucceeded()}
            failureActions={failureActions}
          />
        </div>
      ) : (
        <>
          <div className="rm-body">
            {planUpdated && !noticeDismissed ? (
              <div className="notice amber rm-notice" role="status">
                <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
                <span style={{ flex: 1 }}>{t('remove.planUpdated')}</span>
                <button type="button" className="link-btn" onClick={() => setNoticeDismissed(true)}>{t('dismiss')}</button>
              </div>
            ) : null}

            {!plan.present && keepBranches ? (
              <div className="notice amber rm-notice" role="status">
                <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
                <span style={{ flex: 1 }}>{t('remove.missingWorkspaceNotice')}</span>
              </div>
            ) : null}

            {dirty.length > 0 ? (
              <div className="rm-alert" role={force ? 'alert' : 'status'}>
                <AlertTriangle size={15} className="ico" aria-hidden="true" />
                <div>
                  <div className="t">{force ? t('remove.alertForceTitle', { n: dirty.length }) : t('remove.alertDirtyTitle', { n: dirty.length })}</div>
                  <div className="d">
                    {force
                      ? t('remove.alertForceDesc', { projects: dirty.map((project) => project.name).join(separator) })
                      : t('remove.alertDirtyDesc', { projects: dirty.map((project) => project.name).join(separator) })}
                  </div>
                </div>
              </div>
            ) : null}

            {nonDirtyBlockers.length > 0 ? (
              <div className="notice red" role="alert">
                <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
                <div className="notice-desc" style={{ flex: 1 }}>
                  <div className="notice-title">{t('remove.alertBlockedTitle')}</div>
                  <div>{t('remove.alertBlockedDesc', { n: nonDirtyBlockers.length })}</div>
                  <ul style={{ margin: '4px 0 0 16px' }}>
                    {nonDirtyBlockers.map((blocker, index) => (
                      <li key={`${blocker.code}-${blocker.project}-${index}`}>{blocker.message}</li>
                    ))}
                  </ul>
                </div>
              </div>
            ) : null}

            <div className="rm-scope">
              <div>
                <div className="lead">
                  {keepBranches || branchCount === 0
                    ? t('remove.scopeLeadKeep', { workspaces: 1, worktrees: worktreeCount })
                    : t('remove.scopeLead', { workspaces: 1, worktrees: worktreeCount, branches: branchCount })}
                </div>
                <div className="sub">{t('remove.scopeSub')}</div>
              </div>
              <div className="side">{t('remove.scopeSide')}</div>
            </div>

            <div className="rm-table">
              <div role="grid" aria-label={t('remove.tableLabel')} aria-rowcount={1 + plan.projects.length} aria-colcount={6}>
                <div className="rm-grid rm-th" role="row" aria-rowindex={1}>
                  <div role="columnheader">{t('remove.colProject')}</div>
                  <div role="columnheader">{t('remove.colBase')}</div>
                  <div role="columnheader">{t('remove.colChanges')}</div>
                  <div role="columnheader">{t('remove.colUnpushed')}</div>
                  <div role="columnheader">{t('remove.colUnmerged')}</div>
                  <div role="columnheader">{t('remove.colBranch')}</div>
                </div>
                {plan.projects.map((project, index) => (
                  <div key={project.name} className="rm-grid rm-row" role="row" aria-rowindex={index + 2}>
                    <div role="gridcell" className="rm-proj">
                      <div className="n">{project.name}</div>
                      <div className="p" title={project.worktree}>{displayPath(project.worktree)}</div>
                    </div>
                    <div role="gridcell" className="rm-base" title={project.base ?? ''}>{project.base ?? t('remove.baseNone')}</div>
                    <div role="gridcell" className={`rm-chg ${project.present && project.changes > 0 ? 'warn' : ''}`}>
                      {!project.present ? t('remove.missingWorktree') : project.changes > 0 ? t('remove.unstagedCount', { n: project.changes }) : t('remove.noChanges')}
                    </div>
                    <div role="gridcell" className="rm-num" style={project.unpushed > 0 ? { color: 'var(--amber)', fontWeight: 500 } : undefined}>{project.unpushed}</div>
                    <div role="gridcell" className="rm-num" style={project.unmerged !== null && project.unmerged > 0 ? { color: 'var(--amber)', fontWeight: 500 } : undefined}>
                      {project.unmerged === null ? t('remove.unmergedDash') : project.unmerged}
                    </div>
                    <div role="gridcell" className="rm-branch">
                      {keepBranches ? (
                        <span>{t('remove.branchKeepGeneric')}</span>
                      ) : project.branch_in_use ? (
                        <>
                          <span className="act">{t('remove.branchInUse')}</span>
                          <span className="mono" title={project.branch_in_use}>{project.delete_branch ?? plan.branch}</span>
                        </>
                      ) : project.source_missing ? (
                        <span className="act">{t('remove.branchSourceMissing')}</span>
                      ) : project.delete_branch ? (
                        <>
                          <span className="act">{t('remove.branchDeleteShort')}</span>
                          <span className="mono" title={project.delete_branch}>{project.delete_branch}</span>
                        </>
                      ) : (
                        <span className="act">{t('remove.branchNoAction')}</span>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            </div>

            <div className="rm-options">
              <div className="rm-opt">
                <Switch checked={keepBranches} onCheckedChange={setKeepBranchesChoice} label={t('remove.keepBranches')} id="remove-keep-branches" />
                <div className="txt">
                  <label className="t" htmlFor="remove-keep-branches" style={{ display: 'block' }}>{t('remove.keepBranches')}</label>
                  <div className="d">
                    {plan.projects.length > 0
                      ? t('remove.keepBranchesDesc', { projects: plan.projects.map((project) => project.name).join(separator), branch: plan.branch })
                      : t('remove.keepBranchesDescNone')}
                  </div>
                </div>
              </div>
              <div className={`rm-opt ${dirty.length === 0 ? 'disabled' : ''}`}>
                <Switch checked={force} onCheckedChange={setForce} disabled={dirty.length === 0} label={t('remove.forceDirty')} id="remove-force-dirty" />
                <div className="txt">
                  <label className="t" htmlFor="remove-force-dirty" style={{ display: 'block' }}>{t('remove.forceDirty')}</label>
                  <div className="d">
                    {dirty.length > 0
                      ? t('remove.forceDirtyDesc', { projects: dirty.map((project) => project.name).join(separator) })
                      : t('remove.forceDirtyDescNone')}
                  </div>
                </div>
              </div>
              {!keepBranches && needsForceBranch.length > 0 ? (
                <div className="rm-opt">
                  <Switch checked={forceBranch} onCheckedChange={setForceBranch} label={t('remove.forceBranch')} id="remove-force-branch" />
                  <div className="txt">
                    <label className="t" htmlFor="remove-force-branch" style={{ display: 'block' }}>{t('remove.forceBranch')}</label>
                    <div className="d">{t('remove.forceBranchDesc')}</div>
                  </div>
                </div>
              ) : null}
            </div>

            <div className="rm-revalidate">
              <RefreshCw size={13} aria-hidden="true" />
              <span>{t('remove.revalidateNote')}</span>
            </div>

            {submitError ? (
              <div className="inline-error" role="alert">
                <AlertTriangle size={13} aria-hidden="true" />
                <span className="grow">{t('remove.removeRequestFailed')} · {submitError.code} · {submitError.message}</span>
              </div>
            ) : null}
          </div>

          <div className="rm-foot">
            <div className="rm-blocker">
              {blockerCount > 0 ? (
                <>
                  <Shield size={14} aria-hidden="true" />
                  <span className="rm-blocker-text truncate" title={blockers.map((blocker) => blocker.message).join('\n')}>
                    {t('remove.blockerSummary', { reason: primaryBlockerText })}
                    {extraBlockers > 0 ? ` · ${t('remove.blockerSummaryMore', { n: extraBlockers })}` : ''}
                  </span>
                  {dirty.length > 0 ? (
                    <button type="button" className="link" onClick={viewChanges}>
                      {t('remove.viewChanges', { n: changedFileCount > 0 ? changedFileCount : dirty.length })}
                    </button>
                  ) : null}
                </>
              ) : (
                <>
                  <Check size={14} aria-hidden="true" />
                  <span className="rm-blocker-text">{t('remove.noBlockers')}</span>
                </>
              )}
            </div>
            <div className="rm-btns">
              <button ref={cancelRef} type="button" className="btn btn-secondary" onClick={handleClose} disabled={submitting}>
                {t('remove.cancel')}
              </button>
              <button type="button" className={`btn ${canConfirm ? 'btn-danger' : 'btn-danger off'}`} disabled={!canConfirm} onClick={() => void confirmRemove()}>
                {submitting ? <Spinner /> : null}
                {submitPhase === 'revalidating' ? t('remove.confirming') : submitPhase === 'submitting' ? t('remove.submitting') : t('remove.confirm')}
              </button>
            </div>
          </div>
        </>
      )}
    </Modal>
  )
}
