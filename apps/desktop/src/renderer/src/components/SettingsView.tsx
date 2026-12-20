import { Globe, Info, Keyboard, Link2, SlidersHorizontal, Sun } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { SettingsSection } from '@shared/types'
import { useCore } from '../state/coreContext'
import { useNavigation } from '../state/navigation'
import { AppearanceSection } from './settings/AppearanceSection'
import { GeneralSection } from './settings/GeneralSection'
import { AboutSection, AgentsSection, LanguageSection, ShortcutsSection } from './settings/InfoSections'
import { SettingsSide } from './settings/SettingsSide'

const NAV_ITEMS: { key: SettingsSection; labelKey: string; icon: React.ReactNode }[] = [
  { key: 'appearance', labelKey: 'settings.navAppearance', icon: <Sun size={14} aria-hidden="true" /> },
  { key: 'general', labelKey: 'settings.navGeneral', icon: <SlidersHorizontal size={14} aria-hidden="true" /> },
  { key: 'language', labelKey: 'settings.navLanguage', icon: <Globe size={14} aria-hidden="true" /> },
  { key: 'agents', labelKey: 'settings.navAgents', icon: <Link2 size={14} aria-hidden="true" /> },
  { key: 'shortcuts', labelKey: 'settings.navShortcuts', icon: <Keyboard size={14} aria-hidden="true" /> },
  { key: 'about', labelKey: 'settings.navAbout', icon: <Info size={14} aria-hidden="true" /> }
]

export function SettingsView(): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  const core = useCore()
  const section: SettingsSection = nav.view.kind === 'settings' ? nav.view.section : 'appearance'
  const connected = core.status === 'connected'

  return (
    <div className="set-body">
      <nav className="set-nav" aria-label={t('settings.navLabel')}>
        <div className="set-nav-title">{t('settings.navTitle')}</div>
        {NAV_ITEMS.map((item) => (
          <button
            key={item.key}
            type="button"
            className={`nav-item ${section === item.key ? 'active' : ''}`}
            aria-current={section === item.key ? 'page' : undefined}
            onClick={() => nav.setSettingsSection(item.key)}
          >
            {item.icon}
            <span>{t(item.labelKey)}</span>
          </button>
        ))}
        <div className="set-nav-foot">
          <div className="ln">
            <span className={`dot ${connected ? 'green' : 'amber'}`} aria-hidden="true" />
            <span>{connected && core.info ? t('sidebar.coreConnected', { version: core.info.version }) : t('sidebar.coreDisconnected')}</span>
          </div>
          <div className="ln" style={{ color: 'var(--text-4)', paddingLeft: 12 }}>
            {connected ? t('settings.boundaryLocalMeta') : t('sidebar.retrying')}
          </div>
        </div>
      </nav>
      <div className="set-content">
        <div className="set-controls">
          {section === 'appearance' ? <AppearanceSection /> : null}
          {section === 'general' ? <GeneralSection /> : null}
          {section === 'language' ? <LanguageSection /> : null}
          {section === 'agents' ? <AgentsSection /> : null}
          {section === 'shortcuts' ? <ShortcutsSection /> : null}
          {section === 'about' ? <AboutSection /> : null}
        </div>
        <SettingsSide />
      </div>
    </div>
  )
}
