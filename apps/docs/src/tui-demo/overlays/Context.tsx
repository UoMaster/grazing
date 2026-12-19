import type { CSSProperties, Dispatch } from 'react';
import { tuiT } from '../copy';
import type { Action, Overlay, TuiState } from '../types';

type Props = {
  language: TuiState['language'];
  context: Extract<Overlay, { kind: 'context' }>;
  dispatch: Dispatch<Action>;
};

export function ContextOverlay({ language, context, dispatch }: Props) {
  const t = (en: string) => tuiT(language, en);
  const style: CSSProperties | undefined =
    context.x !== undefined && context.y !== undefined ? { left: context.x, top: context.y } : undefined;
  return (
    <div className={`tui-context ${style ? 'is-anchored' : 'is-centered'}`} style={style} role="menu" aria-label={context.title}>
      <div className="tui-context-title">{context.title}</div>
      <div className="tui-context-items">
        {context.items.map((item, index) => (
          <button
            key={`${item.label}-${index}`}
            type="button"
            tabIndex={-1}
            className={`tui-row tui-context-item ${index === context.selected ? 'is-selected' : ''}`}
            onClick={() => dispatch({ type: 'runCommand', command: item.command })}
          >
            <span className="tui-row-mark">{index === context.selected ? '▸' : ' '}</span>
            <span className="tui-row-label">{item.label}</span>
            <em>{item.hint}</em>
          </button>
        ))}
      </div>
      <div className="tui-context-foot">↑↓ {t('Move')} · ↵ {t('Run')} · esc {t('Close')}</div>
    </div>
  );
}
