import { useEffect, useRef, type Dispatch } from 'react';
import type { Action, Overlay } from '../types';
import { THEME_SWATCHES, TUI_THEMES } from '../themes';

type Props = {
  overlay: Extract<Overlay, { kind: 'theme' }>;
  dispatch: Dispatch<Action>;
};

export function ThemeOverlay({ overlay, dispatch }: Props) {
  const listRef = useRef<HTMLDivElement>(null);
  const selected = Math.min(Math.max(overlay.selected, 0), TUI_THEMES.length - 1);

  useEffect(() => {
    const node = listRef.current?.querySelector<HTMLElement>(`[data-theme-index="${selected}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [selected]);

  return (
    <div className="tui-dialog tui-theme-dialog" role="dialog" aria-label="theme">
      <div className="tui-dialog-bar">
        <b>theme</b>
        <span>{TUI_THEMES.length} built-in</span>
      </div>
      <div className="tui-theme-hint">j/k preview · ↵ apply · esc cancel</div>
      <div className="tui-rule" />
      <div className="tui-theme-list" ref={listRef}>
        {TUI_THEMES.map((name, index) => {
          const swatches = THEME_SWATCHES[name];
          const current = name === overlay.original;
          return (
            <button
              key={name}
              type="button"
              tabIndex={-1}
              data-theme-index={index}
              className={`tui-theme-item ${index === selected ? 'is-selected' : ''} ${current ? 'is-current' : ''}`}
              onClick={() => dispatch({ type: 'themeSelect', index })}
            >
              <span className="tui-theme-mark">{current ? '●' : ' '}</span>
              <span className="tui-theme-name">{name}</span>
              <span className="tui-theme-swatches" aria-hidden="true">
                <i style={{ background: swatches.accent }} />
                <i style={{ background: swatches.green }} />
                <i style={{ background: swatches.mauve }} />
              </span>
              {current ? <em>current</em> : null}
            </button>
          );
        })}
      </div>
      <div className="tui-dialog-foot tui-theme-foot">
        <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'themeApply' })}>
          ↵ apply
        </button>
        <button type="button" tabIndex={-1} className="tui-button" onClick={() => dispatch({ type: 'themeCancel' })}>
          esc cancel
        </button>
        <span>saved to ~/.grazing/config.toml</span>
      </div>
    </div>
  );
}
