import { AlertTriangle, ChevronLeft } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { ProjectStatus, StatusOutput, WorkspaceDetails } from '@shared/types'
import { formatRelative, shortHash } from '../../lib/format'
import { useNow } from '../../lib/hooks'
import { Spinner } from '../ui'

interface WorkspaceProjectsTableProps {
  workspace: WorkspaceDetails
  status: StatusOutput | undefined
  loading: boolean
  errorCode: string | null
  errorMessage: string | null
  isFetching: boolean
  onRetry: () => void
}

export function WorkspaceProjectsTable(props: WorkspaceProjectsTableProps): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const now = useNow()
  const { workspace, status } = props
  const dirtyProjects = status ? status.projects.filter((project) => project.present && (project.dirty > 0 || project.staged > 0 || project.unstaged > 0)).length : 0

  return (
    <section aria-labelledby="projects-heading">
      <div className="sec-head-row">
        <span className="sec-title" id="projects-heading">{t('workspace.projectsTitle')}</span>
        <span className="sec-note">
          {status
            ? t('workspace.projectsNote', { projects: status.projects.length, dirty: dirtyProjects })
            : t('workspace.metaProjects', { count: workspace.projects.length })}
          {props.isFetching ? <Spinner /> : null}
        </span>
      </div>
      <div className="panel">
        <div role="grid" aria-label={t('workspace.projectsTitle')} aria-rowcount={1 + Math.max(workspace.projects.length, status?.projects.length ?? 0)} aria-colcount={5} aria-busy={props.loading}>
          <div className="pt-grid pt-head" role="row" aria-rowindex={1}>
            <div role="columnheader">{t('workspace.colProject')}</div>
            <div role="columnheader">{t('workspace.colBranchBase')}</div>
            <div role="columnheader">{t('workspace.colChanges')}</div>
            <div role="columnheader">{t('workspace.colSync')}</div>
            <div role="columnheader">{t('workspace.colCommit')}</div>
          </div>
          {props.loading ? (
            Array.from({ length: Math.max(1, workspace.projects.length) }).map((_, index) => (
              <div key={index} className="pt-grid pt-row" role="row" aria-rowindex={index + 2}>
                <div role="gridcell"><span className="skeleton skeleton-line" style={{ width: 84, display: 'block' }} /></div>
                <div role="gridcell"><span className="skeleton skeleton-line" style={{ width: 140, display: 'block' }} /></div>
                <div role="gridcell"><span className="skeleton skeleton-line" style={{ width: 64, display: 'block' }} /></div>
                <div role="gridcell"><span className="skeleton skeleton-line" style={{ width: 54, display: 'block' }} /></div>
                <div role="gridcell"><span className="skeleton skeleton-line" style={{ width: '60%', display: 'block' }} /></div>
              </div>
            ))
          ) : props.errorCode ? (
            <div style={{ padding: 12 }}>
              <div className="inline-error" role="alert">
                <AlertTriangle size={13} aria-hidden="true" />
                <span className="grow">{props.errorCode} · {props.errorMessage}</span>
                <button type="button" className="link-btn" onClick={props.onRetry}>{t('diff.patchRetry')}</button>
              </div>
            </div>
          ) : (
            (status?.projects ?? []).map((project, index) => (
              <ProjectRow key={project.name} project={project} rowIndex={index + 2} now={now} lang={lang} />
            ))
          )}
        </div>
      </div>
    </section>
  )
}

function ProjectRow({ project, rowIndex, now, lang }: { project: ProjectStatus; rowIndex: number; now: number; lang: string }): React.JSX.Element {
  const { t } = useTranslation()
  const changeSub = [t('workspace.changeSplit', { unstaged: project.unstaged, staged: project.staged })]
  const dirty = project.dirty
  return (
    <div className="pt-grid pt-row" role="row" aria-rowindex={rowIndex}>
      <div role="gridcell">
        <div className="pj-name">{project.name}</div>
        <div className="p-present">
          <span className={`dot ${project.present ? 'green' : 'red'}`} aria-hidden="true" />
          <span>{project.present ? t('workspace.worktreePresent') : t('workspace.worktreeMissing')}</span>
        </div>
      </div>
      <div role="gridcell" style={{ minWidth: 0 }}>
        <div className="p-branch" title={project.branch ?? ''}>{project.branch ?? t('workspace.branchNone')}</div>
        <div className="p-base" title={project.base_error ?? project.base ?? ''}>
          <span className="arrow" aria-hidden="true">←</span>
          {project.base_error ? (
            <span className="c-red">{t('workspace.projectBaseError', { message: project.base_error })}</span>
          ) : (
            <>
              {t('workspace.basePrefix', { base: '' }).trim()} <span className="mono">{project.base ?? '—'}</span>
            </>
          )}
        </div>
        {project.error ? (
          <div className="p-base c-red truncate" title={project.error}>{t('workspace.projectError', { message: project.error })}</div>
        ) : null}
      </div>
      <div role="gridcell">
        {!project.present ? (
          <>
            <div className="p-chg">{t('overview.missingWorktree')}</div>
          </>
        ) : dirty > 0 ? (
          <>
            <div className="p-chg amber">{t('workspace.changeFiles', { count: dirty })}</div>
            <div className="p-sub">{changeSub.join(' · ')}</div>
          </>
        ) : (
          <div className="p-chg">{t('workspace.changeClean')}</div>
        )}
      </div>
      <div role="gridcell">
        <div className="p-sync">
          <span>↑ {project.ahead ?? '—'}</span>&nbsp;&nbsp;
          <span className={`down ${project.behind && project.behind > 0 ? 'warn' : ''}`}>↓ {project.behind ?? '—'}</span>
        </div>
        <div className="p-sub">
          <span className={project.unpushed && project.unpushed > 0 ? 'c-amber' : ''}>{t('workspace.syncUnpushed', { n: project.unpushed ?? '—', c: project.conflicts })}</span>
        </div>
      </div>
      <div role="gridcell" className="p-commit">
        {project.last_commit ? (
          <>
            <div className="s" title={project.last_commit.subject}>{project.last_commit.subject}</div>
            <div className="m">
              <span className="hash">{shortHash(project.last_commit.hash)}</span> · {formatRelative(project.last_commit.timestamp, now, lang, t)}
            </div>
          </>
        ) : (
          <div className="s c-muted">{t('overview.commitNone')}</div>
        )}
      </div>
    </div>
  )
}

export function MissingBaseArrow(): React.JSX.Element {
  return <ChevronLeft size={10} aria-hidden="true" />
}
