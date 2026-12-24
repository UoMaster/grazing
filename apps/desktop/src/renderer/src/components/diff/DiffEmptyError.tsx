import { AlertTriangle } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '../ui'

interface DiffEmptyErrorProps {
  errors: [string, string][]
  onRetry: () => void
}

export function DiffEmptyError({ errors, onRetry }: DiffEmptyErrorProps): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div className="diff-state error" role="alert">
      <div className="ds-ico"><AlertTriangle size={19} aria-hidden="true" /></div>
      <div className="ds-title">{t('diff.filesError')}</div>
      <div className="ds-desc">
        {errors.slice(0, 3).map(([project, message], index) => (
          <div key={`${project}-${index}`}><b>{project}</b>: {message}</div>
        ))}
      </div>
      <div className="ds-actions">
        <Button variant="secondary" onClick={onRetry}>{t('diff.filesRetry')}</Button>
      </div>
    </div>
  )
}
