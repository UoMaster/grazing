import { useEffect, useRef, type Dispatch, type KeyboardEvent } from 'react';
import { pickerBranches } from '../reduceBuild';
import { currentBuild } from '../state';
import type { Action, Overlay, TuiState } from '../types';

type Props = {
  state: TuiState;
  picker: Extract<Overlay, { kind: 'picker' }>;
  dispatch: Dispatch<Action>;
};

export function PickerOverlay({ state, picker, dispatch }: Props) {
  const listRef = useRef<HTMLDivElement>(null);
  const branches = pickerBranches(picker.project, picker.value);
  const selected = Math.min(picker.selected, Math.max(0, branches.length - 1));
  const build = currentBuild(state);
  const current = build?.bases[picker.project];

  useEffect(() => {
    const node = listRef.current?.querySelector<HTMLElement>(`[data-branch="${selected}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [selected]);

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      dispatch({ type: 'modalMove', delta: event.key === 'ArrowDown' ? 1 : -1 });
    } else if (event.key === 'Enter') {
      event.preventDefault();
      dispatch({ type: 'modalSubmit' });
    } else if (event.key === 'Escape') {
      event.preventDefault();
      dispatch({ type: 'closeOverlay' });
    }
  };

  return (
    <div className="tui-dialog tui-picker" role="dialog" aria-label={picker.title}>
      <div className="tui-dialog-bar">
        <b>{picker.title}</b>
        <span>base branch</span>
      </div>
      <div className="tui-palette-field">
        <span>/</span>
        <input
          autoFocus
          value={picker.value}
          spellCheck={false}
          placeholder="filter branches"
          onChange={(event) => dispatch({ type: 'modalValue', value: event.target.value })}
          onKeyDown={onKeyDown}
          aria-label="filter branches"
        />
      </div>
      <div className="tui-rule" />
      <div className="tui-picker-list" ref={listRef}>
        {branches.length === 0 ? <div className="tui-row-note">no matching branches</div> : null}
        {branches.map((branch, index) => (
          <button
            key={branch}
            type="button"
            tabIndex={-1}
            data-branch={index}
            className={`tui-picker-item ${index === selected ? 'is-selected' : ''}`}
            onClick={() => dispatch({ type: 'chooseBase', project: picker.project, base: branch })}
          >
            <span>{branch}</span>
            {branch === current ? <em>current</em> : null}
          </button>
        ))}
      </div>
      <div className="tui-dialog-foot">
        <span>type to filter</span>
        <span>↑↓ select</span>
        <span>↵ choose</span>
        <span>esc back</span>
      </div>
    </div>
  );
}
