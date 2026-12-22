import type { Dispatch, KeyboardEvent, RefObject } from 'react';
import { selectedWorkspace, topOverlay, visibleBuildProjects } from './state';
import type { Action, TuiState, View } from './types';

type Refs = {
  activity: RefObject<HTMLDivElement | null>;
  patch: RefObject<HTMLDivElement | null>;
  help: RefObject<HTMLDivElement | null>;
};

const order: View[] = ['overview', 'changes', 'activity'];

function scroll(element: RefObject<HTMLDivElement | null>, delta: number) {
  element.current?.scrollBy({ top: delta * 48 });
}

function ends(element: RefObject<HTMLDivElement | null>, last: boolean) {
  if (!element.current) return;
  element.current.scrollTop = last ? element.current.scrollHeight : 0;
}

export function handleTuiKey(
  event: KeyboardEvent<HTMLElement>,
  state: TuiState,
  dispatch: Dispatch<Action>,
  refs: Refs,
  compact: boolean
) {
  const key = event.key;
  const target = event.target as HTMLElement;
  const typing = target.tagName === 'INPUT' || target.tagName === 'TEXTAREA';
  if (event.metaKey || event.altKey) return;

  if (event.ctrlKey && key.toLowerCase() === 'c') {
    if (typing) return;
    event.preventDefault();
    dispatch({ type: 'quitRequest' });
    return;
  }
  if (event.ctrlKey && key.toLowerCase() === 'p') {
    event.preventDefault();
    if (!state.overlays.length) dispatch({ type: 'openPalette' });
    return;
  }
  if (event.ctrlKey) return;

  if (state.ended) {
    if (key === 'Enter' || key === ' ' || key === 'Escape') {
      event.preventDefault();
      dispatch({ type: 'restart' });
    }
    return;
  }

  const top = topOverlay(state);
  if (top) {
    if (typing) return;
    if (top.kind === 'help') {
      if (key === 'j' || key === 'ArrowDown') scroll(refs.help, 1);
      else if (key === 'k' || key === 'ArrowUp') scroll(refs.help, -1);
      else if (key === 'Escape' || key === '?') dispatch({ type: 'closeOverlay' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'settings') {
      if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else if (key === 'Enter' || key === ' ' || key === 'ArrowRight' || key === 'l' || key === 'ArrowLeft' || key === 'h') {
        dispatch({ type: 'settingsToggle' });
      } else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'theme') {
      if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'themeMove', delta: 1 });
      else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'themeMove', delta: -1 });
      else if (key === 'PageDown') dispatch({ type: 'themeMove', delta: 10 });
      else if (key === 'PageUp') dispatch({ type: 'themeMove', delta: -10 });
      else if (key === 'Home') dispatch({ type: 'themeSelect', index: 0 });
      else if (key === 'End') dispatch({ type: 'themeSelect', index: 99 });
      else if (key === 'Enter') dispatch({ type: 'themeApply' });
      else if (key === 'Escape') dispatch({ type: 'themeCancel' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'palette') {
      if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'paletteMove', delta: 1 });
      else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'paletteMove', delta: -1 });
      else if (key === 'Enter') dispatch({ type: 'paletteRun' });
      else if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'context') {
      if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'contextMove', delta: 1 });
      else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'contextMove', delta: -1 });
      else if (key === 'Enter') dispatch({ type: 'contextRun' });
      else if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'confirm') {
      if (key === 'Enter') dispatch({ type: 'confirmRun' });
      else if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else if (key === 'f' && top.confirm.toggles) dispatch({ type: 'confirmToggle', option: 'force' });
      else if (key === 'b' && top.confirm.toggles) dispatch({ type: 'confirmToggle', option: 'keep' });
      else if (key === 'x' && top.confirm.toggles) dispatch({ type: 'confirmToggle', option: 'forceBranch' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'input') {
      if (key === 'Enter') dispatch({ type: 'modalSubmit' });
      else if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else if (key === 'ArrowUp') dispatch({ type: 'history', delta: -1 });
      else if (key === 'ArrowDown') dispatch({ type: 'history', delta: 1 });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'picker') {
      if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'modalMove', delta: 1 });
      else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'modalMove', delta: -1 });
      else if (key === 'Enter') dispatch({ type: 'modalSubmit' });
      else if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'runtime') {
      if (key === 'Escape' || key === 'Enter' || key === 'q') dispatch({ type: 'closeOverlay' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'runtimeParams') {
      if (key === 'Escape') dispatch({ type: 'closeOverlay' });
      else if (key === 'Enter') dispatch({ type: 'modalSubmit' });
      else if (key === 'ArrowDown' || key === 'Tab') dispatch({ type: 'runtimeParamMove', delta: 1 });
      else if (key === 'ArrowUp' || key === 'BackTab') dispatch({ type: 'runtimeParamMove', delta: -1 });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'build') {
      const build = top.build;
      if (key === 'Escape') {
        event.preventDefault();
        dispatch({ type: 'buildBack' });
        return;
      }
      if (build.step === 'projects') {
        if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'buildMove', delta: 1 });
        else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'buildMove', delta: -1 });
        else if (key === ' ') dispatch({ type: 'buildToggle' });
        else if (key === 'a') dispatch({ type: 'buildToggleAll' });
        else if (key === 'Enter') dispatch({ type: 'buildNext' });
        else return;
        event.preventDefault();
        return;
      }
      if (build.step === 'intent') {
        if (key === 'Enter') dispatch({ type: 'buildNext' });
        else if (key === 'Tab') {
          dispatch({ type: 'buildNext' });
          dispatch({ type: 'buildManualMode', value: true });
        } else return;
        event.preventDefault();
        return;
      }
      if (build.step === 'name') {
        if (build.namesLoading) {
          if (key === 'Tab') dispatch({ type: 'buildManualMode', value: true });
          else return;
        } else if (build.manualMode) {
          if (key === 'Enter') dispatch({ type: 'buildNameUse' });
          else if (key === 'Tab') dispatch({ type: 'buildManualMode', value: false });
          else return;
        } else if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'buildNameMove', delta: 1 });
        else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'buildNameMove', delta: -1 });
        else if (key === 'Enter') dispatch({ type: 'buildNameUse' });
        else if (key === 'r') dispatch({ type: 'buildNamesLoading' });
        else if (key === 'Tab') dispatch({ type: 'buildManualMode', value: true });
        else return;
        event.preventDefault();
        return;
      }
      if (build.step === 'preview') {
        if (key === 'Enter' || key === 'c') dispatch({ type: 'buildNext' });
        else return;
        event.preventDefault();
        return;
      }
      if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'baseMove', delta: 1 });
      else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'baseMove', delta: -1 });
      else if (key === 'Enter') {
        const index = visibleBuildProjects(build)[build.cursor];
        const project = build.projects[index ?? -1];
        if (project) dispatch({ type: 'pickerOpen', project: project.name });
      } else if (key === 'c') dispatch({ type: 'buildNext' });
      else return;
      event.preventDefault();
      return;
    }
    if (top.kind === 'agents') {
      if (top.step === 'tools') {
        if (key === 'Enter') dispatch({ type: 'agentChoose' });
        else if (key === 'Escape') dispatch({ type: 'closeOverlay' });
        else if (key === 'ArrowDown' || key === 'j') dispatch({ type: 'agentMove', delta: 1 });
        else if (key === 'ArrowUp' || key === 'k') dispatch({ type: 'agentMove', delta: -1 });
        else return;
        event.preventDefault();
        return;
      }
      if (key === 'Escape') {
        event.preventDefault();
        dispatch({ type: 'agentBack' });
      }
      return;
    }
    return;
  }

  if (typing) return;

  if (key === '?') {
    event.preventDefault();
    dispatch({ type: 'runCommand', command: { kind: 'help' } });
    return;
  }
  if (key === 't') {
    event.preventDefault();
    dispatch({ type: 'openTheme' });
    return;
  }
  if (key === 's') {
    event.preventDefault();
    dispatch({ type: 'openSettings' });
    return;
  }
  if (key === 'F') {
    event.preventDefault();
    dispatch({ type: 'fetchRemotes' });
    return;
  }
  if (key === ':') {
    event.preventDefault();
    dispatch({ type: 'openPalette' });
    return;
  }
  if (key === '/') {
    event.preventDefault();
    if (compact) dispatch({ type: 'openPalette' });
    else dispatch({ type: 'startFilter' });
    return;
  }
  if (key === 'q') {
    event.preventDefault();
    dispatch({ type: 'quitRequest' });
    return;
  }
  if (key === 'n') {
    dispatch({ type: 'runCommand', command: { kind: 'newWorkspace' } });
    return;
  }
  if (key === 'a') {
    dispatch({ type: 'runCommand', command: { kind: 'addProject' } });
    return;
  }
  if (key === 'x') {
    dispatch({ type: 'runCommand', command: { kind: 'runAll' } });
    return;
  }
  if (key === 'R') {
    dispatch({ type: 'runCommand', command: { kind: 'runtimeRun' } });
    return;
  }
  if (key === 'v') {
    dispatch({ type: 'runCommand', command: { kind: 'runtimeLogs' } });
    return;
  }
  if (key === 'm') {
    event.preventDefault();
    dispatch({ type: 'openContext' });
    return;
  }
  if (key === 'd') {
    dispatch({ type: 'runCommand', command: { kind: 'changes' } });
    return;
  }
  if (key === 'D') {
    if (state.project) dispatch({ type: 'runCommand', command: { kind: 'changes', project: state.project } });
    return;
  }
  if (key === '1') {
    dispatch({ type: 'setView', view: 'overview' });
    return;
  }
  if (key === '2') {
    dispatch({ type: 'setView', view: 'changes' });
    return;
  }
  if (key === '3') {
    dispatch({ type: 'setView', view: 'activity' });
    return;
  }
  if (key === 'Tab' || (key === 'Tab' && event.shiftKey)) {
    event.preventDefault();
    const index = order.indexOf(state.view);
    const next = event.shiftKey ? (index + order.length - 1) % order.length : (index + 1) % order.length;
    dispatch({ type: 'setView', view: order[next] });
    return;
  }
  if (key === 'BackTab') {
    event.preventDefault();
    const index = order.indexOf(state.view);
    dispatch({ type: 'setView', view: order[(index + order.length - 1) % order.length] });
    return;
  }
  if (key === 'j' || key === 'ArrowDown' || key === 'PageDown') {
    event.preventDefault();
    const delta = key === 'PageDown' ? 10 : 1;
    if (state.focus === 'main' && state.view === 'activity') scroll(refs.activity, delta);
    else if (state.focus === 'main' && state.view === 'changes' && state.changes.patchFocus) scroll(refs.patch, delta);
    else dispatch({ type: 'move', delta });
    return;
  }
  if (key === 'k' || key === 'ArrowUp' || key === 'PageUp') {
    event.preventDefault();
    const delta = key === 'PageUp' ? -10 : -1;
    if (state.focus === 'main' && state.view === 'activity') scroll(refs.activity, delta);
    else if (state.focus === 'main' && state.view === 'changes' && state.changes.patchFocus) scroll(refs.patch, delta);
    else dispatch({ type: 'move', delta });
    return;
  }
  if (key === 'g' || key === 'G') {
    event.preventDefault();
    const last = key === 'G';
    if (state.focus === 'main' && state.view === 'activity') ends(refs.activity, last);
    else if (state.focus === 'main' && state.view === 'changes' && state.changes.patchFocus) ends(refs.patch, last);
    else dispatch({ type: 'jump', last });
    return;
  }
  if (key === 'h' || key === 'ArrowLeft') {
    event.preventDefault();
    if (state.focus === 'sidebar') {
      const workspace = selectedWorkspace(state);
      const groups = new Set(state.workspaces.map((entry) => entry.group).filter(Boolean));
      if (workspace?.group && groups.size > 1) dispatch({ type: 'toggleGroup', group: workspace.group });
    } else if (state.view === 'changes') {
      if (state.changes.patchFocus) {
        refs.patch.current?.scrollBy({ left: -48 });
      } else {
        dispatch({ type: 'foldLeft' });
      }
    } else {
      dispatch({ type: 'setFocus', focus: 'sidebar' });
    }
    return;
  }
  if (key === 'l' || key === 'ArrowRight') {
    event.preventDefault();
    if (state.focus === 'sidebar') {
      const workspace = selectedWorkspace(state);
      if (workspace?.group && state.collapsed.includes(workspace.group)) {
        dispatch({ type: 'toggleGroup', group: workspace.group });
      } else {
        dispatch({ type: 'setFocus', focus: 'main' });
      }
    } else if (state.view === 'changes') {
      if (state.changes.patchFocus) {
        refs.patch.current?.scrollBy({ left: 48 });
      } else {
        dispatch({ type: 'foldRight' });
      }
    }
    return;
  }
  if (key === ' ' && state.focus === 'main' && state.view === 'changes' && !state.changes.patchFocus) {
    event.preventDefault();
    dispatch({ type: 'toggleDir' });
    return;
  }
  if (key === 'f' && state.view === 'changes') {
    event.preventDefault();
    dispatch({ type: 'toggleFullscreen' });
    return;
  }
  if (key === 'Enter') {
    event.preventDefault();
    dispatch({ type: 'enter' });
    return;
  }
  if (key === 'Escape') {
    event.preventDefault();
    if (state.focus === 'sidebar') {
      (event.currentTarget as HTMLElement).blur();
      return;
    }
    dispatch({ type: 'back' });
    return;
  }
  if (key === 'y' || key === 'o') {
    const main = state.focus === 'main' && state.project;
    if (main && state.project) {
      dispatch({
        type: 'runCommand',
        command: key === 'y' ? { kind: 'copyProjectPath', project: state.project } : { kind: 'openProjectPath', project: state.project }
      });
    } else {
      dispatch({
        type: 'runCommand',
        command: key === 'y' ? { kind: 'copyWorkspacePath' } : { kind: 'openWorkspacePath' }
      });
    }
    return;
  }
  if (key === 'r') {
    dispatch({ type: 'refresh' });
    return;
  }
  if (key === 'u') {
    event.preventDefault();
    dispatch({ type: 'runCommand', command: { kind: 'upgrade' } });
    return;
  }
  if (key === 'z') {
    event.preventDefault();
    dispatch({ type: 'toggleSidebar' });
    return;
  }
  if (key === '[' || key === ']') {
    event.preventDefault();
    dispatch({ type: 'cycleWorkspace', delta: key === ']' ? 1 : -1 });
    return;
  }
  if (state.view === 'changes') {
    if (key === 'w') {
      dispatch({ type: 'setDiffMode', mode: 'working' });
      return;
    }
    if (key === 'S') {
      dispatch({ type: 'setDiffMode', mode: 'staged' });
      return;
    }
    if (key === 'b') {
      dispatch({ type: 'setDiffMode', mode: 'base' });
      return;
    }
    if (key === 'A') {
      dispatch({ type: 'changesScope' });
      return;
    }
    if (key === 'W') {
      dispatch({ type: 'toggleWrap' });
      return;
    }
  }
  if (key === 'e' && state.view === 'activity' && state.job) {
    dispatch({ type: 'openCancelJob' });
  }
}
