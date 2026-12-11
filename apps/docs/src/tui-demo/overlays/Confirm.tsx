import type { Dispatch } from 'react';
import type { Action, ConfirmState } from '../types';

type Props = {
  confirm: ConfirmState;
  dispatch: Dispatch<Action>;
};

export function ConfirmOverlay({ confirm, dispatch }: Props) {
  return (
    <div className={`tui-dialog tui-confirm ${confirm.danger ? 'is-danger' : ''}`} role="dialog" aria-label={confirm.title}>
      <div className="tui-dialog-bar">
        <b>{confirm.title}</b>
        <span>{confirm.danger ? 'destructive' : 'confirm'}</span>
      </div>
      <div className="tui-confirm-body">
        {confirm.lines.map((line, index) => (
          <div key={`${index}-${line.text}`} className={`tui-confirm-line is-${line.kind}`}>
            {line.text}
          </div>
        ))}
        {confirm.toggles || confirm.syncToggle ? (
          <div className="tui-toggles">
            {confirm.toggles ? (
              <>
                <button type="button" tabIndex={-1} className={confirm.force ? 'is-on' : ''} onClick={() => dispatch({ type: 'confirmToggle', option: 'force' })}>
                  <kbd>f</kbd> force dirty worktrees <em>{confirm.force ? '[x]' : '[ ]'}</em>
                </button>
                <button type="button" tabIndex={-1} className={confirm.keep ? 'is-on' : ''} onClick={() => dispatch({ type: 'confirmToggle', option: 'keep' })}>
                  <kbd>b</kbd> keep branches <em>{confirm.keep ? '[x]' : '[ ]'}</em>
                </button>
              </>
            ) : null}
            {confirm.syncToggle ? (
              <button
                type="button"
                tabIndex={-1}
                className={confirm.autostash ? 'is-on' : ''}
                onClick={() => dispatch({ type: 'confirmToggle', option: 'autostash' })}
              >
                <kbd>a</kbd> autostash dirty worktrees <em>{confirm.autostash ? '[x]' : '[ ]'}</em>
              </button>
            ) : null}
          </div>
        ) : null}
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'closeOverlay' })}>
          cancel <kbd>esc</kbd>
        </button>
        <button
          type="button"
          tabIndex={-1}
          className={`tui-button ${confirm.danger ? 'is-danger' : 'is-accent'}`}
          onClick={() => dispatch({ type: 'confirmRun' })}
        >
          confirm <kbd>↵</kbd>
        </button>
      </div>
      <div className="tui-dialog-foot">
        <span>↵ confirm</span>
        <span>esc cancel</span>
        {confirm.toggles ? <span>f force · b branches</span> : null}
        {confirm.syncToggle ? <span>a autostash</span> : null}
      </div>
    </div>
  );
}
