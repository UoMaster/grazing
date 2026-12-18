import { emptyBuild } from './data';
import { quitConfirm, removeProjectConfirm, removeWorkspaceConfirm, upgradeConfirm } from './confirms';
import { agentsOverlay } from './state';
import { themeIndex } from './themes';
import type { ContextItem, DemoCommand, PaletteItem, TuiState, Workspace } from './types';

export function selectedWorkspace(state: TuiState): Workspace | undefined {
  return state.workspaces.find((workspace) => workspace.id === state.selected);
}

export function toast(state: TuiState, text: string, kind: 'info' | 'success' | 'error' = 'info'): TuiState {
  return { ...state, toast: { id: state.seq + 1, text, kind }, seq: state.seq + 1 };
}

export function paletteItems(state: TuiState): PaletteItem[] {
  const items: PaletteItem[] = [
    { label: 'new workspace', hint: 'n', command: { kind: 'newWorkspace' } },
    { label: 'add project', hint: 'a', command: { kind: 'addProject' } },
    { label: 'attach to agent tool', hint: '', command: { kind: 'agentTools' } },
    { label: 'run command', hint: 'x', command: { kind: 'runAll' } },
    { label: 'changes', hint: 'd', command: { kind: 'changes' } },
    { label: 'overview', hint: '1', command: { kind: 'overview' } },
    { label: 'activity', hint: '3', command: { kind: 'activity' } },
    { label: 'refresh', hint: 'r', command: { kind: 'refresh' } },
    { label: 'fetch remotes', hint: 'F', command: { kind: 'fetch' } },
    { label: 'upgrade', hint: 'u', command: { kind: 'upgrade' } },
    { label: 'copy workspace path', hint: 'y', command: { kind: 'copyWorkspacePath' } },
    { label: 'open workspace path', hint: 'o', command: { kind: 'openWorkspacePath' } },
    { label: 'remove workspace', hint: 'X', command: { kind: 'removeWorkspace' } },
    { label: 'keys', hint: '?', command: { kind: 'help' } },
    { label: 'theme', hint: 't', command: { kind: 'theme' } },
    { label: 'settings', hint: 's', command: { kind: 'settings' } },
    { label: 'quit', hint: 'q', command: { kind: 'quit' } }
  ];
  for (const workspace of state.workspaces) {
    items.push({
      label: `space  ${workspace.reference}`,
      hint: `${workspace.projects.length} project${workspace.projects.length === 1 ? '' : 's'}`,
      command: { kind: 'selectWorkspace', id: workspace.id }
    });
    for (const project of workspace.projects) {
      items.push({
        label: `project  ${project.name} · ${workspace.reference}`,
        hint: project.branch,
        command: { kind: 'selectProject', workspaceId: workspace.id, project: project.name }
      });
    }
  }
  return items;
}

export function visiblePalette(state: TuiState, items: PaletteItem[]): number[] {
  const query = state.overlays.find((overlay) => overlay.kind === 'palette');
  if (!query || query.kind !== 'palette' || !query.value.trim()) return items.map((_, index) => index);
  return items
    .map((item, index) => ({ index, score: fuzzyMatch(query.value, item.label) }))
    .filter((entry): entry is { index: number; score: number } => entry.score !== null)
    .sort((left, right) => right.score - left.score || left.index - right.index)
    .map((entry) => entry.index);
}

function fuzzyMatch(query: string, candidate: string): number | null {
  const needle = query.trim().toLowerCase();
  if (!needle) return 0;
  const haystack = candidate.toLowerCase();
  let score = 0;
  let from = 0;
  let streak = 0;
  for (const char of needle) {
    const found = haystack.indexOf(char, from);
    if (found < 0) return null;
    streak = found === from ? streak + 1 : 0;
    score += streak * 4 - found;
    from = found + 1;
  }
  return score;
}

