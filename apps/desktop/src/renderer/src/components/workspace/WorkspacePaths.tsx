import { useTranslation } from 'react-i18next'
import type { WorkspaceDetails } from '@shared/types'
import { displayPath } from '../../lib/paths'
import { CopyIconButton } from '../ui'

export function WorkspacePaths({ workspace }: { workspace: WorkspaceDetails }): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <section aria-labelledby="paths-heading">
      <div className="sec-head-row">
        <span className="sec-title" id="paths-heading">{t('workspace.pathsTitle')}</span>
        <span className="sec-note">{t('workspace.pathsCopyable')}</span>
      </div>
      <div className="panel" role="list" aria-label={t('workspace.pathsLabel')}>
        <div className="path-row" role="listitem">
          <span className="k">{t('workspace.pathWorkspace')}</span>
          <span className="v" title={workspace.path}>{displayPath(workspace.path)}</span>
          <CopyIconButton text={workspace.path} label={t('workspace.railCopyPath')} />
        </div>
        <div className="path-row" role="listitem">
          <span className="k">{t('workspace.pathSource')}</span>
          <span className="v" title={workspace.source}>{displayPath(workspace.source)}</span>
          <CopyIconButton text={workspace.source} label={t('workspace.pathCopySource')} />
        </div>
      </div>
    </section>
  )
}
