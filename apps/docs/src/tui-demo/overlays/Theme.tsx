import { useEffect, useRef, type Dispatch } from 'react';
import { tuiT, tuiTr } from '../copy';
import type { Action, Overlay, TuiState } from '../types';
import { THEME_SWATCHES, TUI_THEMES } from '../themes';

type Props = {
  language: TuiState['language'];
  overlay: Extract<Overlay, { kind: 'theme' }>;
  dispatch: Dispatch<Action>;
};

export function ThemeOverlay({ language, overlay, dispatch }: Props) {
  const listRef = useRef<HTMLDivElement>(null);
  const selected = Math.min(Math.max(overlay.selected, 0), TUI_THEMES.length - 1);
  const t = (en: string) => tuiT(language, en);

  useEffect(() => {
    const node = listRef.current?.querySelector<HTMLElement>(`[data-theme-index="${selected}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [selected]);

  return (
    <div className="tui-dialog tui-theme-dialog" role="dialog" aria-label={t('Theme')}>
      <div className="tui-dialog-bar">
        <b>{t('Theme')}</b>
      </div>
      <div className="tui-theme-list" ref={listRef}>
        {TUI_THEMES.map((name, index) => {
          const swatches = THEME_SWATCHES[name];
          const current = name === overlay.original;
          const isSelected = index === selected;
          return (
            <button
              key={name}
              type="button"
              tabIndex={-1}
              data-theme-index={index}
              className={`tui-row tui-theme-item ${isSelected ? 'is-selected' : ''} ${current ? 'is-current' : ''}`}
              onClick={() => dispatch({ type: 'themeSelect', index })}
            >
              <span className="tui-row-mark">{isSelected ? '▸' : ' '}</span>
              <span className="tui-current-dot">{current ? '●' : ' '}</span>
              <span className="tui-theme-name">{name}</span>
              <span className="tui-theme-swatches" aria-hidden="true">
                <i style={{ background: swatches.accent }} />
                <i style={{ background: swatches.green }} />
                <i style={{ background: swatches.mauve }} />
              </span>
              {current ? <em>{t('Current')}</em> : null}
            </button>
          );
        })}
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'themeApply' })}>
          ↵ {t('Apply')}
        </button>
        <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'themeCancel' })}>
          esc {t('Cancel')}
        </button>
        <span className="tui-foot-note">{tuiTr(language, '{count} built-in themes', { count: TUI_THEMES.length })}</span>
      </div>
    </div>
  );
}
