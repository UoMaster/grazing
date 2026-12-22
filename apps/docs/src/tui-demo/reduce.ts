import { applyCommand, quitRequest } from './commands';
import { tuiT } from './copy';
import { buildChangeTree, type ChangeTreeRow } from './changesTree';
import { diffFiles } from './data';
import { finishJob, initialState, selectedWorkspace, toastState, visibleWorkspaces } from './state';
import { finishRuntime } from './runtime';
import { reduceOverlay } from './reduceOverlays';
import type { Action, TuiState } from './types';

function changeRows(state: TuiState): ChangeTreeRow[] {
  const workspace = selectedWorkspace(state);
  if (!workspace) return [];
  return buildChangeTree(diffFiles(workspace, state.changes.mode, state.changes.project), state.changes.collapsed);
}

function toggleDirAt(state: TuiState, index: number): TuiState {
  const workspace = selectedWorkspace(state);
  if (!workspace) return state;
  const files = diffFiles(workspace, state.changes.mode, state.changes.project);
  const rows = buildChangeTree(files, state.changes.collapsed);
  const row = rows[index];
  if (!row || row.kind !== 'dir') return state;
  const collapsed = state.changes.collapsed.includes(row.key)
    ? state.changes.collapsed.filter((key) => key !== row.key)
    : [...state.changes.collapsed, row.key];
  const next = buildChangeTree(files, collapsed);
  const cursor = next.findIndex((entry) => entry.kind === 'dir' && entry.key === row.key);
  return {
    ...state,
    changes: {
      ...state.changes,
      collapsed,
      selected: cursor < 0 ? Math.min(index, Math.max(0, next.length - 1)) : cursor
    }
  };
}

function selectFirstVisible(next: TuiState): TuiState {
  const visible = visibleWorkspaces(next);
  if (visible.length === 0) return { ...next, selected: null, project: null };
  if (next.selected && visible.some((workspace) => workspace.id === next.selected)) return next;
  const first = visible[0];
  return { ...next, selected: first.id, project: first.projects[0]?.name ?? null };
}

function moveSidebar(state: TuiState, delta: number): TuiState {
  const visible = visibleWorkspaces(state);
  if (visible.length === 0) return state;
  const current = state.selected ? visible.findIndex((workspace) => workspace.id === state.selected) : -1;
  const next = current < 0 ? 0 : (((current + delta) % visible.length) + visible.length) % visible.length;
  const workspace = visible[next];
  return {
    ...state,
    selected: workspace.id,
    project: workspace.projects[0]?.name ?? null,
    focus: 'sidebar',
    changes: { ...state.changes, project: undefined, selected: 0, collapsed: [], patchFocus: false, fullscreen: false }
  };
}

function moveMain(state: TuiState, delta: number): TuiState {
  const workspace = selectedWorkspace(state);
  if (!workspace) return state;
  if (state.view === 'overview') {
    if (workspace.projects.length === 0) return state;
    const current = workspace.projects.findIndex((project) => project.name === state.project);
    const next = Math.min(Math.max((current < 0 ? 0 : current) + delta, 0), workspace.projects.length - 1);
    return { ...state, project: workspace.projects[next].name, focus: 'main' };
  }
  if (state.view === 'changes') {
    if (state.changes.patchFocus) return state;
    const rows = changeRows(state);
    if (rows.length === 0) return state;
    const selected = Math.min(Math.max(state.changes.selected + delta, 0), rows.length - 1);
    return { ...state, focus: 'main', changes: { ...state.changes, selected } };
  }
  return state;
}

