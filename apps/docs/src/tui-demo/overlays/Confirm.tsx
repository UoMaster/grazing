import type { Dispatch } from 'react';
import { tuiT } from '../copy';
import type { Action, ConfirmState, TuiState } from '../types';

type Props = {
  language: TuiState['language'];
  confirm: ConfirmState;
  dispatch: Dispatch<Action>;
};

export function ConfirmOverlay({ language, confirm, dispatch }: Props) {
  const t = (en: string) => tuiT(language, en);
  const kept = t('Branches are kept in their source projects');
  const deleted = t('Branches will be deleted from their source projects');
  const lines = confirm.lines.map((line) =>
    line.text === kept || line.text === deleted
      ? { ...line, text: confirm.keep ? kept : deleted, kind: confirm.keep ? ('muted' as const) : ('warning' as const) }
      : line
  );
  return (
    <div className={`tui-dialog tui-confirm ${confirm.danger ? 'is-danger' : ''}`} role="dialog" aria-label={confirm.title}>
      <div className="tui-dialog-bar">
        <b>{confirm.title}</b>
      </div>
      <div className="tui-confirm-body">
        {lines.map((line, index) => (
          <div key={`${index}-${line.text}`} className={`tui-confirm-line is-${line.kind}`}>
            {line.text}
          </div>
        ))}
        {confirm.toggles ? (
          <div className="tui-toggles">
            <button
              type="button"
              tabIndex={-1}
              className={`tui-toggle ${confirm.keep ? 'is-on' : ''}`}
              onClick={() => dispatch({ type: 'confirmToggle', option: 'keep' })}
            >
              <span className="tui-toggle-mark">{confirm.keep ? '●' : '○'}</span>
              <kbd>b</kbd>
              <span>{t('Keep branches')}</span>
            </button>
            <button
              type="button"
              tabIndex={-1}
              className={`tui-toggle ${confirm.force ? 'is-on' : ''}`}
              onClick={() => dispatch({ type: 'confirmToggle', option: 'force' })}
            >
              <span className="tui-toggle-mark">{confirm.force ? '●' : '○'}</span>
              <kbd>f</kbd>
              <span>{t('Force dirty worktrees')}</span>
            </button>
            <button
              type="button"
              tabIndex={-1}
              disabled={confirm.keep}
              className={`tui-toggle ${confirm.forceBranch && !confirm.keep ? 'is-on' : ''} ${confirm.keep ? 'is-disabled' : ''}`}
              onClick={() => dispatch({ type: 'confirmToggle', option: 'forceBranch' })}
            >
              <span className="tui-toggle-mark">{confirm.forceBranch && !confirm.keep ? '●' : '○'}</span>
              <kbd>x</kbd>
              <span>{t('Force branch delete')}</span>
            </button>
          </div>
        ) : null}
      </div>
      <div className="tui-dialog-actions">
        <button
          type="button"
          tabIndex={-1}
          className={`tui-button ${confirm.danger ? 'is-danger' : 'is-accent'}`}
          onClick={() => dispatch({ type: 'confirmRun' })}
        >
          ↵ {t('Confirm')}
        </button>
        <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'closeOverlay' })}>
          esc {t('Cancel')}
        </button>
      </div>
    </div>
  );
}
