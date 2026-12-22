import type { Dispatch, RefObject } from 'react';
import { Hint } from './ui';
import { selectedWorkspace, topOverlay } from './state';
import { tuiT } from './copy';
import { runtimeForWorkspace } from './runtime';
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
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const entries: Entry[] = [];
  const top = topOverlay(state);
  const command = (kind: 'newWorkspace' | 'changes' | 'runAll' | 'help' | 'runtimeRun' | 'runtimeLogs') => {
    dispatch({ type: 'runCommand', command: { kind } });
  };

  if (state.focus === 'sidebar') {
    entries.push(
      { keys: 'j/k', label: t('Workspace'), run: () => dispatch({ type: 'move', delta: 1, scope: 'sidebar' }) },
      { keys: '↵', label: t('Main'), run: () => dispatch({ type: 'setFocus', focus: 'main' }) },
      { keys: '/', label: t('Filter'), run: () => dispatch({ type: 'startFilter' }) },
      { keys: 'n', label: t('New'), run: () => command('newWorkspace') }
    );
    const workspace = selectedWorkspace(state);
    const groups = new Set(state.workspaces.map((entry) => entry.group).filter(Boolean));
    if (workspace?.group && groups.size > 1) {
      entries.splice(1, 0, {
        keys: 'h/l',
        label: t('Fold'),
        run: () => dispatch({ type: 'toggleGroup', group: workspace.group })
      });
    }
  } else if (state.view === 'overview') {
    entries.push(
      { keys: 'j/k', label: t('Project'), run: () => dispatch({ type: 'move', delta: 1 }) },
      { keys: '↵', label: t('Menu'), run: () => dispatch({ type: 'openContext' }) },
      { keys: 'd', label: t('Changes'), run: () => command('changes') },
      { keys: 'x', label: t('Run'), run: () => command('runAll') },
      { keys: 'F', label: t('Fetch'), run: () => dispatch({ type: 'fetchRemotes' }) }
    );
    if (runtimeForWorkspace(state, selectedWorkspace(state))) {
      entries.push(
        { keys: 'R', label: t('Runtime'), run: () => command('runtimeRun') },
        { keys: 'v', label: t('Log'), run: () => command('runtimeLogs') }
      );
    }
  } else if (state.view === 'changes') {
    const pan = (delta: number) => patchRef.current?.scrollBy({ left: delta });
    if (state.changes.patchFocus) {
      entries.push({ keys: 'j/k', label: t('Scroll'), run: () => patchRef.current?.scrollBy({ top: 48 }) });
      if (state.changes.wrap) {
        entries.push({ keys: 'W', label: t('No wrap'), run: () => dispatch({ type: 'toggleWrap' }) });
      } else {
        entries.push({ keys: 'h/l', label: t('Pan'), run: () => pan(48) });
        entries.push({ keys: 'W', label: t('Wrap'), run: () => dispatch({ type: 'toggleWrap' }) });
      }
      entries.push({
        keys: 'esc',
        label: t(state.changes.fullscreen ? 'Exit full' : 'Files'),
        run: () => dispatch({ type: 'back' })
      });
      if (!state.changes.fullscreen) {
        entries.push({ keys: 'f', label: t('Full'), run: () => dispatch({ type: 'toggleFullscreen' }) });
      }
    } else {
      entries.push(
        { keys: 'j/k', label: t('Row'), run: () => dispatch({ type: 'move', delta: 1 }) },
        { keys: 'h/l', label: t('Fold'), run: () => dispatch({ type: 'foldRight' }) },
        { keys: '↵', label: t('Open'), run: () => dispatch({ type: 'enter' }) },
        { keys: 'w/S/b', label: t('Mode'), run: () => dispatch({ type: 'setDiffMode', mode: nextMode[state.changes.mode] }) },
        {
          keys: 'f',
          label: t(state.changes.fullscreen ? 'Exit full' : 'Full'),
          run: () => dispatch({ type: 'toggleFullscreen' })
        },
        { keys: 'A', label: t('Scope'), run: () => dispatch({ type: 'changesScope' }) }
      );
    }
  } else {
    entries.push(
      { keys: 'j/k', label: t('Scroll'), run: () => activityRef.current?.scrollBy({ top: 48 }) },
      { keys: 'g/G', label: t('Ends'), run: () => {
        if (activityRef.current) activityRef.current.scrollTop = activityRef.current.scrollHeight;
      } }
    );
    if (state.job) {
      entries.push({ keys: 'e', label: t('Stop'), run: () => dispatch({ type: 'openCancelJob' }) });
    }
  }

  if (top?.kind === 'context') {
    entries.length = 0;
    entries.push(
      { keys: '↑↓', label: t('Move'), run: () => dispatch({ type: 'contextMove', delta: 1 }) },
      { keys: '↵', label: t('Run'), run: () => dispatch({ type: 'contextRun' }) },
      { keys: 'esc', label: t('Close'), run: () => dispatch({ type: 'closeOverlay' }) }
    );
  }

  return (
    <div className="tui-footer">
      <div className="tui-footer-hints">
        {entries.map((entry) => (
          <Hint key={`${entry.keys}-${entry.label}`} keys={entry.keys} label={entry.label} onClick={entry.run} />
        ))}
      </div>
      <div className="tui-footer-global">
        <Hint keys="?" label={t('Keys')} onClick={() => command('help')} />
        <Hint keys="^p" label={t('Command')} onClick={() => dispatch({ type: 'openPalette' })} />
        <Hint keys="t" label={t('Theme')} onClick={() => dispatch({ type: 'openTheme' })} />
        <Hint keys="s" label={t('Settings')} onClick={() => dispatch({ type: 'openSettings' })} />
        <Hint keys="q" label={t('Quit')} onClick={() => dispatch({ type: 'quitRequest' })} />
      </div>
    </div>
  );
}