export function reducer(state: TuiState, action: Action): TuiState {
  const overlay = reduceOverlay(state, action);
  if (overlay) return overlay;
  switch (action.type) {
    case 'cycleWorkspace': {
      const visible = visibleWorkspaces(state);
      if (visible.length === 0) return state;
      const current = state.selected ? visible.findIndex((workspace) => workspace.id === state.selected) : -1;
      const index = current < 0 ? 0 : (((current + action.delta) % visible.length) + visible.length) % visible.length;
      const workspace = visible[index];
      return {
        ...state,
        selected: workspace.id,
        project: workspace.projects[0]?.name ?? null,
        changes: { ...state.changes, project: undefined, selected: 0, collapsed: [], patchFocus: false, fullscreen: false }
      };
    }
    case 'toggleSidebar':
      return { ...state, sidebar: !state.sidebar, focus: state.sidebar ? 'main' : 'sidebar' };
    case 'selectWorkspace': {
      const workspace = state.workspaces.find((entry) => entry.id === action.id);
      if (!workspace) return state;
      return {
        ...state,
        selected: workspace.id,
        project: workspace.projects[0]?.name ?? null,
        focus: 'main',
        overlays: [],
        changes: { ...state.changes, project: undefined, selected: 0, collapsed: [], patchFocus: false, fullscreen: false }
      };
    }
    case 'selectProject': {
      const workspace = selectedWorkspace(state);
      if (!workspace?.projects.some((project) => project.name === action.name)) return state;
      return { ...state, project: action.name, focus: 'main' };
    }
    case 'setFocus':
      return { ...state, focus: action.focus };
    case 'setView': {
      if (state.view === action.view) return state;
      return {
        ...state,
        view: action.view,
        focus: 'main',
        overlays: [],
        changes: { ...state.changes, patchFocus: false, fullscreen: false }
      };
    }
    case 'move': {
      const scope = action.scope === 'auto' || !action.scope ? state.focus : action.scope;
      return scope === 'sidebar' ? moveSidebar(state, action.delta) : moveMain(state, action.delta);
    }
    case 'jump': {
      const scope = action.scope === 'auto' || !action.scope ? state.focus : action.scope;
      const workspace = selectedWorkspace(state);
      if (scope === 'sidebar') {
        const visible = visibleWorkspaces(state);
        const target = action.last ? visible[visible.length - 1] : visible[0];
        if (!target) return state;
        return {
          ...state,
          selected: target.id,
          project: target.projects[0]?.name ?? null,
          focus: 'sidebar',
          changes: { ...state.changes, project: undefined, selected: 0, collapsed: [], patchFocus: false, fullscreen: false }
        };
      }
      if (!workspace) return state;
      if (state.view === 'overview' && workspace.projects.length > 0) {
        const project = action.last ? workspace.projects[workspace.projects.length - 1] : workspace.projects[0];
        return { ...state, project: project.name, focus: 'main' };
      }
      if (state.view === 'changes' && !state.changes.patchFocus) {
        const rows = changeRows(state);
        if (rows.length === 0) return state;
        return {
          ...state,
          focus: 'main',
          changes: { ...state.changes, selected: action.last ? rows.length - 1 : 0 }
        };
      }
      return state;
    }
    case 'toggleGroup': {
      const collapsed = state.collapsed.includes(action.group)
        ? state.collapsed.filter((group) => group !== action.group)
        : [...state.collapsed, action.group];
      return selectFirstVisible({ ...state, collapsed });
    }
    case 'filter': {
      return selectFirstVisible({ ...state, filter: action.value });
    }
    case 'startFilter':
      return { ...state, filterActive: true, focus: 'sidebar', overlays: [] };
    case 'endFilter': {
      return selectFirstVisible({
        ...state,
        filterActive: false,
        filter: action.clear ? '' : state.filter
      });
    }
    case 'back': {
      if (state.view === 'changes' && state.changes.fullscreen) {
        return { ...state, changes: { ...state.changes, fullscreen: false } };
      }
      if (state.view === 'changes' && state.changes.patchFocus) {
        return { ...state, changes: { ...state.changes, patchFocus: false } };
      }
      if (state.focus === 'main') return { ...state, focus: 'sidebar' };
      return state;
    }
    case 'enter': {
      if (state.focus === 'sidebar') return { ...state, focus: 'main' };
      if (state.view === 'overview') return reduceOverlay(state, { type: 'openContext' }) ?? state;
      if (state.view === 'changes') {
        if (state.changes.patchFocus) return state;
        const rows = changeRows(state);
        if (rows.length === 0) return state;
        const index = Math.min(state.changes.selected, rows.length - 1);
        const row = rows[index];
        if (row.kind === 'dir') return toggleDirAt(state, index);
        return { ...state, changes: { ...state.changes, patchFocus: true } };
      }
      return state;
    }
    case 'refresh':
      return applyCommand(state, { kind: 'refresh' });
    case 'toast':
      return toastState(state, action.text, action.kind);
    case 'dismissToast':
      return state.toast?.id === action.id ? { ...state, toast: null } : state;
    case 'copy':
      return {
        ...state,
        pendingCopy: { text: action.text, label: action.label },
        toast: { id: state.seq + 1, text: `Copied ${action.label}`, kind: 'success' },
        seq: state.seq + 1
      };
    case 'clearCopy':
      return { ...state, pendingCopy: null };
    case 'runCommand':
      return applyCommand({ ...state, overlays: [], filterActive: false }, action.command);
    case 'setDiffMode':
      return {
        ...state,
        view: 'changes',
        focus: 'main',
        overlays: [],
        changes: { ...state.changes, mode: action.mode, selected: 0, patchFocus: false }
      };
    case 'changesScope': {
      const project = state.changes.project ? undefined : state.project ?? undefined;
      return { ...state, changes: { ...state.changes, project, selected: 0, patchFocus: false } };
    }
    case 'selectRow': {
      const rows = changeRows(state);
      const row = rows[action.index];
      if (!row) return state;
      if (row.kind === 'dir') {
        const next = toggleDirAt(state, action.index);
        return { ...next, focus: 'main', changes: { ...next.changes, patchFocus: false } };
      }
      return { ...state, focus: 'main', changes: { ...state.changes, selected: action.index, patchFocus: false } };
    }
    case 'toggleDir': {
      const rows = changeRows(state);
      if (rows.length === 0) return state;
      return toggleDirAt(state, Math.min(state.changes.selected, rows.length - 1));
    }
    case 'foldLeft': {
      const rows = changeRows(state);
      const index = Math.min(state.changes.selected, Math.max(0, rows.length - 1));
      const row = rows[index];
      if (!row) return state;
      if (row.kind === 'dir' && !row.collapsed) return toggleDirAt(state, index);
      if (row.depth === 0) return state;
      let parent = -1;
      for (let cursor = index - 1; cursor >= 0; cursor -= 1) {
        const candidate = rows[cursor];
        if (candidate.kind === 'dir' && candidate.depth + 1 === row.depth) {
          parent = cursor;
          break;
        }
      }
      if (parent < 0) return state;
      return { ...state, changes: { ...state.changes, selected: parent } };
    }
    case 'foldRight': {
      const rows = changeRows(state);
      const index = Math.min(state.changes.selected, Math.max(0, rows.length - 1));
      const row = rows[index];
      if (!row || row.kind !== 'dir') return state;
      if (row.collapsed) return toggleDirAt(state, index);
      const next = rows[index + 1];
      if (!next || next.depth <= row.depth) return state;
      return { ...state, changes: { ...state.changes, selected: index + 1 } };
    }
    case 'toggleFullscreen':
      if (state.view !== 'changes') return state;
      return { ...state, focus: 'main', changes: { ...state.changes, fullscreen: !state.changes.fullscreen } };
    case 'toggleWrap':
      if (state.view !== 'changes') return state;
      return { ...state, changes: { ...state.changes, wrap: !state.changes.wrap } };
    case 'patchFocus':
      return { ...state, changes: { ...state.changes, patchFocus: action.value } };
    case 'jobLine': {
      if (!state.job) return state;
      const line = state.job.spec.lines[state.job.index];
      if (!line) return state;
      return {
        ...state,
        lines: [...state.lines, line].slice(-300),
        job: { ...state.job, index: state.job.index + 1 }
      };
    }
    case 'jobFinish':
      return finishJob(state);
    case 'jobCancel': {
      if (!state.job) return state;
      return {
        ...state,
        job: null,
        overlays: [],
        lines: [...state.lines, { text: `· ${tuiT(state.language, 'Job stopped by user')}`, kind: 'dim' }],
        toast: { id: state.seq + 1, text: tuiT(state.language, 'Job stopped'), kind: 'info' },
        seq: state.seq + 1
      };
    }
    case 'quitRequest':
      return quitRequest(state);
    case 'runtimeFinish':
      return finishRuntime(state, action.source);
    case 'restart':
      return initialState();
    case 'runSubmit':
      return state;
    default:
      return state;
  }
}
