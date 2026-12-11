import { useEffect, useRef, type Dispatch, type KeyboardEvent } from 'react';
import { paletteItems, visiblePalette } from '../commands';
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
    <div className="tui-dialog tui-palette" role="dialog" aria-label="command palette">
      <div className="tui-dialog-bar">
        <b>command</b>
        <span>{visible.length}</span>
      </div>
      <div className="tui-palette-field">
        <span>/</span>
        <input
          autoFocus
          value={top.value}
          spellCheck={false}
          placeholder="type to filter commands and workspaces"
          onChange={(event) => dispatch({ type: 'paletteValue', value: event.target.value })}
          onKeyDown={onKeyDown}
          aria-label="command"
        />
      </div>
      <div className="tui-rule" />
      <div className="tui-palette-list" ref={listRef}>
        {visible.length === 0 ? <div className="tui-row-note">no matches</div> : null}
        {visible.map((index, position) => {
          const item = items[index];
          if (!item) return null;
          return (
            <button
              key={`${item.label}-${position}`}
              type="button"
              tabIndex={-1}
              data-position={position}
              className={`tui-palette-item ${position === selected ? 'is-selected' : ''}`}
              onClick={() => dispatch({ type: 'runCommand', command: item.command })}
            >
              <span>{item.label}</span>
              <em>{item.hint}</em>
            </button>
          );
        })}
      </div>
      <div className="tui-dialog-foot">
        <span>type to filter</span>
        <span>↑↓ select</span>
        <span>↵ run</span>
        <span>esc close</span>
      </div>
    </div>
  );
}
