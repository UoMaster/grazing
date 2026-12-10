import { emptyBuild, workspaceSummary } from './data';
import type {
  ConfirmState,
  ContextItem,
  DemoCommand,
  PaletteItem,
  TuiState,
  Workspace
} from './types';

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
    { label: 'sync workspace', hint: 's', command: { kind: 'syncWorkspace' } },
    { label: 'continue sync', hint: '', command: { kind: 'syncContinue' } },
    { label: 'abort sync', hint: '', command: { kind: 'syncAbort' } },
    { label: 'run command', hint: 'x', command: { kind: 'runAll' } },
    { label: 'changes', hint: 'd', command: { kind: 'changes' } },
    { label: 'overview', hint: '1', command: { kind: 'overview' } },
    { label: 'activity', hint: '3', command: { kind: 'activity' } },
    { label: 'refresh', hint: 'r', command: { kind: 'refresh' } },
    { label: 'copy workspace path', hint: 'y', command: { kind: 'copyWorkspacePath' } },
    { label: 'open workspace path', hint: 'o', command: { kind: 'openWorkspacePath' } },
    { label: 'remove workspace', hint: 'X', command: { kind: 'removeWorkspace' } },
    { label: 'keys', hint: '?', command: { kind: 'help' } },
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
        { label: 'sync this project', hint: 's', command: { kind: 'syncProject', project } },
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
      { label: 'sync workspace', hint: 's', command: { kind: 'syncWorkspace' } },
      { label: 'run command', hint: 'x', command: { kind: 'runAll' } },
      { label: 'add project', hint: 'a', command: { kind: 'addProject' } },
      { label: 'copy path', hint: 'y', command: { kind: 'copyWorkspacePath' } },
      { label: 'open path', hint: 'o', command: { kind: 'openWorkspacePath' } },
      { label: 'remove workspace', hint: 'X', command: { kind: 'removeWorkspace' } },
      { label: 'refresh', hint: 'r', command: { kind: 'refresh' } }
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
        changes: { ...state.changes, project: undefined, selected: 0, patchFocus: false }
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
    case 'syncWorkspace': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      if (state.job) return toast(state, 'a job is already running', 'error');
      return { ...state, overlays: [{ kind: 'confirm', confirm: syncConfirm(workspace) }] };
    }
    case 'syncProject': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      if (state.job) return toast(state, 'a job is already running', 'error');
      if (!workspace.projects.some((item) => item.name === command.project)) {
        return toast(state, `project ${command.project} is missing`, 'error');
      }
      return {
        ...state,
        project: command.project,
        overlays: [{ kind: 'confirm', confirm: syncConfirm(workspace, command.project) }]
      };
    }
    case 'syncContinue': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      const conflicts = workspace.projects.filter((item) => item.conflicts > 0);
      if (conflicts.length === 0) return toast(state, 'no paused sync in this workspace');
      return {
        ...state,
        view: 'activity',
        focus: 'main',
        overlays: [],
        workspaces: state.workspaces.map((entry) =>
          entry.id === workspace.id
            ? {
                ...entry,
                projects: entry.projects.map((item) =>
                  item.conflicts > 0 ? { ...item, conflicts: 0, behind: 0, dirty: Math.max(0, item.dirty - item.conflicts) } : item
                )
              }
            : entry
        ),
        lines: [
          ...state.lines,
          { text: '$ grazing sync --continue', kind: 'command' },
          { text: `✓ resumed ${conflicts.map((item) => item.name).join(', ')} · rebase complete`, kind: 'success' }
        ],
        toast: { id: state.seq + 1, text: 'rebase resumed and finished', kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'syncAbort': {
      if (!workspace) return toast(state, 'select a workspace first', 'error');
      return { ...state, overlays: [{ kind: 'confirm', confirm: abortConfirm(workspace) }] };
    }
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
            hint: 'runs through sh -c in every project',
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
            hint: 'runs through sh -c in this project only',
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
    case 'help':
      return { ...state, overlays: [{ kind: 'help' }] };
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

export function syncConfirm(workspace: Workspace, project?: string): ConfirmState {
  const lines: ConfirmState['lines'] = [
    { text: workspace.reference, kind: 'text' },
    {
      text: `fetch remotes, then rebase ${project ? `project ${project}` : 'every project'} onto its recorded base`,
      kind: 'muted'
    },
    { text: workspaceSummary(workspace), kind: 'muted' }
  ];
  if (workspace.projects.some((item) => item.dirty > 0)) {
    lines.push({ text: 'dirty projects are blocked unless autostash is on', kind: 'warning' });
  }
  return {
    title: project ? `sync ${project}` : 'sync workspace',
    lines,
    action: { kind: 'sync', workspaceId: workspace.id, project },
    danger: false,
    force: false,
    keep: false,
    autostash: false,
    toggles: false,
    syncToggle: true
  };
}

export function removeProjectConfirm(workspace: Workspace, project: string): ConfirmState {
  const item = workspace.projects.find((entry) => entry.name === project);
  const lines: ConfirmState['lines'] = [
    { text: workspace.reference, kind: 'text' },
    { text: `remove ${project}`, kind: 'warning' },
    { text: `branch ${workspace.branch} is kept unless b is turned off`, kind: 'muted' }
  ];
  if (item && item.dirty > 0) {
    lines.push({ text: `${item.dirty} changes block removal unless force is on`, kind: 'warning' });
  }
  return {
    title: `remove ${project}`,
    lines,
    action: { kind: 'removeProject', workspaceId: workspace.id, project },
    danger: true,
    force: false,
    keep: true,
    autostash: false,
    toggles: true,
    syncToggle: false
  };
}

export function removeWorkspaceConfirm(workspace: Workspace): ConfirmState {
  const dirty = workspace.projects.filter((item) => item.dirty > 0);
  const lines: ConfirmState['lines'] = [
    { text: workspace.reference, kind: 'text' },
    { text: `remove ${workspace.projects.length} project worktrees`, kind: 'warning' },
    { text: `branch ${workspace.branch} is kept unless b is turned off`, kind: 'muted' },
    ...workspace.projects.slice(0, 6).map<ConfirmState['lines'][number]>((item) => ({
      text: `${item.name} · ${item.dirty > 0 ? `${item.dirty} changes` : 'clean'}`,
      kind: item.dirty > 0 ? 'warning' : 'muted'
    }))
  ];
  if (workspace.projects.length > 6) {
    lines.push({ text: `and ${workspace.projects.length - 6} more`, kind: 'muted' });
  }
  if (dirty.length > 0) {
    lines.push({ text: 'dirty worktrees block removal unless force is on', kind: 'warning' });
  }
  return {
    title: 'remove workspace',
    lines,
    action: { kind: 'removeWorkspace', workspaceId: workspace.id },
    danger: true,
    force: false,
    keep: true,
    autostash: false,
    toggles: true,
    syncToggle: false
  };
}

export function abortConfirm(workspace: Workspace): ConfirmState {
  return {
    title: 'abort sync',
    lines: [
      { text: workspace.reference, kind: 'text' },
      { text: 'discard every paused rebase or merge in this workspace', kind: 'warning' }
    ],
    action: { kind: 'syncAbort', workspaceId: workspace.id },
    danger: true,
    force: false,
    keep: false,
    autostash: false,
    toggles: false,
    syncToggle: false
  };
}

export function cancelJobConfirm(title: string): ConfirmState {
  return {
    title: 'stop job',
    lines: [
      { text: title, kind: 'text' },
      { text: 'stop this job and every process it started', kind: 'warning' }
    ],
    action: { kind: 'cancelJob' },
    danger: true,
    force: false,
    keep: false,
    autostash: false,
    toggles: false,
    syncToggle: false
  };
}

export function quitConfirm(title: string): ConfirmState {
  return {
    title: 'quit grazing',
    lines: [
      { text: title, kind: 'text' },
      { text: 'the running job will be stopped when grazing exits', kind: 'warning' }
    ],
    action: { kind: 'quit' },
    danger: true,
    force: false,
    keep: false,
    autostash: false,
    toggles: false,
    syncToggle: false
  };
}
