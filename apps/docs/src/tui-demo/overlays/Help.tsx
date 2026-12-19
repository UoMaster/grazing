import type { Dispatch, RefObject } from 'react';
import { helpSections } from '../data';
import { tuiT } from '../copy';
import { Hint } from '../ui';
import type { Action, TuiState } from '../types';

type Props = {
  language: TuiState['language'];
  dispatch: Dispatch<Action>;
  helpRef: RefObject<HTMLDivElement | null>;
};

export function HelpOverlay({ language, dispatch, helpRef }: Props) {
  const t = (en: string) => tuiT(language, en);
  return (
    <div className="tui-dialog tui-help" role="dialog" aria-label={t('Keys')}>
      <div className="tui-dialog-bar">
        <b>{t('Keys')}</b>
      </div>
      <div className="tui-help-body" ref={helpRef}>
        {helpSections(language).map((section) => (
          <div key={section.title} className="tui-help-section">
            <b>{section.title}</b>
            {section.items.map(([keys, label]) => (
              <div key={keys} className="tui-help-row">
                <kbd>{keys}</kbd>
                <span>{label}</span>
              </div>
            ))}
          </div>
        ))}
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'closeOverlay' })}>
          esc {t('Close')}
        </button>
        <span className="tui-foot-note">
          <Hint keys="j/k" label={t('Scroll')} />
        </span>
      </div>
    </div>
  );
}
