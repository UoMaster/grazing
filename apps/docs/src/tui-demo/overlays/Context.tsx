import type { CSSProperties, Dispatch } from 'react';
import type { Action, Overlay } from '../types';

type Props = {
  context: Extract<Overlay, { kind: 'context' }>;
  dispatch: Dispatch<Action>;
};

export function ContextOverlay({ context, dispatch }: Props) {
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
            className={`tui-context-item ${index === context.selected ? 'is-selected' : ''}`}
            onClick={() => dispatch({ type: 'runCommand', command: item.command })}
          >
            <span>{item.label}</span>
            <em>{item.hint}</em>
          </button>
        ))}
      </div>
      <div className="tui-context-foot">↑↓ move · ↵ run · esc close</div>
    </div>
  );
}
