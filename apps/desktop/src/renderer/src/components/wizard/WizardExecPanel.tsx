import { useTranslation } from 'react-i18next'
import { JobExecutionPanel, type JobFailureInfo } from '../JobExecutionPanel'
import { Button } from '../ui'
import type { WizardMode } from './wizardTypes'

export function WizardExecPanel({
  jobId,
  workspaceLabel,
  mode,
  onSucceeded,
  onFailure,
  onBackToEdit
}: {
  jobId: string
  workspaceLabel: string
  mode: WizardMode
  onSucceeded: (job: { id: string }) => void
  onFailure: (info: JobFailureInfo) => void
  onBackToEdit: () => void
}): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <JobExecutionPanel
      jobId={jobId}
      title={mode === 'create' ? t('wizard.execTitleCreate') : t('wizard.execTitleAdd')}
      workspaceLabel={workspaceLabel}
      note={t('wizard.execKeepOpen')}
      onSucceeded={onSucceeded}
      onFailure={onFailure}
      failureActions={() => (
        <Button variant="secondary" onClick={onBackToEdit}>
          {t('wizard.execBackToEdit')}
        </Button>
      )}
    />
  )
}
