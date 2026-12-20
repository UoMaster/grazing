import { AlertTriangle, Check, Globe, Keyboard, RefreshCw, Shield } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useCore, useConnected } from '../../state/coreContext'
import { useNavigation } from '../../state/navigation'
import { usePrefs } from '../../state/prefs'
import { useAgentToolsQuery, useUpdateStatusQuery } from '../../state/queries'
import { errorParts } from '../../lib/api'
import { SHORTCUT_GROUPS } from '../../lib/shortcutGroups'
import { Button, Keycap, Spinner } from '../ui'
import { LanguageSelect } from './LanguageSelect'

export function LanguageSection(): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <div>
      <h1 className="set-title">{t('settings.languageTitle')}</h1>
      <div className="set-sub">{t('settings.languageSub')}</div>
      <section className="set-section" aria-labelledby="language-core-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="language-core-heading">{t('settings.languageSectionCore')}</span>
        </div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <label className="t" htmlFor="language-page-select">{t('settings.languageLabel')}</label>
              <div className="d">{t('settings.languageDesc')}</div>
            </div>
            <LanguageSelect id="language-page-select" />
          </div>
        </div>
        <div className="set-footnote">
          <Globe size={13} aria-hidden="true" />
          <span>{t('settings.languageStorageNote')} · {t('settings.languageTimezoneNote')}</span>
        </div>
      </section>
    </div>
  )
}

export function AgentsSection(): React.JSX.Element {
  const { t } = useTranslation()
  const toolsQuery = useAgentToolsQuery()
  const connected = useConnected()
  return (
    <div>
      <h1 className="set-title">{t('settings.agentsTitle')}</h1>
      <div className="set-sub">{t('settings.agentsSub')}</div>
      <section className="set-section" aria-labelledby="agents-list-heading">
        <div className="set-sec-head">
          <span className="set-sec-title" id="agents-list-heading">{t('settings.agentTools')}</span>
          <Button size="sm" variant="secondary" icon={toolsQuery.isFetching ? undefined : <RefreshCw size={13} aria-hidden="true" />} loading={toolsQuery.isFetching} disabled={!connected} onClick={() => void toolsQuery.refetch()}>
            {t('settings.agentsRefresh')}
          </Button>
        </div>
        <div className="set-group" role="list" aria-label={t('settings.agentsListLabel')}>
          {!connected ? (
            <div className="set-row"><div className="d">{t('settings.languageDisabledOffline')}</div></div>
          ) : toolsQuery.isPending ? (
            <div className="set-row"><span className="settings-row-status"><Spinner /> {t('settings.agentLoading')}</span></div>
          ) : toolsQuery.isError ? (
            <div className="set-row">
              <div className="inline-error" role="alert" style={{ flex: 1 }}>
                <AlertTriangle size={13} aria-hidden="true" />
                <span className="grow">{errorParts(toolsQuery.error).code} · {errorParts(toolsQuery.error).message}</span>
                <button type="button" className="link-btn" onClick={() => void toolsQuery.refetch()}>{t('retry')}</button>
              </div>
            </div>
          ) : (toolsQuery.data?.tools.length ?? 0) === 0 ? (
            <div className="set-row"><div className="d">{t('settings.agentUnavailable')}</div></div>
          ) : (
            toolsQuery.data?.tools.map((tool) => (
              <div key={tool.id} className="set-row" role="listitem">
                <div className="txt">
                  <span className="t">{tool.name} <span className="activity-kind">{tool.id}</span></span>
                  <div className="d">{tool.description}</div>
                  {!tool.available && tool.reason ? <div className="d" style={{ color: 'var(--amber)' }}>{tool.reason}</div> : null}
                </div>
                {tool.available ? (
                  <span className="status-ok"><span className="dot green" aria-hidden="true" />{t('settings.agentAvailable')}</span>
                ) : (
                  <span className="status-ok" style={{ color: 'var(--amber)' }}><span className="dot amber" aria-hidden="true" />{t('settings.agentUnavailable')}</span>
                )}
              </div>
            ))
          )}
        </div>
        <div className="set-footnote"><Shield size={13} aria-hidden="true" /><span>{t('settings.agentsReadOnlyNote')}</span></div>
      </section>
    </div>
  )
}

