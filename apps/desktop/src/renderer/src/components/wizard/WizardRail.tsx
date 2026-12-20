import { Check } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { BrandMark } from '../BrandMark'
import { wizardRailSubtitle } from './wizardText'
import type { WizardMode, WizardStepDef } from './wizardTypes'

export function WizardRail({
  mode,
  steps,
  stepIndex,
  exec,
  selectedCount,
  trimmedName
}: {
  mode: WizardMode
  steps: WizardStepDef[]
  stepIndex: number
  exec: boolean
  selectedCount: number
  trimmedName: string
}): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div className="step-rail">
      <div className="rail-brand">
        <BrandMark size={17} />
        <span className="t">{mode === 'create' ? t('wizard.createTitle') : t('wizard.addTitle')}</span>
      </div>
      <div role="list" aria-label={t('wizard.stepLabel')}>
        {steps.map((step, index) => {
          const done = exec ? true : index < stepIndex
          const current = !exec && index === stepIndex
          return (
            <div key={step.id} role="listitem" className={`step ${done ? 'done' : ''} ${current ? 'current' : ''}`} aria-current={current ? 'step' : undefined}>
              <span className="step-dot" aria-hidden="true">{done ? <Check size={11} strokeWidth={3} /> : index + 1}</span>
              <div className="step-body">
                <div className="step-title">{t(step.titleKey)}</div>
                <div className="step-sub">{wizardRailSubtitle(t, step.id, { mode, selectedCount, trimmedName })}</div>
              </div>
            </div>
          )
        })}
      </div>
      <div className="rail-tip">
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" aria-hidden="true">
          <path d="M12 3 5 6v5c0 4.4 2.9 8.3 7 10 4.1-1.7 7-5.6 7-10V6l-7-3Z" />
        </svg>
        <span>{mode === 'create' ? t('wizard.railTip') : t('wizard.railTipAdd')}</span>
      </div>
    </div>
  )
}
