import { useState } from 'react'
import * as RadioGroup from '@radix-ui/react-radio-group'
import { Info, Lock } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { PreferencesPatch } from '@shared/ipc'
import type { ThemePreference } from '@shared/types'
import { useNavigation } from '../../state/navigation'
import { usePrefs } from '../../state/prefs'
import { useAgentToolsQuery } from '../../state/queries'
import { errorParts } from '../../lib/api'
import { Spinner, Switch } from '../ui'
import { LanguageSelect } from './LanguageSelect'

function MiniPreview({ variant }: { variant: 'light' | 'dark' }): React.JSX.Element {
  return (
    <div className={`mini ${variant}`} aria-hidden="true">
      <div className="m-side">
        <div className="m-dots"><i /><i /><i /></div>
        <div className="m-row on" />
        <div className="m-row" />
        <div className="m-row w60" />
        <div className="m-row on" />
        <div className="m-row w60" />
      </div>
      <div className="m-main">
        <div className="m-title" />
        <div className="m-sub" />
        <div className="m-box">
          <div className="m-line w70" />
          <div className="m-line w80" />
          <div className="m-line w50" />
          <div className="m-line w70" />
        </div>
        <div className="m-cta" />
      </div>
    </div>
  )
}

export function AppearanceSection(): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  const { prefs, update } = usePrefs()
  const toolsQuery = useAgentToolsQuery()
  const [saveError, setSaveError] = useState<{ code: string; message: string } | null>(null)
  const [busy, setBusy] = useState(false)
  const [pendingTheme, setPendingTheme] = useState<ThemePreference | null>(null)

  const savePref = async (patch: PreferencesPatch, onDone?: () => void): Promise<void> => {
    setBusy(true)
    nav.setSettingsStatus('saving')
    try {
      await update(patch)
      setSaveError(null)
      nav.setSettingsStatus('saved')
    } catch (error) {
      const parts = errorParts(error)
      setSaveError(parts)
      nav.setSettingsStatus('failed')
    } finally {
      setBusy(false)
      setPendingTheme(null)
      onDone?.()
    }
  }

  const theme = pendingTheme ?? prefs.theme
  const tool = toolsQuery.data?.tools.find((item) => item.id === 'orca') ?? toolsQuery.data?.tools[0]

  const themeOptions: { key: ThemePreference; label: string }[] = [
    { key: 'system', label: t('settings.themeSystem') },
    { key: 'light', label: t('settings.themeLight') },
    { key: 'dark', label: t('settings.themeDark') }
  ]

  return (
    <div>
      <h1 className="set-title">{t('settings.appearanceTitle')}</h1>
      <div className="set-sub">{t('settings.appearanceSub')}</div>

      <section className="set-section" aria-labelledby="settings-theme-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="settings-theme-heading">{t('settings.themeSection')}</span>
          <span className="set-sec-note">{t('settings.currentThemeLabel', { theme: themeOptions.find((item) => item.key === prefs.theme)?.label ?? '' })}</span>
        </div>
        <RadioGroup.Root
          className="theme-row"
          value={theme}
          onValueChange={(value) => {
            const next = value as ThemePreference
            if (next === prefs.theme || busy) return
            setPendingTheme(next)
            void savePref({ theme: next })
          }}
          aria-label={t('settings.themeLabel')}
        >
          {themeOptions.map((option) => (
            <RadioGroup.Item key={option.key} value={option.key} className="theme-card" disabled={busy}>
              <div className="thumb">
                {option.key === 'system' ? (
                  <>
                    <div className="thumb-layer a"><MiniPreview variant="light" /></div>
                    <div className="thumb-layer b"><MiniPreview variant="dark" /></div>
                  </>
                ) : (
                  <MiniPreview variant={option.key} />
                )}
              </div>
              <div className="thumb-cap">
                <span className="radio-dot" aria-hidden="true" />
                <span className="label">{option.label}</span>
                {prefs.theme === option.key ? <span className="now">{t('settings.themeCurrent')}</span> : null}
              </div>
            </RadioGroup.Item>
          ))}
        </RadioGroup.Root>
        <div className="field-note">{t('settings.themeNote')}</div>
      </section>

      <section className="set-section" aria-labelledby="settings-language-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="settings-language-heading">{t('settings.languageSection')}</span>
        </div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <label className="t" htmlFor="settings-language-select">{t('settings.languageLabel')}</label>
              <div className="d">{t('settings.languageDesc')}</div>
            </div>
            <LanguageSelect id="settings-language-select" />
          </div>
          <div className="set-row">
            <div className="txt">
              <span className="t" id="settings-reduce-motion-label">{t('settings.reduceMotionLabel')}</span>
              <div className="d">{t('settings.reduceMotionDesc')}</div>
            </div>
            <Switch
              checked={prefs.reduceMotion}
              disabled={busy}
              label={t('settings.reduceMotionLabel')}
              onCheckedChange={(checked) => void savePref({ reduceMotion: checked })}
            />
          </div>
        </div>
      </section>

      <section className="set-section" aria-labelledby="settings-agents-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="settings-agents-heading">{t('settings.agentsWindowSection')}</span>
        </div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.agentTools')}</span>
              <div className="d">{t('settings.agentToolsDesc')}</div>
            </div>
            {toolsQuery.isPending ? (
              <span className="settings-row-status"><Spinner /> {t('settings.agentLoading')}</span>
            ) : toolsQuery.isError ? (
              <span className="settings-row-status" style={{ color: 'var(--red)' }}>{t('settings.agentError')}</span>
            ) : tool?.available ? (
              <span className="status-ok"><span className="dot green" aria-hidden="true" />{t('settings.agentAvailable')}</span>
            ) : (
              <span className="status-ok" style={{ color: 'var(--amber)' }}><span className="dot amber" aria-hidden="true" />{t('settings.agentUnavailable')}</span>
            )}
          </div>
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.coreLifecycle')}</span>
              <div className="d">{t('settings.coreLifecycleDesc')}</div>
            </div>
            <span className="locked-pill"><Lock size={12} aria-hidden="true" />{t('settings.coreLifecycleLocked')}</span>
          </div>
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.restoreLabel')}</span>
              <div className="d">{t('settings.restoreDesc')}</div>
            </div>
            <Switch
              checked={prefs.restoreWindow}
              disabled={busy}
              label={t('settings.restoreLabel')}
              onCheckedChange={(checked) => void savePref({ restoreWindow: checked })}
            />
          </div>
        </div>
      </section>

      {saveError ? (
        <div className="inline-error" role="alert" style={{ marginTop: 12 }}>
          {t('settings.saveFailed')} · {saveError.code} · {saveError.message}
        </div>
      ) : null}
      <div className="set-footnote">
        <Info size={13} aria-hidden="true" />
        <span>{t('settings.footnote')}</span>
      </div>
    </div>
  )
}
