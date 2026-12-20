import { useTranslation } from 'react-i18next'
import { SHORTCUT_GROUPS } from '../lib/shortcutGroups'
import { IconButton, Keycap, Modal } from './ui'

export function ShortcutsDialog({ onClose }: { onClose: () => void }): React.JSX.Element {
  const { t } = useTranslation()
  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open) onClose()
      }}
      srTitle={t('shortcuts.title')}
      srDescription={t('shortcuts.desc')}
      className="sheet shortcut-dialog panel-motion"
    >
      <div className="dialog-head">
        <div className="dh-text">
          <div className="dialog-title">{t('shortcuts.title')}</div>
          <div className="dialog-sub">{t('shortcuts.desc')}</div>
        </div>
        <IconButton label={t('shortcuts.close')} onClick={onClose}><span aria-hidden="true">×</span></IconButton>
      </div>
      <div className="sc-body" tabIndex={0}>
        {SHORTCUT_GROUPS.map((group) => (
          <section key={group.titleKey} aria-labelledby={`help-${group.titleKey}`}>
            <div className="sc-group-title" id={`help-${group.titleKey}`}>{t(group.titleKey)}</div>
            <div className="sc-table">
              {group.items.map((item) => (
                <div key={item.labelKey} className="sc-row">
                  <span>{t(item.labelKey)}</span>
                  <span className="sc-keys">{item.keys.map((key) => <Keycap key={key}>{key}</Keycap>)}</span>
                </div>
              ))}
            </div>
          </section>
        ))}
        <div className="sc-note">{t('shortcuts.note')}</div>
      </div>
    </Modal>
  )
}
