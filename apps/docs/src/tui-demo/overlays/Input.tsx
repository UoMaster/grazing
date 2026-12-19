import type { Dispatch, KeyboardEvent } from 'react';
import { tuiT } from '../copy';
import type { Action, Overlay, TuiState } from '../types';

type Props = {
  language: TuiState['language'];
  input: Extract<Overlay, { kind: 'input' }>;
  dispatch: Dispatch<Action>;
};

export function InputOverlay({ language, input, dispatch }: Props) {
  const t = (en: string) => tuiT(language, en);
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      dispatch({ type: 'modalSubmit' });
    } else if (event.key === 'Escape') {
      event.preventDefault();
      dispatch({ type: 'closeOverlay' });
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
      event.preventDefault();
      dispatch({ type: 'history', delta: event.key === 'ArrowUp' ? -1 : 1 });
    }
  };
  return (
    <div className="tui-dialog tui-prompt" role="dialog" aria-label={input.title}>
      <div className="tui-dialog-bar">
        <b>{input.title}</b>
      </div>
      <div className="tui-prompt-body">
        <label>
          {input.label}
          <input
            autoFocus
            value={input.value}
            spellCheck={false}
            onChange={(event) => dispatch({ type: 'modalValue', value: event.target.value })}
            onFocus={(event) => event.currentTarget.select()}
            onKeyDown={onKeyDown}
          />
        </label>
        {input.detail?.map((line) => (
          <small key={line}>{line}</small>
        ))}
        {input.error ? <div className="tui-error">! {input.error}</div> : <small>{input.hint}</small>}
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'modalSubmit' })}>
          ↵ {t('Run')}
        </button>
        <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'closeOverlay' })}>
          esc {t('Cancel')}
        </button>
      </div>
    </div>
  );
}
