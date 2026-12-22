import { lowerFirst, tuiT, tuiTr } from './copy';
import { emptyBuild } from './data';
import { quitConfirm, removeProjectConfirm, removeWorkspaceConfirm, upgradeConfirm } from './confirms';
import { agentsOverlay } from './state';
import { themeIndex } from './themes';
import { applyRuntimeCommand, runtimeActionItems } from './runtime';
import type { ContextItem, DemoCommand, PaletteItem, TuiState, Workspace } from './types';

export function selectedWorkspace(state: TuiState): Workspace | undefined {
  return state.workspaces.find((workspace) => workspace.id === state.selected);
}

export function toast(state: TuiState, text: string, kind: 'info' | 'success' | 'error' = 'info'): TuiState {
  return { ...state, toast: { id: state.seq + 1, text, kind }, seq: state.seq + 1 };
}

export function paletteItems(state: TuiState): PaletteItem[] {
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const tr = (en: string, args: Record<string, string | number>) => tuiTr(language, en, args);
  const items: PaletteItem[] = [
    { label: t('New workspace'), hint: 'n', command: { kind: 'newWorkspace' } },
    { label: t('Add project'), hint: 'a', command: { kind: 'addProject' } },
    { label: t('Attach to agent tool'), hint: '', command: { kind: 'agentTools' } },
    { label: t('Run command'), hint: 'x', command: { kind: 'runAll' } },
    { label: t('Changes'), hint: 'd', command: { kind: 'changes' } },
    { label: t('Overview'), hint: '1', command: { kind: 'overview' } },
    { label: t('Activity'), hint: '3', command: { kind: 'activity' } },
    { label: t('Refresh'), hint: 'r', command: { kind: 'refresh' } },
    { label: t('Fetch remotes'), hint: 'F', command: { kind: 'fetch' } },
    { label: t('Upgrade'), hint: 'u', command: { kind: 'upgrade' } },
    { label: t('Copy workspace path'), hint: 'y', command: { kind: 'copyWorkspacePath' } },
    { label: t('Open workspace path'), hint: 'o', command: { kind: 'openWorkspacePath' } },
    { label: t('Remove workspace'), hint: 'X', command: { kind: 'removeWorkspace' } },
    { label: t('Keys'), hint: '?', command: { kind: 'help' } },
    { label: t('Theme'), hint: 't', command: { kind: 'theme' } },
    { label: t('Settings'), hint: 's', command: { kind: 'settings' } },
    { label: t('Quit'), hint: 'q', command: { kind: 'quit' } }
  ];
  const selected = selectedWorkspace(state);
  for (const item of runtimeActionItems(state, selected)) {
    items.push({ label: item.label, hint: item.hint, command: item.command });
  }
  for (const workspace of state.workspaces) {
    items.push({
      label: tr('Workspace  {reference}', { reference: workspace.reference }),
      hint: workspace.projects.length === 1 ? tr('1 project', { count: 1 }) : tr('{count} projects', { count: workspace.projects.length }),
      command: { kind: 'selectWorkspace', id: workspace.id }
    });
    for (const project of workspace.projects) {
      items.push({
        label: tr('Project  {project} · {workspace}', { project: project.name, workspace: workspace.reference }),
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
  const t = (en: string) => tuiT(state.language, en);
  if (!workspace) return { title: 'grazing', items: [] };
  if (project) {
    return {
      title: `${workspace.reference} · ${project}`,
      items: [
        { label: t('Open overview'), hint: '↵', command: { kind: 'selectProject', workspaceId: workspace.id, project } },
        { label: t('Diff this project'), hint: 'd', command: { kind: 'changes', project } },
        { label: t('Run in this project'), hint: 'x', command: { kind: 'runIn', project } },
        { label: t('Copy project path'), hint: 'y', command: { kind: 'copyProjectPath', project } },
        { label: t('Open project path'), hint: 'o', command: { kind: 'openProjectPath', project } },
        { label: t('Remove project'), hint: 'X', command: { kind: 'removeProject', project } },
        { label: t('Add project'), hint: 'a', command: { kind: 'addProject' } }
      ]
    };
  }
  return {
    title: workspace.reference,
    items: [
      ...runtimeActionItems(state, workspace),
      { label: t('Overview'), hint: '1', command: { kind: 'overview' } },
      { label: t('Changes'), hint: 'd', command: { kind: 'changes' } },
      { label: t('Activity'), hint: '3', command: { kind: 'activity' } },
      { label: t('Run command'), hint: 'x', command: { kind: 'runAll' } },
      { label: t('Add project'), hint: 'a', command: { kind: 'addProject' } },
      { label: t('Attach to agent tool'), hint: '', command: { kind: 'agentTools' } },
      { label: t('Copy path'), hint: 'y', command: { kind: 'copyWorkspacePath' } },
      { label: t('Open path'), hint: 'o', command: { kind: 'openWorkspacePath' } },
      { label: t('Remove workspace'), hint: 'X', command: { kind: 'removeWorkspace' } },
      { label: t('Refresh'), hint: 'r', command: { kind: 'refresh' } },
      { label: t('Fetch remotes'), hint: 'F', command: { kind: 'fetch' } }
    ]
  };
}

export function openChanges(state: TuiState, project?: string): TuiState {
  const workspace = selectedWorkspace(state);
  const t = (en: string) => tuiT(state.language, en);
  const tr = (en: string, args: Record<string, string | number>) => tuiTr(state.language, en, args);
  if (!workspace) return toast(state, t('Select a workspace first'), 'error');
  if (workspace.projects.length === 0) return toast(state, t('This workspace has no projects'), 'error');
  if (project && !workspace.projects.some((entry) => entry.name === project)) {
    return toast(state, tr('Project {project} is missing', { project }), 'error');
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
  const runtimeResult = applyRuntimeCommand(state, command);
  if (runtimeResult) return runtimeResult;
  const workspace = selectedWorkspace(state);
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const tr = (en: string, args: Record<string, string | number>) => tuiTr(language, en, args);
  const copyToast = (label: string) => tr('Copied {label}', { label: lowerFirst(t(label)) });
  switch (command.kind) {
    case 'newWorkspace': {
      const dir = workspace?.source ?? '~/Code/apps';
      return {
        ...state,
        overlays: [{ kind: 'build', build: emptyBuild('create', dir) }]
      };
    }
    case 'agentTools': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      return { ...state, overlays: [agentsOverlay(workspace)] };
    }
    case 'addProject': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      if (state.job) return toast(state, t('A job is already running'), 'error');
      const existing = workspace.projects.map((item) => item.name);
      return {
        ...state,
        overlays: [{ kind: 'build', build: emptyBuild('add', workspace.source, workspace.id, existing) }]
      };
    }
    case 'selectWorkspace': {
      const target = state.workspaces.find((entry) => entry.id === command.id);
      if (!target) return toast(state, t('Workspace is missing'), 'error');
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
      if (!target) return toast(state, t('Workspace is missing'), 'error');
      if (!target.projects.some((entry) => entry.name === command.project)) {
        return toast(state, tr('Project {project} is missing', { project: command.project }), 'error');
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
        toast: { id: state.seq + 1, text: t('Fetch remotes · status refreshed'), kind: 'success' },
        seq: state.seq + 1
      };
    case 'runAll': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      if (state.job) return toast(state, t('A job is already running'), 'error');
      return {
        ...state,
        overlays: [
          {
            kind: 'input',
            title: t('Run in all projects'),
            label: t('Command'),
            hint: t('Runs through sh -c'),
            detail: [
              tr('Runs in all {count} projects: {projects}', {
                count: workspace.projects.length,
                projects: workspace.projects.map((item) => item.name).join(', ')
              }),
              tr('Workspace: {reference}', { reference: workspace.reference })
            ],
            value: state.lastCommand
          }
        ]
      };
    }
    case 'runIn': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      if (state.job) return toast(state, t('A job is already running'), 'error');
      return {
        ...state,
        overlays: [
          {
            kind: 'input',
            title: tr('Run in {project}', { project: command.project }),
            label: t('Command'),
            hint: t('Runs through sh -c'),
            detail: [
              tr('Runs in project: {project}', { project: command.project }),
              tr('Workspace: {reference}', { reference: workspace.reference })
            ],
            value: state.lastCommand,
            project: command.project
          }
        ]
      };
    }
    case 'removeWorkspace': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      return { ...state, overlays: [{ kind: 'confirm', confirm: removeWorkspaceConfirm(workspace, language) }] };
    }
    case 'removeProject': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      if (workspace.projects.length <= 1) {
        return toast(state, t('Cannot remove the last project; remove the workspace instead'), 'error');
      }
      const item = workspace.projects.find((entry) => entry.name === command.project);
      if (!item) return toast(state, tr('Project {project} is missing', { project: command.project }), 'error');
      return {
        ...state,
        overlays: [{ kind: 'confirm', confirm: removeProjectConfirm(workspace, item.name, language) }]
      };
    }
    case 'copyWorkspacePath': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      return {
        ...state,
        pendingCopy: { text: workspace.path, label: t('Workspace path') },
        toast: { id: state.seq + 1, text: copyToast('Workspace path'), kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'copyProjectPath': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      return {
        ...state,
        pendingCopy: { text: `${workspace.path}/${command.project}`, label: t('Project path') },
        toast: { id: state.seq + 1, text: copyToast('Project path'), kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'openWorkspacePath': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      return toast(state, tr('Opened {label}', { label: workspace.path }), 'info');
    }
    case 'openProjectPath': {
      if (!workspace) return toast(state, t('Select a workspace first'), 'error');
      return toast(state, tr('Opened {label}', { label: `${workspace.path}/${command.project}` }), 'info');
    }
    case 'refresh':
      return {
        ...toast(state, tr('Refreshed {count} workspaces', { count: state.workspaces.length }), 'info'),
        refreshedAt: Date.now()
      };
    case 'upgrade': {
      if (state.update.installed) {
        return toast(state, tr('Restart grazing to use v{version}', { version: state.update.installed }), 'info');
      }
      if (!state.update.available) {
        return toast(state, tr('grazing v{latest} is up to date', { latest: state.update.current }), 'success');
      }
      return { ...state, overlays: [{ kind: 'confirm', confirm: upgradeConfirm(state.update, language) }] };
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
  return { ...state, overlays: [{ kind: 'confirm', confirm: quitConfirm(state.job.spec.title, state.language) }] };
}
