import { useRef, useState } from 'react'
import { AlertTriangle } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { errorParts } from '../lib/api'
import { Modal, Spinner } from './ui'

export function QuitDialog({ onClose }: { onClose: () => void }): React.JSX.Element {
  const { t } = useTranslation()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<{ code: string; message: string } | null>(null)
  const cancelRef = useRef<HTMLButtonElement>(null)

  const confirm = async (): Promise<void> => {
    setBusy(true)
    setError(null)
    try {
      const result = await window.grazing.quitAndStopCore()
      if (!result.ok && result.error) setError(result.error)
    } catch (caught) {
      setError(errorParts(caught))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open && !busy) onClose()
      }}
      srTitle={t('settings.quitDialogTitle')}
      srDescription={t('settings.quitDialogDesc')}
      className="sheet confirm-sheet panel-motion"
      onOpenAutoFocus={(event) => {
        event.preventDefault()
        cancelRef.current?.focus()
      }}
    >
      <div className="dialog-head">
        <div className="rm-ico"><AlertTriangle size={15} aria-hidden="true" /></div>
        <div className="dh-text">
          <div className="dialog-title">{t('settings.quitDialogTitle')}</div>
          <div className="dialog-sub">{t('settings.quitDialogDesc')}</div>
        </div>
      </div>
      {error ? (
        <div className="confirm-body">
          <div className="inline-error" role="alert">{t('settings.quitDialogError', { message: `${error.code} · ${error.message}` })}</div>
        </div>
      ) : null}
      <div className="dialog-foot">
        <button ref={cancelRef} type="button" className="btn btn-secondary" onClick={onClose} disabled={busy}>
          {t('settings.quitDialogCancel')}
        </button>
        <button type="button" className="btn btn-danger" onClick={() => void confirm()} disabled={busy}>
          {busy ? <Spinner /> : null}
          {busy ? t('settings.quitDialogBusy') : t('settings.quitDialogConfirm')}
        </button>
      </div>
    </Modal>
  )
}
