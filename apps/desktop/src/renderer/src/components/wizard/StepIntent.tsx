import { Lightbulb } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { WizardError } from './wizardTypes'
import { Button } from '../ui'
interface StepIntentProps {
  intent: string
  onIntentChange: (value: string) => void
  name: string
  onNameChange: (value: string) => void
  nameError: string | null
  nameHint: string
  suggestions: string[]
  suggesting: boolean
  suggestError: WizardError | null
  onSuggest: () => void
  canSuggest: boolean
  intentRef?: React.RefObject<HTMLTextAreaElement | null>
  nameRef?: React.RefObject<HTMLInputElement | null>
}

export function StepIntent(props: StepIntentProps): React.JSX.Element {
  const { t } = useTranslation()
  const { intent, name, nameError, suggestions, suggesting } = props
  return (
    <div className="wiz-section" style={{ gap: 14 }}>
      <div className="wiz-section">
        <label className="field-label" htmlFor="wizard-intent">{t('wizard.intentLabel')}</label>
        <textarea
          id="wizard-intent"
          ref={props.intentRef}
          className="textarea"
          rows={3}
          value={intent}
          onChange={(event) => props.onIntentChange(event.target.value)}
          placeholder={t('wizard.intentPlaceholder')}
        />
        <div className="field-hint">{t('wizard.intentHint')}</div>
      </div>

      <div className="wiz-section">
        <label className="field-label" htmlFor="wizard-name">{t('wizard.nameLabel')}</label>
        <input
          id="wizard-name"
          ref={props.nameRef}
          className="input mono"
          value={name}
          onChange={(event) => props.onNameChange(event.target.value)}
          placeholder={t('wizard.namePlaceholder')}
          aria-invalid={Boolean(nameError)}
          aria-describedby="wizard-name-help"
          spellCheck={false}
          autoCapitalize="off"
          autoCorrect="off"
        />
        <div id="wizard-name-help">
          {nameError ? <div className="field-error" role="alert">{nameError}</div> : <div className="field-hint">{props.nameHint}</div>}
        </div>
      </div>

      <div className="wiz-section">
        <div className="wiz-row" style={{ alignItems: 'center' }}>
          <Button
            variant="secondary"
            icon={suggesting ? undefined : <Lightbulb size={14} aria-hidden="true" />}
            loading={suggesting}
            disabled={!props.canSuggest || suggesting}
            onClick={props.onSuggest}
          >
            {suggesting ? t('wizard.suggesting') : t('wizard.suggestButton')}
          </Button>
          {!props.canSuggest && !suggesting ? (
            <span className="wiz-note">{intent.trim().length === 0 ? t('wizard.suggestNeedsIntent') : t('wizard.suggestNeedsProjects')}</span>
          ) : null}
        </div>
        {props.suggestError ? (
          <div className="inline-error" role="alert">
            {t('wizard.suggestError', { message: `${props.suggestError.code} · ${props.suggestError.message}` })}
          </div>
        ) : null}
        {suggestions.length > 0 ? (
          <div className="suggestion-row" role="group" aria-label={t('wizard.suggestionsLabel')}>
            {suggestions.map((suggestion) => (
              <button
                key={suggestion}
                type="button"
                className={`suggest-chip ${name === suggestion ? 'selected' : ''}`}
                onClick={() => props.onNameChange(suggestion)}
                aria-pressed={name === suggestion}
              >
                {suggestion}
              </button>
            ))}
          </div>
        ) : null}
      </div>
    </div>
  )
}
