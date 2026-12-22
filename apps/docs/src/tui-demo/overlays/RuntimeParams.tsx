import type { Dispatch, KeyboardEvent } from 'react';
import { tuiT, tuiTr } from '../copy';
import type { Action, Overlay, TuiState } from '../types';

type Props = {
  language: TuiState['language'];
  overlay: Extract<Overlay, { kind: 'runtimeParams' }>;
  dispatch: Dispatch<Action>;
};

export function RuntimeParamsOverlay({ language, overlay, dispatch }: Props) {
  const t = (en: string) => tuiT(language, en);
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    const count = overlay.fields.length;
    const move = (delta: number) => {
      if (count === 0) return;
      const next = (overlay.selected + delta + count) % count;
      dispatch({ type: 'runtimeParamMove', delta });
      window.requestAnimationFrame(() => {
        document.querySelector<HTMLInputElement>(`.tui-runtime-params input[data-index="${next}"]`)?.focus();
      });
    };
    if (event.key === 'Enter') {
      event.preventDefault();
      dispatch({ type: 'modalSubmit' });
    } else if (event.key === 'Escape') {
      event.preventDefault();
      dispatch({ type: 'closeOverlay' });
    } else if (event.key === 'ArrowDown' || event.key === 'Tab') {
      event.preventDefault();
      move(event.shiftKey ? -1 : 1);
    } else if (event.key === 'ArrowUp' || event.key === 'BackTab') {
      event.preventDefault();
      move(-1);
    }
  };
  return (
    <div className="tui-dialog tui-prompt tui-runtime-params" role="dialog" aria-label={t('Switch runtime here')}>
      <div className="tui-dialog-bar">
        <b>{tuiTr(language, 'Switch runtime here · {reference}', { reference: overlay.reference })}</b>
      </div>
      <div className="tui-prompt-body">
        {overlay.fields.map((field, index) => (
          <label key={field.name}>
            {field.label}
            <input
              autoFocus={index === overlay.selected}
              data-index={index}
              value={field.value}
              spellCheck={false}
              onChange={(event) => dispatch({ type: 'runtimeParamValue', index, value: event.target.value })}
              onFocus={() => dispatch({ type: 'runtimeParamSelect', index })}
              onKeyDown={onKeyDown}
            />
          </label>
        ))}
        {overlay.error ? <div className="tui-error">! {overlay.error}</div> : null}
        <small>{t('Values are passed as GRAZING_PARAM_* variables')}</small>
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'modalSubmit' })}>
          ↵ {t('Switch')}
        </button>
        <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'closeOverlay' })}>
          esc {t('Cancel')}
        </button>
      </div>
    </div>
  );
}