export function contextItems(state: TuiState, project?: string): { title: string; items: ContextItem[] } {
  const workspace = selectedWorkspace(state);
  if (!workspace) return { title: 'grazing', items: [] };
  if (project) {
    return {
      title: `${workspace.reference} · ${project}`,
      items: [
        { label: 'open overview', hint: '↵', command: { kind: 'selectProject', workspaceId: workspace.id, project } },
        { label: 'diff this project', hint: 'd', command: { kind: 'changes', project } },
        { label: 'run in this project', hint: 'x', command: { kind: 'runIn', project } },
        { label: 'copy project path', hint: 'y', command: { kind: 'copyProjectPath', project } },
        { label: 'open project path', hint: 'o', command: { kind: 'openProjectPath', project } },
        { label: 'remove project', hint: 'X', command: { kind: 'removeProject', project } },
        { label: 'add project', hint: 'a', command: { kind: 'addProject' } }
      ]
    };
  }
  return {
    title: workspace.reference,
    items: [
      { label: 'overview', hint: '1', command: { kind: 'overview' } },
      { label: 'changes', hint: 'd', command: { kind: 'changes' } },
      { label: 'activity', hint: '3', command: { kind: 'activity' } },
      { label: 'run command', hint: 'x', command: { kind: 'runAll' } },
      { label: 'add project', hint: 'a', command: { kind: 'addProject' } },
      { label: 'attach to agent tool', hint: '', command: { kind: 'agentTools' } },
      { label: 'copy path', hint: 'y', command: { kind: 'copyWorkspacePath' } },
      { label: 'open path', hint: 'o', command: { kind: 'openWorkspacePath' } },
      { label: 'remove workspace', hint: 'X', command: { kind: 'removeWorkspace' } },
      { label: 'refresh', hint: 'r', command: { kind: 'refresh' } },
      { label: 'fetch remotes', hint: 'F', command: { kind: 'fetch' } }
    ]
  };
}

export function openChanges(state: TuiState, project?: string): TuiState {
  const workspace = selectedWorkspace(state);
  if (!workspace) return toast(state, 'select a workspace first', 'error');
  if (workspace.projects.length === 0) return toast(state, 'this workspace has no projects', 'error');
  if (project && !workspace.projects.some((entry) => entry.name === project)) {
    return toast(state, `project ${project} is missing`, 'error');
  }
  return {
    ...state,
    view: 'changes',
    focus: 'main',
    overlays: [],
    changes: {
      ...state.changes,
      project,
      selected: state.changes.project === project ? state.changes.selected : 0,
      patchFocus: false
    }
  };
}

