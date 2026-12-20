import { X } from 'lucide-react'
import { useTranslation } from 'react-i18next'

export function WizardHead({
  title,
  subtitle,
  onClose
}: {
  title: string
  subtitle: string
  onClose: () => void
}): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div className="create-head">
      <div className="create-title">{title}</div>
      <div className="create-sub">{subtitle}</div>
      <div className="create-close">
        <button type="button" className="icon-btn subtle" aria-label={t('wizard.close')} onClick={onClose}>
          <X size={15} aria-hidden="true" />
        </button>
      </div>
    </div>
  )
}
