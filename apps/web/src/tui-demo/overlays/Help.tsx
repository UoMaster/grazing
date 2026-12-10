import type { Dispatch, RefObject } from 'react';
import { helpSections } from '../data';
import type { Action } from '../types';

type Props = {
  dispatch: Dispatch<Action>;
  helpRef: RefObject<HTMLDivElement | null>;
};

export function HelpOverlay({ dispatch, helpRef }: Props) {
  return (
    <div className="tui-dialog tui-help" role="dialog" aria-label="keys">
      <div className="tui-dialog-bar">
        <b>keys</b>
        <button type="button" tabIndex={-1} className="tui-dialog-close" onClick={() => dispatch({ type: 'closeOverlay' })}>
          esc close
        </button>
      </div>
      <div className="tui-help-body" ref={helpRef}>
        {helpSections.map((section) => (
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
      <div className="tui-dialog-foot">
        <span>j/k scroll</span>
        <span>esc close</span>
      </div>
    </div>
  );
}
