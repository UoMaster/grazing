import * as RadioGroup from '@radix-ui/react-radio-group'
import { AlertTriangle, Check, GitBranch, Link2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { BuildPreview, WorkspaceDetails } from '@shared/types'
import type { WizardError, WizardMode } from './wizardTypes'
import { compactPath, displayPath } from '../../lib/paths'
import { formatListBranches } from '../../lib/format'
import { ErrorBanner, Spinner } from '../ui'

interface StepPreviewProps {
  mode: WizardMode
  workspace: WorkspaceDetails | null
  directory: string
  intent: string
  preview: BuildPreview | null
  loading: boolean
  error: WizardError | null
  onRetry: () => void
  attachAfter: boolean
  onAttachAfterChange: (value: boolean) => void
  orcaAvailable: boolean
  orcaReason: string | null
  toolsLoading: boolean
}

export function StepPreview(props: StepPreviewProps): React.JSX.Element {
  const { t } = useTranslation()
  const { preview, mode } = props

  if (props.loading) {
    return (
      <div className="wiz-section">
        <div className="panel" style={{ padding: 20, display: 'flex', alignItems: 'center', gap: 10, color: 'var(--text-2)', fontSize: 12.5 }} role="status">
          <Spinner /> {t('wizard.previewLoading')}
        </div>
        <div className="sum-panel">
          {[0, 1, 2, 3, 4, 5].map((index) => (
            <div key={index} className="def-row">
              <span className="skeleton skeleton-line" style={{ width: 52 }} />
              <span className="skeleton skeleton-line" style={{ width: index % 2 === 0 ? 180 : 128 }} />
            </div>
          ))}
        </div>
      </div>
    )
  }

  if (!preview) {
    return (
      <div className="wiz-section">
        {props.error ? (
          <ErrorBanner code={props.error.code} message={props.error.message} onRetry={props.onRetry} retryLabel={t('wizard.previewRetry')} />
        ) : (
          <div className="wiz-note">{t('wizard.previewLoading')}</div>
        )}
      </div>
    )
  }

  const conflicts = preview.conflicts
  const groups = preview.workspace.split('/')
  const group = groups[0] ?? '—'
  const name = groups.slice(1).join('/') || preview.branch
  const agentsLabel = preview.agents ? `${displayPath(preview.agents)} → ${t('wizard.summaryAgentsRoot')}` : t('wizard.summaryAgentsNone')
  const dirOk = mode === 'create'
    ? !conflicts.some((conflict) => ['workspace_exists', 'group_is_workspace', 'workspace_id_exists'].includes(conflict.code))
    : !conflicts.some((conflict) => ['dest_exists', 'project_in_workspace'].includes(conflict.code))
  const branchOk = preview.projects.every((project) => !project.branch_exists) && !conflicts.some((conflict) => conflict.code === 'branch_exists')
  const baseOk = preview.projects.every((project) => Boolean(project.base)) && !conflicts.some((conflict) => conflict.code === 'base_missing')
  const checks = [
    {
      ok: dirOk,
      title: t('wizard.checkDir'),
      detail: mode === 'create' ? t('wizard.checkDirCreateDetail', { reference: preview.workspace }) : t('wizard.checkDirAddDetail')
    },
    {
      ok: branchOk,
      title: t('wizard.checkBranchFree'),
      detail: t('wizard.checkBranchFreeDetail', { n: preview.projects.length, branch: preview.branch })
    },
    {
      ok: baseOk,
      title: t('wizard.checkBase'),
      detail: formatListBranches(preview.projects.map((project) => project.base))
    },
    {
      ok: true,
      title: preview.agents ? t('wizard.checkAgents') : t('wizard.checkAgentsNone'),
      detail: preview.agents ? t('wizard.checkAgentsDetail', { path: displayPath(preview.agents) }) : t('wizard.checkAgentsNoneDetail')
    }
  ]
  const passed = checks.filter((check) => check.ok).length

  return (
    <div className="wiz-section" style={{ gap: 10 }}>
      {props.error ? <ErrorBanner code={props.error.code} message={props.error.message} onRetry={props.onRetry} retryLabel={t('wizard.previewRetry')} /> : null}

      <div className="sum-panel">
        <div className="def-row">
          <span className="k">{mode === 'create' ? t('wizard.summaryName') : t('wizard.summaryWorkspace')}</span>
          <span className={mode === 'create' ? 'v name' : 'v mono'} title={mode === 'create' ? name : preview.workspace}>{mode === 'create' ? name : preview.workspace}</span>
        </div>
        <div className="def-row">
          <span className="k">{t('wizard.summaryGroup')}</span>
          <span className="v">{mode === 'create' ? group : props.workspace?.group ?? group}</span>
        </div>
        <div className="def-row">
          <span className="k">{t('wizard.summaryIntent')}</span>
          <span className="v" title={preview.intent ?? props.intent}>{preview.intent ?? props.workspace?.intent ?? (props.intent || '—')}</span>
        </div>
        <div className="def-row">
          <span className="k">{t('wizard.summarySource')}</span>
          <span className="v mono" title={props.directory}>{displayPath(props.directory)}</span>
        </div>
        <div className="def-row">
          <span className="k">{t('wizard.summaryAgents')}</span>
          <span className="v" title={agentsLabel}>{mode === 'add' && !preview.agents ? t('wizard.summaryAgentsExisting') : agentsLabel}</span>
        </div>
        <div className="def-row">
          <span className="k">{t('wizard.summaryBranch')}</span>
          <span className="v mono">{preview.branch}</span>
        </div>
        <div className="def-row wide">
          <span className="k">{t('wizard.summaryWorkspacePath')}</span>
          <span className="v mono" title={preview.path}>{displayPath(preview.path)}</span>
        </div>
      </div>

      <div>
        <div className="block-head">
          <span className="block-title">{t('wizard.projectsTableTitle')}</span>
          <span className="block-note">
            {mode === 'create'
              ? t('wizard.projectsTableNoteCreate', { branches: preview.projects.length, worktrees: preview.projects.length })
              : t('wizard.projectsTableNoteAdd', { branch: preview.branch, worktrees: preview.projects.length })}
          </span>
        </div>
        <div className="cp-table">
          <div className="cp-grid cp-head">
            <span>{t('wizard.colProject')}</span>
            <span>{t('wizard.colBase')}</span>
            <span>{t('wizard.colNewBranch')}</span>
            <span>{t('wizard.colWorktree')}</span>
          </div>
          {preview.projects.map((project) => (
            <div key={project.name} className="cp-grid cp-row">
              <span className="cp-proj">{project.name}</span>
              <span className="cp-base" title={project.base}><GitBranch size={12} aria-hidden="true" /> {project.base}</span>
              <span className="cp-newbranch" title={project.branch}>{project.branch}</span>
              <span className="cp-path" title={project.worktree}>{compactPath(project.worktree)}</span>
            </div>
          ))}
        </div>
      </div>

      <div>
        <div className="block-head">
          <span className="block-title">{t('wizard.precheckTitle')}</span>
          <span className="block-note">
            {conflicts.length > 0 ? t('wizard.precheckConflicts', { n: passed, count: conflicts.length }) : t('wizard.precheckPassed', { n: passed })}
          </span>
        </div>
        <div className={`check-panel ${conflicts.length > 0 ? 'warn' : ''}`}>
          {checks.map((check) => (
            <div key={check.title} className="check-item">
              <span className="check-ico" aria-hidden="true">
                {check.ok ? <Check size={13} /> : <AlertTriangle size={13} />}
              </span>
              <div style={{ minWidth: 0 }}>
                <div className="ct">
                  {check.title}
                  {!check.ok ? <span className="c-amber"> · {t('wizard.checkFailed')}</span> : null}
                </div>
                <div className="cs" title={check.detail}>{check.detail}</div>
              </div>
            </div>
          ))}
        </div>
      </div>

      {conflicts.length > 0 ? (
        <div className="notice red" role="alert">
          <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
          <div className="notice-desc">
            <div className="notice-title">{t('wizard.conflictsTitle')}</div>
            <div className="conflict-list" style={{ marginTop: 6 }}>
              {conflicts.map((conflict, index) => (
                <div key={`${conflict.code}-${index}`} className="conflict-item">
                  <span className="cf-code">{conflict.code}</span>
                  <span className="cf-body">
                    {conflict.message}
                    {conflict.project ? <span className="cf-proj">{conflict.project}</span> : null}
                    {conflict.branch ? <span className="cf-proj">{conflict.branch}</span> : null}
                    {conflict.path ? <span className="cf-proj">{displayPath(conflict.path)}</span> : null}
                  </span>
                </div>
              ))}
            </div>
          </div>
        </div>
      ) : null}

      {mode === 'create' ? (
        <div className="agent-opt">
          <div className="opt-line">
            <span className="opt-label">{t('wizard.afterCreateTitle')}</span>
            <RadioGroup.Root
              className="opt-radio-row"
              value={props.attachAfter ? 'attach' : 'none'}
              onValueChange={(value) => props.onAttachAfterChange(value === 'attach')}
              aria-label={t('wizard.afterCreateTitle')}
            >
              <RadioGroup.Item value="none" className="opt-radio">
                <span className="radio-dot" aria-hidden="true" />
                <span>{t('wizard.afterCreateNone')}</span>
              </RadioGroup.Item>
              <RadioGroup.Item value="attach" className="opt-radio" disabled={!props.orcaAvailable || props.toolsLoading}>
                <span className="radio-dot" aria-hidden="true" />
                <span>{t('wizard.afterCreateAttach')}</span>
              </RadioGroup.Item>
            </RadioGroup.Root>
          </div>
          <div className="opt-desc">{t('wizard.afterCreateDesc')}</div>
          {!props.orcaAvailable && !props.toolsLoading ? (
            <div className="opt-desc" style={{ color: 'var(--amber)' }}>
              {t('wizard.afterCreateUnavailable')}
              {props.orcaReason ? ` · ${props.orcaReason}` : ''}
            </div>
          ) : null}
        </div>
      ) : null}

      {mode === 'add' && props.workspace ? (
        <div className="wiz-note" style={{ display: 'flex', alignItems: 'center', gap: 5 }}>
          <Link2 size={12} aria-hidden="true" /> {t('wizard.addWorkspaceContext', { reference: props.workspace.reference })}
        </div>
      ) : null}
      <div className="task-note">
        <span aria-hidden="true">{t('wizard.taskNote').slice(0, 0)}</span>
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" aria-hidden="true">
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7v5l3 2" />
        </svg>
        <span>{mode === 'create' ? t('wizard.taskNote') : t('wizard.taskNoteAdd')}</span>
      </div>
    </div>
  )
}
