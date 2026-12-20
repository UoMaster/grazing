import { useTranslation } from 'react-i18next'
import { ArrowRight } from 'lucide-react'
import type { WorkspaceDetails } from '@shared/types'
import type { StatusEntry } from '../../lib/overview'
import { useDiffFilesQuery } from '../../state/queries'
import { displayPath } from '../../lib/paths'
import { formatBytes, formatDateTime, formatDateTimeWithRelative, formatRelative, shortHash } from '../../lib/format'
import { CopyIconButton } from '../ui'

interface OverviewInspectorProps {
  workspace: WorkspaceDetails
  entry: StatusEntry | undefined
  statusesComplete: boolean
  diskBytes: number | null
  now: number
  onOpenReader: (options?: { project?: string | null; path?: string | null }) => void
  onOpenDetail: () => void
}

export function OverviewInspector(props: OverviewInspectorProps): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const { workspace, entry } = props
  const status = entry?.data
  const statusLoading = !status && !entry?.isError
  const diffQuery = useDiffFilesQuery(workspace.id, 'working', true)
  const diff = diffQuery.data
  const files = diff?.files ?? []
  const additions = files.reduce((sum, file) => sum + file.additions, 0)
  const deletions = files.reduce((sum, file) => sum + file.deletions, 0)
  const shownPath = displayPath(workspace.path)
  const slash = shownPath.lastIndexOf('/')
  const pathDir = slash >= 0 ? shownPath.slice(0, slash + 1) : ''
  const pathName = slash >= 0 ? shownPath.slice(slash + 1) : shownPath
  const commits = (status?.projects ?? []).filter((project) => project.last_commit !== null)
  const changed = status ? status.summary.dirty : workspace.projects.reduce((sum, project) => sum + project.changes, 0)
  const isDirty = changed > 0 || (status ? status.summary.conflicts > 0 || status.summary.unpushed > 0 : false)
  const statusItems: string[] = []
  if (status) {
    statusItems.push(changed > 0 ? t('overview.changeFiles', { count: changed }) : t('overview.clean'))
    if (status.summary.behind > 0) statusItems.push(t('overview.behindOf', { n: status.summary.behind }))
    statusItems.push(`${t('overview.colUnpushed')} ${status.summary.unpushed}`)
    statusItems.push(`${t('overview.colConflicts')} ${status.summary.conflicts}`)
  }
  const visibleFiles = files.slice(0, 6)

  return (
    <aside className="inspector" aria-label={t('overview.inspectorEyebrow')}>
      <div className="insp-eyebrow">{t('overview.inspectorEyebrow')}</div>
      <div className="insp-title">{workspace.intent?.trim() || workspace.name}</div>
      <div className="insp-ref">{workspace.reference}</div>
      <div className="insp-status">
        {statusLoading ? (
          <span className="st">
            <span className="dot hollow" aria-hidden="true" />
            {t('overview.loadingStatus')}
          </span>
        ) : entry?.isError ? (
          <span className="st">
            <span className="dot red" aria-hidden="true" />
            {t('overview.statusUnavailable')}
          </span>
        ) : (
          <>
            <span className="st">
              <span className={`dot ${isDirty ? 'amber' : 'green'}`} aria-hidden="true" />
              {statusItems[0]}
            </span>
            {statusItems.slice(1).map((item) => (
              <span key={item} style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <span className="sep" aria-hidden="true">·</span>
                {item}
              </span>
            ))}
          </>
        )}
      </div>

      <div className="insp-section">
        <div className="sec-head">
          <span className="sec-label">{t('overview.inspectorHistory')}</span>
        </div>
        <div className="meta-row">
          <span className="k">{t('overview.historyCreated')}</span>
          <span className="v">{formatDateTime(workspace.created_at, lang)}</span>
        </div>
        <div className="meta-row">
          <span className="k">{t('overview.historyUpdated')}</span>
          <span className="v">{formatDateTimeWithRelative(workspace.updated_at, props.now, lang, t)}</span>
        </div>
        <div className="meta-row">
          <span className="k">{t('overview.inspectorDisk')}</span>
          <span className="v">{props.diskBytes !== null ? formatBytes(props.diskBytes, 2) : '—'}</span>
        </div>
        <div className="meta-row">
          <span className="k">{t('overview.inspectorAgents')}</span>
          <span className="v">{workspace.agents ? t('overview.inspectorAgentsCopied') : t('overview.inspectorAgentsNotCopied')}</span>
        </div>
        <div className="sec-head" style={{ marginTop: 8 }}>
          <span className="sec-label">{t('overview.inspectorPath')}</span>
          <CopyIconButton text={workspace.path} label={t('overview.copyPathLabel')} />
        </div>
        <div className="path-val path-row">
          <span className="grow">
            <span className="dim" style={{ display: 'block', overflow: 'hidden', textOverflow: 'ellipsis' }}>{pathDir}</span>
            <span style={{ display: 'block', overflow: 'hidden', textOverflow: 'ellipsis', color: 'var(--text)' }}>{pathName}</span>
          </span>
        </div>
      </div>

      <div className="insp-section">
        <div className="sec-head">
          <span className="sec-label">{t('overview.inspectorPending')}</span>
          <span className="sec-meta">
            {diffQuery.isPending ? '…' : diff ? `${t('overview.inspectorFiles', { count: files.length })} · +${additions} −${deletions}` : ''}
          </span>
        </div>
        {diffQuery.isPending ? (
          <div className="insp-loading" aria-label={t('overview.inspectorDiffLoading')}>
            <span className="skeleton skeleton-line" style={{ width: '82%' }} />
            <span className="skeleton skeleton-line" style={{ width: '64%' }} />
          </div>
        ) : diffQuery.isError ? (
          <div className="inline-error" role="alert">
            <span className="grow">{t('overview.inspectorDiffError')}</span>
            <button type="button" className="link-btn" onClick={() => void diffQuery.refetch()}>
              {t('overview.inspectorDiffRetry')}
            </button>
          </div>
        ) : files.length === 0 ? (
          <div className="insp-empty">{t('overview.inspectorNoChanges')}</div>
        ) : (
          <>
            {visibleFiles.map((file) => (
              <button
                key={`${file.project}:${file.path}`}
                type="button"
                className="file-item insp-file-btn"
                onClick={() => props.onOpenReader({ project: file.project, path: file.path })}
              >
                <div className="file-top">
                  <span className="m-badge" aria-hidden="true">M</span>
                  <span className="file-path" title={file.path}>{file.path}</span>
                  <span className="file-stat">
                    {file.binary ? (
                      <span className="c-muted">{t('overview.binaryShort')}</span>
                    ) : (
                      <>
                        <span className="add">+{file.additions}</span> <span className="del">−{file.deletions}</span>
                      </>
                    )}
                  </span>
                </div>
                <div className="file-sub">
                  <span>{file.project}</span>
                  <span className="sep" aria-hidden="true">·</span>
                  <span>{file.binary ? t('overview.binaryShort') : t('workspace.pendingKindUnstaged')}</span>
                </div>
              </button>
            ))}
            {files.length > visibleFiles.length ? (
              <div className="insp-empty">{t('overview.inspectorFiles', { count: files.length - visibleFiles.length })}</div>
            ) : null}
            <button type="button" className="insp-link" onClick={() => props.onOpenReader()}>
              {t('overview.inspectorOpenReader')} <ArrowRight size={13} aria-hidden="true" />
            </button>
          </>
        )}
      </div>

      <div className="insp-section">
        <div className="sec-head">
          <span className="sec-label">{t('overview.inspectorRecent')}</span>
          <span className="sec-meta">{t('overview.groupProjects', { n: workspace.projects.length })}</span>
        </div>
        {statusLoading ? (
          <div className="insp-loading">
            <span className="skeleton skeleton-line" style={{ width: '76%' }} />
            <span className="skeleton skeleton-line" style={{ width: '58%' }} />
          </div>
        ) : commits.length === 0 ? (
          <div className="insp-empty">{t('overview.inspectorNoCommits')}</div>
        ) : (
          commits.slice(0, 4).map((project) => (
            <div key={project.name} className="commit-item">
              <div className="ci-proj">{project.name}</div>
              <div className="ci-subj" title={project.last_commit?.subject ?? ''}>{project.last_commit?.subject}</div>
              <div className="ci-meta">
                <span className="hash">{shortHash(project.last_commit?.hash)}</span> ·{' '}
                {project.last_commit ? formatRelative(project.last_commit.timestamp, props.now, lang, t) : '—'}
              </div>
            </div>
          ))
        )}
      </div>

      <div className="insp-foot">
        <button type="button" className="btn btn-secondary" onClick={props.onOpenDetail}>
          {t('overview.inspectorViewDetail')} <ArrowRight size={13} aria-hidden="true" />
        </button>
      </div>
    </aside>
  )
}
