import { useTranslation } from 'react-i18next'
import { Button, Keycap } from '../ui'
import type { WizardStepId } from './wizardTypes'

export function WizardFooter({
  exec,
  stepId,
  stepIndex,
  submitting,
  previewReady,
  primaryDisabled,
  primaryDisabledReason,
  primaryLabel,
  hintPrimaryLabel,
  onClose,
  onBack,
  onPrimary
}: {
  exec: boolean
  stepId: WizardStepId
  stepIndex: number
  submitting: boolean
  previewReady: boolean
  primaryDisabled: boolean
  primaryDisabledReason: string | null
  primaryLabel: string
  hintPrimaryLabel: string
  onClose: () => void
  onBack: () => void
  onPrimary: () => void
}): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div className="create-foot">
      <div className="foot-hints">
        <span className="keyhint"><Keycap>esc</Keycap> {t('wizard.cancel')}</span>
        {!exec ? <span className="keyhint"><Keycap>⌘↩</Keycap> {hintPrimaryLabel}</span> : null}
        {!exec && primaryDisabledReason ? (
          <span className="foot-reason" role="status" title={primaryDisabledReason}>{primaryDisabledReason}</span>
        ) : null}
      </div>
      <div className="foot-btns">
        {exec ? (
          <Button variant="secondary" onClick={onClose}>{t('wizard.execCloseBackground')}</Button>
        ) : (
          <>
            {stepIndex > 0 ? (
              <Button variant="secondary" onClick={onBack} disabled={submitting}>{t('wizard.back')}</Button>
            ) : null}
            <Button variant="primary" onClick={onPrimary} disabled={primaryDisabled} loading={submitting}>
              {submitting ? (stepId === 'preview' && previewReady ? t('wizard.revalidating') : t('wizard.submitting')) : primaryLabel}
            </Button>
          </>
        )}
      </div>
    </div>
  )
}