export function ShortcutsSection(): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  return (
    <div>
      <h1 className="set-title">{t('settings.shortcutsTitle')}</h1>
      <div className="set-sub">{t('settings.shortcutsSub')}</div>
      <div style={{ marginTop: 14 }}>
        <Button variant="secondary" icon={<Keyboard size={14} aria-hidden="true" />} onClick={() => nav.setShortcutsOpen(true)}>
          {t('settings.shortcutsOpenHelp')}
        </Button>
      </div>
      <div className="shortcut-group-list" style={{ marginTop: 14 }}>
        {SHORTCUT_GROUPS.map((group) => (
          <section key={group.titleKey} className="set-group" aria-labelledby={`sc-${group.titleKey}`}>
            <div className="set-row" style={{ minHeight: 42, paddingTop: 9, paddingBottom: 9 }}>
              <span className="set-sec-title" id={`sc-${group.titleKey}`}>{t(group.titleKey)}</span>
            </div>
            {group.items.map((item) => (
              <div key={item.labelKey} className="shortcut-row">
                <span>{t(item.labelKey)}</span>
                <span className="shortcut-keys">{item.keys.map((key) => <Keycap key={key}>{key}</Keycap>)}</span>
              </div>
            ))}
          </section>
        ))}
      </div>
      <div className="set-footnote" style={{ marginTop: 12 }}><Keyboard size={13} aria-hidden="true" /><span>{t('shortcuts.note')}</span></div>
    </div>
  )
}

export function AboutSection(): React.JSX.Element {
  const { t } = useTranslation()
  const { bootstrap } = usePrefs()
  const core = useCore()
  const connected = core.status === 'connected'
  const updateQuery = useUpdateStatusQuery()
  const update = updateQuery.data
  const boundary = [t('settings.aboutBoundaryRead'), t('settings.aboutBoundaryNoFs'), t('settings.aboutBoundaryLaunch')]
  return (
    <div>
      <h1 className="set-title">{t('settings.aboutTitle')}</h1>
      <div className="set-sub">{t('settings.aboutSub')}</div>
      <section className="set-section" aria-labelledby="about-version-heading">
        <div className="set-sec-head"><span className="set-sec-title" id="about-version-heading">{t('settings.aboutVersion')}</span></div>
        <div className="set-group">
          <div className="kv-list">
            <div className="kv-row"><span className="k">{t('settings.aboutAppName')}</span><span className="v">Grazing Desktop</span></div>
            <div className="kv-row"><span className="k">{t('settings.aboutAppVersion')}</span><span className="v mono">{bootstrap.appVersion}</span></div>
            <div className="kv-row"><span className="k">{t('settings.aboutElectron')}</span><span className="v mono">{bootstrap.electron}</span></div>
            <div className="kv-row"><span className="k">{t('settings.aboutChrome')}</span><span className="v mono">{bootstrap.chrome}</span></div>
            <div className="kv-row"><span className="k">{t('settings.aboutNode')}</span><span className="v mono">{bootstrap.node}</span></div>
            <div className="kv-row">
              <span className="k">{t('settings.aboutCore')}</span>
              <span className="v mono">{connected && core.info ? t('settings.aboutCoreValue', { version: core.info.version, pid: core.info.pid }) : t('sidebar.coreDisconnected')}</span>
            </div>
            <div className="kv-row"><span className="k">{t('settings.aboutLicense')}</span><span className="v">{t('settings.aboutLicenseValue')}</span></div>
          </div>
        </div>
      </section>
      <section className="set-section" aria-labelledby="about-update-heading">
        <div className="set-sec-head"><span className="set-sec-title" id="about-update-heading">{t('settings.aboutUpdateTitle')}</span></div>
        <div className="set-group">
          <div className="set-row">
            <div className="txt">
              <span className="t">{t('settings.aboutUpdateCheckNote')}</span>
              <div className="d">{t('settings.aboutUpdateDesc')}</div>
              {update ? (
                <div className="d mono">current {update.current}{update.latest ? ` · latest ${update.latest}` : ''}</div>
              ) : null}
            </div>
            <span className="locked-pill">{t('settings.aboutUpdateCheckNote')}</span>
          </div>
        </div>
      </section>
      <section className="set-section" aria-labelledby="about-boundary-heading">
        <div className="set-sec-head"><span className="set-sec-title" id="about-boundary-heading">{t('settings.aboutBoundaryTitle')}</span></div>
        <div className="boundary-card" style={{ padding: '3px 12px' }}>
          {boundary.map((item) => (
            <div key={item} className="bd-row"><Check size={13} aria-hidden="true" /><span>{item}</span></div>
          ))}
        </div>
      </section>
      <section className="set-section" aria-labelledby="about-tech-heading">
        <div className="set-sec-head"><span className="set-sec-title" id="about-tech-heading">{t('settings.aboutTechTitle')}</span></div>
        <div className="set-footnote" style={{ marginTop: 0 }}><span>{t('settings.aboutTechDesc')}</span></div>
      </section>
    </div>
  )
}
