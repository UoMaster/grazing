import { Copy, RefreshCw, Shield } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { Diagnostics } from '@shared/types'
import { useCore } from '../state/coreContext'
import { usePrefs } from '../state/prefs'
import { useToast } from '../state/toasts'
import { copyToClipboard, errorParts } from '../lib/api'
import { Spinner } from './ui'

function asError(value: unknown): { code: string; message: string } | null {
  if (!value) return null
  if (typeof value === 'object' && 'code' in value && 'message' in value) {
    const record = value as { code?: unknown; message?: unknown }
    if (typeof record.code === 'string' && typeof record.message === 'string') return { code: record.code, message: record.message }
  }
  return errorParts(value)
}

function buildDiagnosticsText(diag: Diagnostics | null, error: { code: string; message: string } | null, fallbackPath: string): string {
  const lines = [
    `app ${diag?.appVersion ?? ''} · electron ${diag?.electron ?? ''} · chrome ${diag?.chrome ?? ''} · node ${diag?.node ?? ''}`,
    `registration ${diag?.registrationPath ?? fallbackPath}`,
    diag?.registration?.exists
      ? `registered pid ${diag.registration.pid ?? '—'} · version ${diag.registration.version ?? '—'} · url ${diag.registration.url ?? '—'}`
      : 'registered false',
    `request ${diag?.request ?? 'GET /api/snapshot'}`,
    `error ${error ? `${error.code} · ${error.message}` : 'none'}`,
    `attempt ${Math.max(diag?.retryAttempt ?? 0, 1)}`,
    `time ${new Date().toISOString()}`
  ]
  return lines.join('\n')
}

export function DisconnectedView(): React.JSX.Element {
  const { t } = useTranslation()
  const core = useCore()
  const toast = useToast()
  const { bootstrap } = usePrefs()
  const diag = core.diagnostics
  const error = asError(core.ensureError) ??
    asError(core.lastError) ??
    asError(diag?.lastError) ??
    asError(core.stream.error) ?? { code: 'core_unavailable', message: t('sidebar.coreDisconnected') }
  const activeError = asError(core.ensureError) ?? asError(diag?.lastError) ?? asError(core.lastError) ?? asError(core.stream.error) ?? error
  const attempt = Math.max(1, core.localAttempt, diag?.retryAttempt ?? 0, core.stream.attempt)
  const registrationPath = diag?.registrationPath ?? '~/.grazing/service.json'
  const registrationLine = !diag?.registration?.exists
    ? t('disconnected.registrationMissing', { path: registrationPath })
    : diag.registration.pid && diag.registration.version
      ? t('disconnected.registrationInfo', { path: registrationPath, pid: diag.registration.pid, version: diag.registration.version })
      : t('disconnected.registrationNoPid', { path: registrationPath })

  const copyDiagnostics = async (): Promise<void> => {
    try {
      const text = buildDiagnosticsText(
        diag
          ? { ...diag, appVersion: diag.appVersion || bootstrap.appVersion, electron: diag.electron || bootstrap.electron }
          : {
              registrationPath,
              registration: { exists: false },
              request: 'GET /api/snapshot',
              lastError: error,
              lastResponseAt: core.lastResponseAt,
              lastAttemptAt: null,
              retryAttempt: attempt,
              appVersion: bootstrap.appVersion,
              electron: bootstrap.electron,
              chrome: bootstrap.chrome,
              node: bootstrap.node
            },
        activeError,
        registrationPath
      )
      await copyToClipboard(text)
      toast.toast({ kind: 'success', title: t('disconnected.copied') })
    } catch (caught) {
      const parts = errorParts(caught)
      toast.toast({ kind: 'error', title: t('copyFailed'), description: `${parts.code} · ${parts.message}` })
    }
  }

  return (
    <div className="off-body">
      <div className="off-block">
        <div className="off-ico" aria-hidden="true">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
            <path d="M9 7H7a5 5 0 0 0 0 10h3" />
            <path d="M15 7h2a5 5 0 0 1 0 10h-3" />
            <path d="m4 4 16 16" />
          </svg>
        </div>
        <h1 className="off-title">{t('disconnected.title')}</h1>
        <div className="off-sub">
          {t('disconnected.descLine1')}
          <br />
          {t('disconnected.descLine2')}
        </div>

        <div className="off-diag" role="region" aria-label={t('disconnected.diagTitle')}>
          <div className="off-diag-head">
            <span>{t('disconnected.diagTitle')}</span>
            <button type="button" className="off-copy" onClick={() => void copyDiagnostics()}>
              <Copy size={12} aria-hidden="true" />
              {t('disconnected.copyDiagnostics')}
            </button>
          </div>
          <div className="off-row">
            <span className="k">{t('disconnected.rowService')}</span>
            <span className="v off-registration">{registrationLine}</span>
          </div>
          <div className="off-row">
            <span className="k">{t('disconnected.rowRequest')}</span>
            <span className="v">{diag?.request ?? 'GET /api/snapshot'}</span>
          </div>
          <div className="off-row">
            <span className="k">{t('disconnected.rowError')}</span>
            <span className="v err">{t('disconnected.errorLine', { code: error.code, message: error.message })}</span>
          </div>
          {core.ensureError ? (
            <div className="off-row">
              <span className="k">{t('disconnected.rowEnsure')}</span>
              <span className="v err">{core.ensureError.code} · {core.ensureError.message}</span>
            </div>
          ) : null}
          <div className="off-row">
            <span className="k">{t('disconnected.rowRetry')}</span>
            <span className="v retry">
              <RefreshCw size={12} aria-hidden="true" />
              {t('disconnected.retryLine', { n: attempt })}
            </span>
          </div>
        </div>

        <div className="off-actions">
          <button type="button" className="btn btn-primary" onClick={() => void core.ensureCoreAndRetry()} disabled={core.busyAction}>
            {core.busyAction ? <Spinner /> : (
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                <path d="m6 4 12 8-12 8V4Z" />
              </svg>
            )}
            {core.busyAction ? t('disconnected.startingCore') : t('disconnected.startCore')}
          </button>
          <button type="button" className="btn btn-secondary" onClick={() => void core.retryNow()} disabled={core.busyAction}>
            <RefreshCw size={13} aria-hidden="true" />
            {core.busyAction ? t('disconnected.checking') : t('disconnected.checkAgain')}
          </button>
        </div>
        <div className="off-retryline">
          <RefreshCw size={12} aria-hidden="true" />
          <span>{attempt >= 3 ? t('disconnected.autoRetryBackoff') : t('disconnected.autoRetry')}</span>
        </div>
        <div className="off-trust">
          <Shield size={13} aria-hidden="true" />
          <span>{t('disconnected.trust')}</span>
        </div>
        <div className="off-trust" style={{ marginTop: 8 }}>
          <span>{t('disconnected.settingsStillAvailable')}</span>
        </div>
      </div>
    </div>
  )
}

export function BootView(): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div className="boot-screen" role="status">
      <Spinner large />
      <div className="boot-title">{t('disconnected.bootingTitle')}</div>
      <div className="boot-desc">{t('disconnected.bootingDesc')}</div>
    </div>
  )
}
