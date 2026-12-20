import { AlertTriangle } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Modal, Spinner } from '../ui'

export interface DiffTextState {
  loading: boolean
  text: string | null
  error: { code: string; message: string } | null
}

export function DiffTextDialog({
  open,
  state,
  onOpenChange
}: {
  open: boolean
  state: DiffTextState
  onOpenChange: (open: boolean) => void
}): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <Modal
      open={open}
      onOpenChange={onOpenChange}
      srTitle={t('diff.textDialogTitle')}
      srDescription={t('diff.textDialogDesc')}
      className="sheet text-dialog panel-motion"
    >
      <div className="dialog-head">
        <div className="dh-text">
          <div className="dialog-title">{t('diff.textDialogTitle')}</div>
          <div className="dialog-sub">{t('diff.textDialogDesc')}</div>
        </div>
        <button type="button" className="icon-btn" aria-label={t('close')} onClick={() => onOpenChange(false)}>
          <span aria-hidden="true">×</span>
        </button>
      </div>
      <div className="td-body">
        {state.loading ? (
          <div className="pv-loading"><Spinner /> {t('loading')}</div>
        ) : state.error ? (
          <div className="inline-error" role="alert">
            <AlertTriangle size={13} aria-hidden="true" />
            <span className="grow">{state.error.code} · {state.error.message}</span>
          </div>
        ) : state.text ? (
          <pre tabIndex={0}>{state.text}</pre>
        ) : (
          <div className="pv-empty">{t('diff.textDialogEmpty')}</div>
        )}
      </div>
    </Modal>
  )
}
