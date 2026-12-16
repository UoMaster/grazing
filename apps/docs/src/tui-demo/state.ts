import { fuzzy, initialLines, initialWorkspaces } from './data';
import type { BuildState, JobSpec, LogLine, Overlay, Pull, TuiState, Workspace } from './types';

export function initialState(): TuiState {
  const workspaces = initialWorkspaces();
  const first = workspaces[0];
  return {
    workspaces,
    update: { current: '0.9.0', latest: '0.10.0', available: true },
    selected: first.id,
    project: first.projects[0]?.name ?? null,
    focus: 'sidebar',
    view: 'overview',
    collapsed: [],
    filter: '',
    filterActive: false,
    sidebar: true,
    overlays: [],
    changes: { mode: 'working', selected: 0, collapsed: [], patchFocus: false, fullscreen: false, wrap: true },
    lines: initialLines(),
    job: null,
    toast: null,
    pendingCopy: null,
    lastCommand: 'cargo test',
    theme: 'grazing',
    history: ['cargo test', 'cargo clippy --all-targets', 'git status --short'],
    ended: false,
    refreshedAt: Date.now(),
    seq: 1
  };
}

export function topOverlay(state: TuiState): Overlay | undefined {
  return state.overlays[state.overlays.length - 1];
}

export function selectedWorkspace(state: TuiState): Workspace | undefined {
  return state.workspaces.find((workspace) => workspace.id === state.selected);
}

export function currentBuild(state: TuiState): BuildState | undefined {
  for (let index = state.overlays.length - 1; index >= 0; index -= 1) {
    const overlay = state.overlays[index];
    if (overlay.kind === 'build') return overlay.build;
  }
  return undefined;
}

export function editingBuild(state: TuiState): { build: BuildState; index: number } | undefined {
  for (let index = state.overlays.length - 1; index >= 0; index -= 1) {
    const overlay = state.overlays[index];
    if (overlay.kind === 'build') return { build: overlay.build, index };
  }
  return undefined;
}

export function updateBuild(state: TuiState, update: (build: BuildState) => BuildState): TuiState {
  const found = editingBuild(state);
  if (!found) return state;
  return {
    ...state,
    overlays: state.overlays.map((overlay, index) =>
      index === found.index && overlay.kind === 'build' ? { ...overlay, build: update(overlay.build) } : overlay
    )
  };
}

export function filteredWorkspaces(state: TuiState): Workspace[] {
  const query = state.filter.trim();
  if (!query) return state.workspaces;
  return state.workspaces.filter((workspace) => {
    const projects = workspace.projects.map((item) => `${item.name} ${item.branch}`).join(' ');
    return fuzzy(query, `${workspace.reference} ${workspace.name} ${workspace.branch} ${workspace.path} ${workspace.source} ${workspace.intent ?? ''} ${projects}`) !== null;
  });
}

export function visibleWorkspaces(state: TuiState): Workspace[] {
  const filtered = filteredWorkspaces(state);
  const groups = new Map<string, Workspace[]>();
  for (const workspace of filtered) {
    const key = workspace.group || '';
    const list = groups.get(key) ?? [];
    list.push(workspace);
    groups.set(key, list);
  }
  const meaningful = [...groups.keys()].filter(Boolean);
  if (meaningful.length <= 1) return filtered;
  const result: Workspace[] = [];
  for (const [key, list] of groups) {
    if (key && state.collapsed.includes(key) && !state.filter.trim()) continue;
    result.push(...list);
  }
  return result;
}

export function sidebarGroups(state: TuiState): { key: string; count: number; workspaces: Workspace[]; collapsed: boolean }[] {
  const filtered = filteredWorkspaces(state);
  const groups = new Map<string, Workspace[]>();
  for (const workspace of filtered) {
    const key = workspace.group || '';
    const list = groups.get(key) ?? [];
    list.push(workspace);
    groups.set(key, list);
  }
  return [...groups.entries()].map(([key, workspaces]) => ({
    key,
    count: workspaces.length,
    workspaces,
    collapsed: !state.filter.trim() && state.collapsed.includes(key)
  }));
}

export function selectedProject(state: TuiState) {
  const workspace = selectedWorkspace(state);
  return workspace?.projects.find((project) => project.name === state.project);
}

export function visibleBuildProjects(build: BuildState): number[] {
  const query = build.filter.trim();
  if (!query) return build.projects.map((_, index) => index);
  return build.projects
    .map((item, index) => ({ index, score: fuzzy(query, `${item.name} ${item.branch}`) }))
    .filter((entry): entry is { index: number; score: number } => entry.score !== null)
    .sort((left, right) => right.score - left.score || left.index - right.index)
    .map((entry) => entry.index);
}

export function toastState(state: TuiState, text: string, kind: 'info' | 'success' | 'error'): TuiState {
  return { ...state, toast: { id: state.seq + 1, text, kind }, seq: state.seq + 1 };
}

export function startJob(state: TuiState, spec: JobSpec): TuiState {
  if (state.job) return toastState(state, 'a job is already running', 'error');
  const line: LogLine = { text: `$ ${spec.command}`, kind: 'command' };
  const lines = [...state.lines, line].slice(-300);
  return {
    ...state,
    overlays: [],
    view: 'activity',
    focus: 'main',
    job: { spec, index: 0, startedAt: Date.now() },
    lines,
    changes: { ...state.changes, patchFocus: false, fullscreen: false },
    filterActive: false
  };
}

