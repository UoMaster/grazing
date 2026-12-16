import type { Dispatch, RefObject } from 'react';
import { Hint } from './ui';
import { selectedWorkspace } from './state';
import type { Action, DiffMode, TuiState } from './types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
  activityRef: RefObject<HTMLDivElement | null>;
  patchRef: RefObject<HTMLDivElement | null>;
};

type Entry = { keys: string; label: string; run: () => void };

const nextMode: Record<DiffMode, DiffMode> = { working: 'staged', staged: 'base', base: 'working' };

export function Footer({ state, dispatch, activityRef, patchRef }: Props) {
  if (state.ended) return null;
  const entries: Entry[] = [];
  const command = (kind: 'newWorkspace' | 'changes' | 'syncWorkspace' | 'shipWorkspace' | 'checkWorkspace' | 'landWorkspace' | 'runAll' | 'help' | 'refresh') => {
    dispatch({ type: 'runCommand', command: { kind } });
  };

  if (state.focus === 'sidebar') {
    entries.push(
      { keys: 'j/k', label: 'workspace', run: () => dispatch({ type: 'move', delta: 1, scope: 'sidebar' }) },
      { keys: '↵', label: 'main', run: () => dispatch({ type: 'setFocus', focus: 'main' }) },
      { keys: '/', label: 'filter', run: () => dispatch({ type: 'startFilter' }) },
      { keys: 'n', label: 'new', run: () => command('newWorkspace') }
    );
    const workspace = selectedWorkspace(state);
    const groups = new Set(state.workspaces.map((entry) => entry.group).filter(Boolean));
    if (workspace?.group && groups.size > 1) {
      entries.splice(1, 0, {
        keys: 'h/l',
        label: 'fold',
        run: () => dispatch({ type: 'toggleGroup', group: workspace.group })
      });
    }
  } else if (state.view === 'overview') {
    entries.push(
      { keys: 'j/k', label: 'project', run: () => dispatch({ type: 'move', delta: 1 }) },
      { keys: '↵', label: 'menu', run: () => dispatch({ type: 'openContext' }) },
      { keys: 'd', label: 'changes', run: () => command('changes') },
      { keys: 's', label: 'sync', run: () => command('syncWorkspace') },
      { keys: 'S', label: 'ship', run: () => command('shipWorkspace') },
      { keys: 'x', label: 'run', run: () => command('runAll') }
    );
  } else if (state.view === 'ship') {
    entries.push(
      { keys: 'j/k', label: 'project', run: () => dispatch({ type: 'move', delta: 1 }) },
      { keys: '↵', label: 'menu', run: () => dispatch({ type: 'openContext' }) },
      { keys: 'S', label: 'ship', run: () => command('shipWorkspace') },
      { keys: 'C', label: 'check', run: () => command('checkWorkspace') },
      { keys: 'L', label: 'land', run: () => command('landWorkspace') },
      { keys: 'r', label: 'refresh', run: () => command('refresh') }
    );
  } else if (state.view === 'changes') {
    const pan = (delta: number) => patchRef.current?.scrollBy({ left: delta });
    if (state.changes.patchFocus) {
      entries.push({ keys: 'j/k', label: 'scroll', run: () => patchRef.current?.scrollBy({ top: 48 }) });
      if (state.changes.wrap) {
        entries.push({ keys: 'W', label: 'nowrap', run: () => dispatch({ type: 'toggleWrap' }) });
      } else {
        entries.push({ keys: 'h/l', label: 'pan', run: () => pan(48) });
        entries.push({ keys: 'W', label: 'wrap', run: () => dispatch({ type: 'toggleWrap' }) });
      }
      entries.push({
        keys: 'esc',
        label: state.changes.fullscreen ? 'exit full' : 'files',
        run: () => dispatch({ type: 'back' })
      });
      if (!state.changes.fullscreen) {
        entries.push({ keys: 'f', label: 'full', run: () => dispatch({ type: 'toggleFullscreen' }) });
      }
    } else {
      entries.push(
        { keys: 'j/k', label: 'row', run: () => dispatch({ type: 'move', delta: 1 }) },
        { keys: 'h/l', label: 'fold', run: () => dispatch({ type: 'foldRight' }) },
        { keys: '↵', label: 'open', run: () => dispatch({ type: 'enter' }) },
        { keys: 'w/S/b', label: 'mode', run: () => dispatch({ type: 'setDiffMode', mode: nextMode[state.changes.mode] }) },
        {
          keys: 'f',
          label: state.changes.fullscreen ? 'exit full' : 'full',
          run: () => dispatch({ type: 'toggleFullscreen' })
        },
        { keys: 'A', label: 'scope', run: () => dispatch({ type: 'changesScope' }) }
      );
    }
  } else {
    entries.push(
      { keys: 'j/k', label: 'scroll', run: () => activityRef.current?.scrollBy({ top: 48 }) },
      { keys: 'g/G', label: 'ends', run: () => {
        if (activityRef.current) activityRef.current.scrollTop = activityRef.current.scrollHeight;
      } }
    );
    if (state.job) {
      entries.push({ keys: 'e', label: 'stop', run: () => dispatch({ type: 'openCancelJob' }) });
    }
  }

  return (
    <div className="tui-footer">
      <div className="tui-footer-hints">
        {entries.map((entry) => (
          <Hint key={`${entry.keys}-${entry.label}`} keys={entry.keys} label={entry.label} onClick={entry.run} />
        ))}
      </div>
      <div className="tui-footer-global">
        <Hint keys="?" label="keys" onClick={() => command('help')} />
        <Hint keys="^p" label="command" onClick={() => dispatch({ type: 'openPalette' })} />
        <Hint keys="q" label="quit" onClick={() => dispatch({ type: 'quitRequest' })} />
      </div>
    </div>
  );
}
