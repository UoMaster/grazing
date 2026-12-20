import * as Tabs from '@radix-ui/react-tabs'
import { ArrowRight, FolderGit2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { WorkspaceTab } from '@shared/types'
import { useCore } from '../../state/coreContext'
import { useNavigation } from '../../state/navigation'
import { useDiffFilesQuery, useSnapshotQuery, useStatusQueries } from '../../state/queries'
import { errorParts } from '../../lib/api'
import { workspaceTitle } from '../../lib/grouping'
import { formatClock, formatDateTime } from '../../lib/format'
import { WorkspaceActivity } from './WorkspaceActivity'
import { WorkspaceChanges } from './WorkspaceChanges'
import { WorkspacePaths } from './WorkspacePaths'
import { WorkspaceProjectsTable } from './WorkspaceProjectsTable'
import { WorkspaceRail } from './WorkspaceRail'
import { EmptyState } from '../ui'
import { DiffView } from '../diff/DiffView'

export function WorkspaceView({ workspaceId }: { workspaceId: string }): React.JSX.Element {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const nav = useNavigation()
  const core = useCore()
  const snapshotQuery = useSnapshotQuery()
  const workspace = snapshotQuery.data?.workspaces.find((item) => item.id === workspaceId)
  const statusResult = useStatusQueries(workspace ? [workspaceId] : [])[0]
  const workingDiff = useDiffFilesQuery(workspaceId, 'working', Boolean(workspace))
  const tab: WorkspaceTab = nav.view.kind === 'workspace' ? nav.view.tab : 'overview'

  if (!workspace) {
    return (
      <div className="wd-tabpanel">
        <EmptyState
          icon={<FolderGit2 size={19} aria-hidden="true" />}
          title={t('workspace.notFoundTitle')}
          desc={t('workspace.notFoundDesc')}
          action={
            <button type="button" className="btn btn-secondary" onClick={() => nav.navigateOverview()}>
              {t('workspace.notFoundAction')}
            </button>
          }
        />
      </div>
    )
  }

  const status = statusResult?.data
  const statusLoading = Boolean(statusResult && statusResult.isPending && !status)
  const statusError = statusResult?.isError ? errorParts(statusResult.error) : null
  const changed = status ? status.summary.dirty : workspace.projects.reduce((sum, project) => sum + project.changes, 0)
  const isDirty = changed > 0 || Boolean(status && (status.summary.conflicts > 0 || status.summary.unpushed > 0))
  const diffFiles = workingDiff.data?.files ?? []
  const additions = diffFiles.reduce((sum, file) => sum + file.additions, 0)
  const deletions = diffFiles.reduce((sum, file) => sum + file.deletions, 0)
  const updatedAt = statusResult?.dataUpdatedAt ?? 0
  const summary = status?.summary

  const statusParts: string[] = []
  if (status) {
    statusParts.push(changed > 0 ? t('workspace.changeFiles', { count: changed }) : t('workspace.changeClean'))
    statusParts.push(`${t('overview.metricBehind')} ${summary?.behind ?? 0}`)
    statusParts.push(`${t('overview.colUnpushed')} ${summary?.unpushed ?? 0}`)
    statusParts.push(`${t('overview.colConflicts')} ${summary?.conflicts ?? 0}`)
  }

  return (
    <>
      <div className="wd-head">
        <div className="wd-statusline">
          {statusLoading ? (
            <span className="st">
              <span className="dot hollow" aria-hidden="true" />
              {t('overview.loadingStatus')}
            </span>
          ) : statusError ? (
            <span className="st" style={{ color: 'var(--red)' }}>
              <span className="dot red" aria-hidden="true" />
              {t('overview.statusUnavailable')}
            </span>
          ) : (
            <span className="st">
              <span className={`dot ${isDirty ? 'amber' : 'green'}`} aria-hidden="true" />
              {statusParts.map((part, index) => (
                <span key={part} style={{ display: 'inline-flex', alignItems: 'center', gap: 7 }}>
                  {index > 0 ? <span className="sep" aria-hidden="true">·</span> : null}
                  {part}
                </span>
              ))}
            </span>
          )}
          <span className="right">
            {statusError
              ? t('overview.statusUnavailable')
              : updatedAt > 0
                ? t('workspace.statusUpdatedAt', { time: formatClock(updatedAt, lang) })
                : ''}
          </span>
        </div>
        <div className="wd-titlerow">
          <h1 className="wd-title">{workspaceTitle(workspace)}</h1>
          <div className="wd-title-actions">
            {workingDiff.data ? (
              <span className="wd-stat">
                {t('workspace.statFiles', { count: diffFiles.length })} ·{' '}
                <span className="add">+{additions}</span> <span className="del">−{deletions}</span>
              </span>
            ) : null}
            {tab !== 'changes' ? (
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => nav.openWorkspaceChanges(workspace.id, { mode: 'working' })}
                disabled={core.status !== 'connected'}
              >
                {t('workspace.openChanges')}
                <ArrowRight size={14} aria-hidden="true" />
              </button>
            ) : null}
          </div>
        </div>
        <div className="wd-meta">
          <span className="ref">{workspace.reference}</span>
          <span className="sep" aria-hidden="true">·</span>
          <span>{t('workspace.metaProjects', { count: workspace.projects.length })}</span>
          <span className="sep" aria-hidden="true">·</span>
          <span>{workspace.agents ? t('workspace.metaAgents') : t('workspace.metaAgentsNone')}</span>
          <span className="sep" aria-hidden="true">·</span>
          <span>{t('workspace.metaCreated', { time: formatDateTime(workspace.created_at, lang) })}</span>
        </div>
      </div>

      <Tabs.Root
        value={tab}
        activationMode="manual"
        onValueChange={(value) => {
          nav.setWorkspaceTab(value as WorkspaceTab)
        }}
        className="wd-tabpanel"
      >
        <div className="wd-tabs-wrap">
          <Tabs.List className="tabs-list" aria-label={t('workspace.tabsLabel')}>
            <Tabs.Trigger value="overview" className="tab">
              {t('workspace.tabOverview')}
            </Tabs.Trigger>
            <Tabs.Trigger value="changes" className="tab">
              {t('workspace.tabChanges')} <span className="n">{changed}</span>
            </Tabs.Trigger>
            <Tabs.Trigger value="activity" className="tab">
              {t('workspace.tabActivity')}
            </Tabs.Trigger>
          </Tabs.List>
        </div>

        <Tabs.Content value="overview">
          <div className="wd-body">
            <div className="wd-left">
              <WorkspaceProjectsTable
                workspace={workspace}
                status={status}
                loading={statusLoading}
                errorCode={statusError?.code ?? null}
                errorMessage={statusError?.message ?? null}
                isFetching={Boolean(statusResult?.isFetching)}
                onRetry={() => void statusResult?.refetch()}
              />
              <WorkspaceChanges
                workspaceId={workspace.id}
                diffQuery={workingDiff}
                onOpenDiff={(options) => nav.openWorkspaceChanges(workspace.id, { mode: 'working', project: options?.project ?? null, path: options?.path ?? null })}
              />
              <WorkspacePaths workspace={workspace} />
            </div>
            <WorkspaceRail
              workspace={workspace}
              status={status}
              statusLoading={statusLoading}
              onAttach={() => nav.setAttachWorkspaceId(workspace.id)}
              onRemove={() => nav.setRemoveWorkspaceId(workspace.id)}
            />
          </div>
        </Tabs.Content>

        <Tabs.Content value="changes" className="wd-changes-tab">
          <DiffView workspaceId={workspace.id} embedded />
        </Tabs.Content>

        <Tabs.Content value="activity">
          <WorkspaceActivity workspace={workspace} />
        </Tabs.Content>
      </Tabs.Root>
    </>
  )
}
