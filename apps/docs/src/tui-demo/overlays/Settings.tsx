import type { Dispatch } from 'react';
import { tuiT } from '../copy';
import { Hint } from '../ui';
import type { Action, TuiState } from '../types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
};

export function SettingsOverlay({ state, dispatch }: Props) {
  const t = (en: string) => tuiT(state.language, en);
  return (
    <div className="tui-dialog tui-settings-dialog" role="dialog" aria-label={t('Settings')}>
      <div className="tui-dialog-bar">
        <b>{t('Settings')}</b>
      </div>
      <div className="tui-settings-body">
        <div className="tui-settings-section">{t('General')}</div>
        <button
          type="button"
          tabIndex={-1}
          className="tui-settings-row is-selected"
          onClick={() => dispatch({ type: 'settingsToggle' })}
        >
          <span>
            <span className="tui-row-mark">▸</span>
            {t('Language')}
          </span>
          <em>{state.language}</em>
        </button>
        <div className="tui-build-note">{t('Changes apply immediately and are saved globally')}</div>
      </div>
      <div className="tui-dialog-foot">
        <Hint keys="j/k" label={t('Move')} />
        <Hint keys="↵" label={t('Change')} />
        <Hint keys="esc" label={t('Close')} />
      </div>
    </div>
  );
}