export function applyCommand(state: TuiState, command: DemoCommand): TuiState {
  const workspace = selectedWorkspace(state);
  switch (command.kind) {
    case 'newWorkspace': {
      const dir = workspace?.source ?? '~/Code/apps';
      return {
        ...state,
        overlays: [{ kind: 'build', build: emptyBuild('create', dir) }]
      };
    }
    case 'agentTools': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return { ...state, overlays: [agentsOverlay(workspace)] };
    }
    case 'addProject': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      if (state.job) return toast(state, 'a job is already running', 'error');
      const existing = workspace.projects.map((item) => item.name);
      return {
        ...state,
        overlays: [{ kind: 'build', build: emptyBuild('add', workspace.source, workspace.id, existing) }]
      };
    }
    case 'selectWorkspace': {
      const target = state.workspaces.find((entry) => entry.id === command.id);
      if (!target) return toast(state, 'workspace is missing', 'error');
      return {
        ...state,
        selected: target.id,
        project: target.projects[0]?.name ?? null,
        view: 'overview',
        focus: 'main',
        overlays: [],
        changes: { ...state.changes, project: undefined, selected: 0, collapsed: [], patchFocus: false, fullscreen: false }
      };
    }
    case 'selectProject': {
      const target = state.workspaces.find((entry) => entry.id === command.workspaceId);
      if (!target) return toast(state, 'workspace is missing', 'error');
      if (!target.projects.some((entry) => entry.name === command.project)) {
        return toast(state, `project ${command.project} is missing`, 'error');
      }
      return {
        ...state,
        selected: target.id,
        project: command.project,
        view: 'overview',
        focus: 'main',
        overlays: []
      };
    }
    case 'overview':
      return { ...state, view: 'overview', focus: 'main', overlays: [] };
    case 'activity':
      return { ...state, view: 'activity', focus: 'main', overlays: [] };
    case 'changes':
      return openChanges(state, command.project);
    case 'settings':
      return { ...state, filterActive: false, overlays: [{ kind: 'settings', selected: 0 }] };
    case 'fetch':
      return {
        ...state,
        refreshedAt: Date.now(),
        toast: { id: state.seq + 1, text: `fetch remotes · ${workspace?.reference ?? 'workspace'} refreshed`, kind: 'success' },
        seq: state.seq + 1
      };
    case 'runAll': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      if (state.job) return toast(state, 'a job is already running', 'error');
      return {
        ...state,
        overlays: [
          {
            kind: 'input',
            title: 'run command',
            label: 'command',
            hint: 'runs through sh -c or cmd /C in every project',
            detail: [
              `runs in all ${workspace.projects.length} projects: ${workspace.projects.map((item) => item.name).join(', ')}`,
              `workspace: ${workspace.reference}`
            ],
            value: state.lastCommand
          }
        ]
      };
    }
    case 'runIn': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      if (state.job) return toast(state, 'a job is already running', 'error');
      return {
        ...state,
        overlays: [
          {
            kind: 'input',
            title: `run in ${command.project}`,
            label: 'command',
            hint: 'runs through sh -c or cmd /C in this project only',
            detail: [`runs in project: ${command.project}`, `workspace: ${workspace.reference}`],
            value: state.lastCommand,
            project: command.project
          }
        ]
      };
    }
    case 'removeWorkspace': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return { ...state, overlays: [{ kind: 'confirm', confirm: removeWorkspaceConfirm(workspace) }] };
    }
    case 'removeProject': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      if (workspace.projects.length <= 1) {
        return toast(state, 'cannot remove the last project; remove the workspace instead', 'error');
      }
      const item = workspace.projects.find((entry) => entry.name === command.project);
      if (!item) return toast(state, `project ${command.project} is missing`, 'error');
      return { ...state, overlays: [{ kind: 'confirm', confirm: removeProjectConfirm(workspace, item.name) }] };
    }
    case 'copyWorkspacePath': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return {
        ...state,
        pendingCopy: { text: workspace.path, label: 'workspace path' },
        toast: { id: state.seq + 1, text: 'copied workspace path', kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'copyProjectPath': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return {
        ...state,
        pendingCopy: { text: `${workspace.path}/${command.project}`, label: 'project path' },
        toast: { id: state.seq + 1, text: 'copied project path', kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'openWorkspacePath': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return toast(state, `opened ${workspace.path} (simulated)`, 'info');
    }
    case 'openProjectPath': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return toast(state, `opened ${workspace.path}/${command.project} (simulated)`, 'info');
    }
    case 'refresh':
      return {
        ...toast(state, `refreshed ${state.workspaces.length} workspaces`, 'info'),
        refreshedAt: Date.now()
      };
    case 'upgrade': {
      if (state.update.installed) {
        return toast(state, `restart grazing to use v${state.update.installed}`, 'info');
      }
      if (!state.update.available) {
        return toast(state, `grazing v${state.update.current} is up to date`, 'success');
      }
      return { ...state, overlays: [{ kind: 'confirm', confirm: upgradeConfirm(state.update) }] };
    }
    case 'help':
      return { ...state, overlays: [{ kind: 'help' }] };
    case 'theme':
      return {
        ...state,
        overlays: [{ kind: 'theme', selected: themeIndex(state.theme), original: state.theme }]
      };
    case 'palette':
      return { ...state, overlays: [{ kind: 'palette', value: '', selected: 0 }] };
    case 'quit':
      return quitRequest(state);
    default:
      return state;
  }
}

export function quitRequest(state: TuiState): TuiState {
  if (!state.job) return { ...state, ended: true, overlays: [] };
  return { ...state, overlays: [{ kind: 'confirm', confirm: quitConfirm(state.job.spec.title) }] };
}
