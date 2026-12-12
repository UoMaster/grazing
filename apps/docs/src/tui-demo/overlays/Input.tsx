import type { Dispatch, KeyboardEvent } from 'react';
import type { Action, Overlay } from '../types';

type Props = {
  input: Extract<Overlay, { kind: 'input' }>;
  dispatch: Dispatch<Action>;
};

export function InputOverlay({ input, dispatch }: Props) {
  const primary = input.purpose === 'ship' ? 'ship' : 'run';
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
        <span>{input.purpose === 'ship' ? 'all projects' : 'sh -c / cmd /C'}</span>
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
        <small>{input.hint}</small>
        {input.error ? <div className="tui-error">! {input.error}</div> : null}
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'closeOverlay' })}>
          cancel <kbd>esc</kbd>
        </button>
        <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'modalSubmit' })}>
          {primary} <kbd>↵</kbd>
        </button>
      </div>
      <div className="tui-dialog-foot">
        <span>↵ {primary}</span>
        {input.purpose === 'ship' ? null : <span>↑↓ history</span>}
        <span>esc cancel</span>
      </div>
    </div>
  );
}
