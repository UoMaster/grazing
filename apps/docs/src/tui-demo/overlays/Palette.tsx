import { useEffect, useRef, type Dispatch, type KeyboardEvent } from 'react';
import { paletteItems, visiblePalette } from '../commands';
import { tuiT } from '../copy';
import { Hint } from '../ui';
import type { Action, TuiState } from '../types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
};

export function PaletteOverlay({ state, dispatch }: Props) {
  const top = state.overlays[state.overlays.length - 1];
  const listRef = useRef<HTMLDivElement>(null);
  const items = top?.kind === 'palette' ? paletteItems(state) : [];
  const visible = top?.kind === 'palette' ? visiblePalette(state, items) : [];
  const selected = top?.kind === 'palette' ? Math.min(top.selected, Math.max(0, visible.length - 1)) : 0;
  const t = (en: string) => tuiT(state.language, en);

  useEffect(() => {
    if (top?.kind !== 'palette') return;
    const node = listRef.current?.querySelector<HTMLElement>(`[data-position="${selected}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [selected, top?.kind]);

  if (!top || top.kind !== 'palette') return null;

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      dispatch({ type: 'paletteMove', delta: event.key === 'ArrowDown' ? 1 : -1 });
    } else if (event.key === 'Enter') {
      event.preventDefault();
      dispatch({ type: 'paletteRun' });
    } else if (event.key === 'Escape') {
      event.preventDefault();
      dispatch({ type: 'closeOverlay' });
    }
  };

  return (
    <div className="tui-dialog tui-palette" role="dialog" aria-label={t('Command palette')}>
      <div className="tui-dialog-bar">
        <b>{t('Command')}</b>
      </div>
      <div className="tui-palette-field">
        <span>/</span>
        <input
          autoFocus
          value={top.value}
          spellCheck={false}
          placeholder={t('Type to filter commands and workspaces')}
          onChange={(event) => dispatch({ type: 'paletteValue', value: event.target.value })}
          onKeyDown={onKeyDown}
          aria-label={t('Command')}
        />
        <em>{visible.length}</em>
      </div>
      <div className="tui-list-rule" />
      <div className="tui-palette-list" ref={listRef}>
        {visible.length === 0 ? <div className="tui-row-note">{t('No matches')}</div> : null}
        {visible.map((index, position) => {
          const item = items[index];
          if (!item) return null;
          return (
            <button
              key={`${item.label}-${position}`}
              type="button"
              tabIndex={-1}
              data-position={position}
              className={`tui-row tui-palette-item ${position === selected ? 'is-selected' : ''}`}
              onClick={() => dispatch({ type: 'runCommand', command: item.command })}
            >
              <span className="tui-row-mark">{position === selected ? '▸' : ' '}</span>
              <span className="tui-row-label">{item.label}</span>
              <em>{item.hint}</em>
            </button>
          );
        })}
      </div>
      <div className="tui-dialog-foot">
        <Hint keys="enter" label={t('Run')} />
        <Hint keys="esc" label={t('Close')} />
        <Hint keys="type" label={t('Search')} />
      </div>
    </div>
  );
}
