import { Command } from 'cmdk'
import { useTranslation } from 'react-i18next'
import type { CommandItem } from '../../lib/commands'

export function PaletteRow({
  item,
  selectedId,
  onExecute
}: {
  item: CommandItem
  selectedId: string
  onExecute: (item: CommandItem) => void
}): React.JSX.Element {
  const { t } = useTranslation()
  const isSelected = item.id === selectedId
  const kind = item.data?.kind
  return (
    <Command.Item
      value={item.id}
      className={`pal-row ${kind === 'workspace' ? 'ws' : ''} ${isSelected ? 'selected' : ''}`}
      aria-disabled={item.disabledReason ? true : undefined}
      data-disabled={item.disabledReason ? 'true' : undefined}
      data-selected={isSelected ? 'true' : 'false'}
      data-testid={`palette-item-${item.id}`}
      onSelect={() => onExecute(item)}
    >
      {kind === 'workspace' ? (
        <>
          <span className={`dot ${item.dot ?? 'hollow'}`} aria-hidden="true" />
          <span className="pal-intent">{item.title}</span>
          <span className="pal-ref">{item.data?.reference}</span>
          <span className="pal-right">
            {item.recent ? <span className="pal-recent-mark">{t('palette.recentBadge')}</span> : null}
            <span className={`pal-badge ${item.badgeKind === 'amber' ? 'amber' : item.badgeKind === 'clean' ? 'clean' : ''}`}>{item.badge}</span>
            {item.shortcutLabel ? <span className="keycap">{item.shortcutLabel}</span> : null}
          </span>
        </>
      ) : kind === 'file' ? (
        <>
          <span className="m-badge" aria-hidden="true">M</span>
          <span className="pal-intent">{item.title}</span>
          <span className="pal-ref">{item.data?.project}</span>
          <span className="pal-right">
            {item.recent ? <span className="pal-recent-mark">{t('palette.recentBadge')}</span> : null}
            <span className="pal-badge">{item.description}</span>
          </span>
        </>
      ) : kind === 'hunk' ? (
        <>
          <span className="pal-cmd" style={{ flexBasis: 'auto', minWidth: 74 }}>{item.title}</span>
          <span className="pal-desc mono">{item.data?.header}</span>
          {item.recent ? <span className="pal-recent-mark">{t('palette.recentBadge')}</span> : null}
        </>
      ) : (
        <>
          <span className="pal-cmd">{item.title}</span>
          <span className="pal-desc">{item.description}</span>
          <span className="pal-key">
            {item.recent ? <span className="pal-recent-mark">{t('palette.recentBadge')}</span> : null}
            {item.disabledReason ? (
              <span className="pal-reason">{item.disabledReason}</span>
            ) : item.shortcutLabel ? (
              <span className="keycap">{item.shortcutLabel}</span>
            ) : null}
          </span>
        </>
      )}
    </Command.Item>
  )
}
