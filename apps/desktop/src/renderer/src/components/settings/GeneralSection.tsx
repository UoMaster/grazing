import { useState } from 'react'
import { Lock, RotateCcw } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useNavigation } from '../../state/navigation'
import { usePrefs } from '../../state/prefs'
import { useToast } from '../../state/toasts'
import { errorParts } from '../../lib/api'
import { Button, Switch } from '../ui'

export function GeneralSection(): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  const toast = useToast()
  const { prefs, update, bootstrap } = usePrefs()
  const [error, setError] = useState<{ code: string; message: string } | null>(null)
  const [busy, setBusy] = useState(false)

  const save = async (patch: Parameters<typeof update>[0]): Promise<void> => {
    setBusy(true)
    nav.setSettingsStatus('saving')
    try {
      await update(patch)
      setError(null)
      nav.setSettingsStatus('saved')
    } catch (caught) {
      const parts = errorParts(caught)
      setError(parts)
      nav.setSettingsStatus('failed')
    } finally {
      setBusy(false)
    }
  }

  const resetSidebar = async (): Promise<void> => {
    await save({ sidebarWidth: 248 })
    toast.toast({ kind: 'success', title: t('settings.generalResetDone') })
  }

  return (
    <div>
      <h1 className="set-title">{t('settings.generalTitle')}</h1>
      <div className="set-sub">{t('settings.generalSub')}</div>

      <section className="set-section" aria-labelledby="settings-window-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="settings-window-heading">{t('settings.generalWindowSection')}</span>
        </div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.generalSidebarWidth')}</span>
              <div className="d">{t('settings.generalSidebarWidthValue', { width: prefs.sidebarWidth })}</div>
            </div>
            <Button variant="secondary" icon={<RotateCcw size={13} aria-hidden="true" />} disabled={busy || prefs.sidebarWidth === 248} onClick={() => void resetSidebar()}>
              {t('settings.generalResetSidebar')}
            </Button>
          </div>
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.restoreLabel')}</span>
              <div className="d">{t('settings.restoreDesc')}</div>
            </div>
            <Switch checked={prefs.restoreWindow} disabled={busy} label={t('settings.restoreLabel')} onCheckedChange={(checked) => void save({ restoreWindow: checked })} />
          </div>
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.footerFontTitle')}</span>
              <div className="d">{t('settings.fontSizeNote')}</div>
            </div>
          </div>
        </div>
      </section>

      <section className="set-section" aria-labelledby="settings-core-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="settings-core-heading">{t('settings.generalCoreSection')}</span>
        </div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.coreLifecycle')}</span>
              <div className="d">{t('settings.coreLifecycleDesc')}</div>
            </div>
            <span className="locked-pill"><Lock size={12} aria-hidden="true" />{t('settings.coreLifecycleLocked')}</span>
          </div>
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.generalQuitTitle')}</span>
              <div className="d">{t('settings.generalQuitDesc')}</div>
            </div>
            <Button variant="dangerQuiet" onClick={() => nav.setQuitDialogOpen(true)}>
              {t('settings.generalQuitButton')}
            </Button>
          </div>
        </div>
      </section>

      <section className="set-section" aria-labelledby="settings-storage-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="settings-storage-heading">{t('settings.generalPrefsPathTitle')}</span>
        </div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.storageTitle')}</span>
              <div className="d">{t('settings.storageValue')}</div>
            </div>
            <span className="mono" style={{ fontSize: 10.5, color: 'var(--text-3)' }}>{bootstrap.platform}</span>
          </div>
          <div className="set-row">
            <div className="txt">
              <div className="d">{t('settings.generalPrefsPathDesc')}</div>
            </div>
          </div>
        </div>
      </section>

      {error ? (
        <div className="inline-error" role="alert" style={{ marginTop: 12 }}>
          {t('settings.saveFailed')} · {error.code} · {error.message}
        </div>
      ) : null}
    </div>
  )
}