export function applyJobEffect(state: TuiState, spec: JobSpec): TuiState {
  const effect = spec.effect;
  if (effect.kind === 'sync') {
    return {
      ...state,
      workspaces: state.workspaces.map((workspace) => {
        if (workspace.id !== effect.workspaceId) return workspace;
        return {
          ...workspace,
          projects: workspace.projects.map((project) => {
            if (effect.project && project.name !== effect.project) return project;
            if (project.conflicts > 0) return project;
            return { ...project, ahead: 0, behind: 0 };
          })
        };
      })
    };
  }
  if (effect.kind === 'create') {
    if (state.workspaces.some((workspace) => workspace.id === effect.workspace.id)) return state;
    return {
      ...state,
      workspaces: [...state.workspaces, effect.workspace],
      selected: effect.workspace.id,
      project: effect.workspace.projects[0]?.name ?? null
    };
  }
  if (effect.kind === 'add') {
    return {
      ...state,
      project: effect.projects[0]?.name ?? state.project,
      workspaces: state.workspaces.map((workspace) => {
        if (workspace.id !== effect.workspaceId) return workspace;
        const existing = new Set(workspace.projects.map((item) => item.name));
        return {
          ...workspace,
          projects: [...workspace.projects, ...effect.projects.filter((item) => !existing.has(item.name))]
        };
      })
    };
  }
  if (effect.kind === 'removeProject') {
    return {
      ...state,
      changes:
        state.changes.project === effect.project
          ? { ...state.changes, project: undefined, selected: 0, patchFocus: false }
          : state.changes,
      workspaces: state.workspaces.map((workspace) => {
        if (workspace.id !== effect.workspaceId) return workspace;
        const projects = workspace.projects.filter((item) => item.name !== effect.project);
        return { ...workspace, projects, pulls: workspace.pulls?.filter((pull) => pull.project !== effect.project) };
      }),
      project:
        state.project === effect.project
          ? state.workspaces.find((workspace) => workspace.id === effect.workspaceId)?.projects.find((item) => item.name !== effect.project)?.name ?? null
          : state.project
    };
  }
  if (effect.kind === 'removeWorkspace') {
    const workspaces = state.workspaces.filter((workspace) => workspace.id !== effect.workspaceId);
    const selected = state.selected === effect.workspaceId ? workspaces[0]?.id ?? null : state.selected;
    const workspace = workspaces.find((entry) => entry.id === selected);
    return {
      ...state,
      workspaces,
      selected,
      project: workspace?.projects[0]?.name ?? null,
      changes: { ...state.changes, project: undefined, selected: 0, collapsed: [], patchFocus: false, fullscreen: false },
      view: 'overview'
    };
  }
  if (effect.kind === 'ship') {
    return {
      ...state,
      workspaces: state.workspaces.map((workspace) => {
        if (workspace.id !== effect.workspaceId) return workspace;
        const changed = workspace.projects.filter(
          (project) => project.dirty > 0 || (project.ahead ?? 0) > 0 || (project.unpushed ?? 0) > 0
        );
        const shipped = changed.length > 0 ? changed : workspace.projects;
        const pulls: Pull[] = shipped.map((project, index) => ({
          project: project.name,
          number: 41 + index,
          url: `https://github.com/acme/${project.name}/pull/${41 + index}`,
          checks: 'passing',
          merge: 'clean',
          ready: true
        }));
        return {
          ...workspace,
          pulls,
          projects: workspace.projects.map((project) => ({
            ...project,
            dirty: 0,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            unpushed: 0
          }))
        };
      })
    };
  }
  if (effect.kind === 'upgrade') {
    return {
      ...state,
      update: { ...state.update, current: effect.version, latest: effect.version, available: false, installed: effect.version }
    };
  }
  if (effect.kind === 'land') {
    return {
      ...state,
      workspaces: state.workspaces.map((workspace) =>
        workspace.id === effect.workspaceId
          ? {
              ...workspace,
              pulls: [],
              projects: workspace.projects.map((project) => ({ ...project, ahead: 0, unpushed: 0 }))
            }
          : workspace
      )
    };
  }
  return state;
}

export function agentsOverlay(workspace: Workspace): Overlay {
  return {
    kind: 'agents',
    workspace: workspace.reference,
    path: workspace.path,
    tools: [],
    selected: 0,
    step: 'tools',
    value: (workspace.intent ?? '').trim() || workspace.branch,
    loading: true,
    attaching: false
  };
}

export function finishJob(state: TuiState): TuiState {
  if (!state.job) return state;
  const spec = state.job.spec;
  const next = applyJobEffect(state, spec);
  const done: TuiState = {
    ...next,
    job: null,
    toast: { id: state.seq + 1, text: spec.result.text, kind: spec.result.kind },
    seq: state.seq + 1
  };
  if (spec.effect.kind !== 'create') return done;
  return { ...done, overlays: [agentsOverlay(spec.effect.workspace)] };
}
