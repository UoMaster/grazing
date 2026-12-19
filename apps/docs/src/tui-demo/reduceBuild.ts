import { tuiT, tuiTr } from './copy';
import { branchesFor } from './data';
import { addJob, createJob } from './jobs';
import { editingBuild, startJob, toastState, topOverlay, updateBuild } from './state';
import type { Action, BuildProject, BuildState, Project, TuiState } from './types';

const NAME = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

export function pickerBranches(project: string, value: string): string[] {
  const query = value.trim().toLowerCase();
  const branches = branchesFor(project);
  if (!query) return branches;
  return branches.filter((branch) => branch.toLowerCase().includes(query));
}

function initialBases(build: BuildState): Record<string, string> {
  const bases = { ...build.bases };
  for (const name of build.selected) {
    const item = build.projects.find((entry) => entry.name === name);
    if (item && !bases[name]) bases[name] = item.branch;
  }
  return bases;
}

function selectedProjects(build: BuildState): BuildProject[] {
  return build.projects.filter((item) => build.selected.includes(item.name));
}

function withError(state: TuiState, error: string): TuiState {
  return updateBuild(state, (build) => ({ ...build, error }));
}

function useName(state: TuiState, build: BuildState): TuiState {
  const name = build.manualMode ? build.manual.trim() : build.names[build.nameCursor] ?? build.manual.trim();
  if (!name) return withError(state, tuiT(state.language, 'Type a branch name'));
  if (name.length > 40 || !NAME.test(name)) {
    return withError(state, tuiT(state.language, 'Lowercase letters, digits, and single hyphens · this is also the directory name'));
  }
  return updateBuild(state, (current) => ({
    ...current,
    chosen: name,
    step: 'bases',
    bases: initialBases(current),
    error: undefined
  }));
}

function startBuild(state: TuiState, build: BuildState): TuiState {
  if (state.job) return toastState(state, tuiT(state.language, 'A job is already running'), 'error');
  if (build.selected.length === 0) return withError(state, tuiT(state.language, 'Select at least one project'));
  if (build.mode === 'add') {
    const workspace = state.workspaces.find((entry) => entry.id === build.targetId);
    if (!workspace) return toastState(state, tuiT(state.language, 'Workspace is missing'), 'error');
    const projects = selectedProjects(build).map<Project>((item) => ({
      name: item.name,
      branch: workspace.branch,
      base: build.bases[item.name] ?? item.branch,
      dirty: 0,
      staged: 0,
      unstaged: 0,
      untracked: 0,
      ahead: 0,
      behind: 0,
      unpushed: 0,
      conflicts: 0,
      last: null,
      present: true
    }));
    return startJob({ ...state, overlays: [] }, addJob(workspace, projects, build.bases));
  }
  const name = build.chosen.trim();
  if (!name || !NAME.test(name)) return withError(state, tuiT(state.language, 'Branch name is missing'));
  const group = build.dir.split('/').filter(Boolean).pop() ?? 'apps';
  if (state.workspaces.some((workspace) => workspace.group === group && workspace.name === name)) {
    return withError(state, tuiT(state.language, 'A workspace with this name already exists'));
  }
  if (selectedProjects(build).some((item) => branchesFor(item.name).includes(name))) {
    return withError(state, tuiT(state.language, 'A branch with this name already exists'));
  }
  const selected = selectedProjects(build);
  if (selected.length === 0) return withError(state, tuiT(state.language, 'Select at least one project'));
  const workspace = {
    id: `ws-${state.seq + 1}`,
    group,
    name,
    reference: `${group}/${name}`,
    branch: name,
    intent: build.intent.trim() || undefined,
    source: build.dir,
    path: `~/.grazing/workspace/${group}/${name}`,
    agents: true,
    projects: selected.map<Project>((item) => ({
      name: item.name,
      branch: name,
      base: build.bases[item.name] ?? item.branch,
      dirty: 0,
      staged: 0,
      unstaged: 0,
      untracked: 0,
      ahead: 0,
      behind: 0,
      unpushed: 0,
      conflicts: 0,
      last: null,
      present: true
    }))
  };
  return startJob({ ...state, overlays: [] }, createJob(workspace, build.dir, build.bases, build.intent.trim()));
}

export function chooseBaseState(state: TuiState, project: string, base: string): TuiState {
  const found = editingBuild(state);
  if (!found) return state;
  return {
    ...updateBuild(state, (build) => ({ ...build, bases: { ...build.bases, [project]: base }, error: undefined })),
    overlays: state.overlays.slice(0, -1)
  };
}

export function choosePicker(state: TuiState): TuiState {
  const top = topOverlay(state);
  if (!top || top.kind !== 'picker') return state;
  const branches = pickerBranches(top.project, top.value);
  const base = branches[top.selected] ?? branches[0];
  if (!base) return { ...state, overlays: state.overlays.slice(0, -1) };
  return chooseBaseState(state, top.project, base);
}

export function reduceBuild(state: TuiState, action: Action): TuiState | null {
  const found = editingBuild(state);
  if (!found) return null;
  const build = found.build;
  switch (action.type) {
    case 'buildDir':
      return updateBuild(state, (current) => ({ ...current, dir: action.value, error: undefined }));
    case 'buildScan':
      return updateBuild(state, (current) => ({
        ...current,
        scanning: true,
        projects: [],
        selected: [],
        cursor: 0,
        filter: '',
        bases: {},
        error: undefined
      }));
    case 'buildScanDone':
      return updateBuild(state, (current) => ({
        ...current,
        scanning: false,
        projects: action.projects,
        selected: [],
        cursor: 0,
        filter: '',
        error: undefined
      }));
    case 'buildFilter':
      return updateBuild(state, (current) => ({ ...current, filter: action.value, cursor: 0 }));
    case 'buildMove': {
      const visible = visibleBuild(build);
      if (visible.length === 0) return state;
      const cursor = Math.min(Math.max(build.cursor + action.delta, 0), visible.length - 1);
      return updateBuild(state, (current) => ({ ...current, cursor }));
    }
    case 'buildToggle': {
      const visible = visibleBuild(build);
      const index = visible[build.cursor];
      const item = build.projects[index];
      if (!item || item.exists) return state;
      const selected = build.selected.includes(item.name)
        ? build.selected.filter((name) => name !== item.name)
        : [...build.selected, item.name];
      return updateBuild(state, (current) => ({ ...current, selected, error: undefined }));
    }
    case 'buildToggleAll': {
      const names = visibleBuild(build)
        .map((index) => build.projects[index])
        .filter((item): item is BuildProject => Boolean(item) && !item.exists)
        .map((item) => item.name);
      const all = names.length > 0 && names.every((name) => build.selected.includes(name));
      const selected = all ? build.selected.filter((name) => !names.includes(name)) : [...new Set([...build.selected, ...names])];
      return updateBuild(state, (current) => ({ ...current, selected, error: undefined }));
    }
    case 'buildIntent':
      return updateBuild(state, (current) => ({ ...current, intent: action.value, error: undefined }));
    case 'buildNamesLoading':
      return updateBuild(state, (current) => ({
        ...current,
        step: 'name',
        names: [],
        nameCursor: 0,
        namesLoading: true,
        manualMode: false,
        manual: '',
        error: undefined
      }));
    case 'buildNamesDone':
      return updateBuild(state, (current) => ({
        ...current,
        names: action.names,
        namesLoading: false,
        nameCursor: 0,
        manualMode: action.names.length === 0,
        manual: action.names.length === 0 ? current.manual : ''
      }));
    case 'buildManual':
      return updateBuild(state, (current) => ({ ...current, manual: action.value, error: undefined }));
    case 'buildManualMode':
      return updateBuild(state, (current) => ({
        ...current,
        manualMode: true,
        namesLoading: false,
        manual: action.value ? current.chosen || current.manual : current.manual
      }));
    case 'buildNameMove': {
      if (build.names.length === 0) return state;
      const nameCursor = Math.min(Math.max(build.nameCursor + action.delta, 0), build.names.length - 1);
      return updateBuild(state, (current) => ({ ...current, nameCursor }));
    }
    case 'buildNameUse':
      return useName(state, build);
    case 'buildNext': {
      if (build.step === 'projects') {
        if (build.selected.length === 0) return withError(state, tuiT(state.language, 'Select at least one project'));
        if (build.mode === 'add') {
          return updateBuild(state, (current) => ({ ...current, step: 'bases', bases: initialBases(current), error: undefined }));
        }
        return updateBuild(state, (current) => ({
          ...current,
          step: 'intent',
          names: [],
          namesLoading: false,
          manualMode: false,
          manual: '',
          error: undefined
        }));
      }
      if (build.step === 'intent') {
        if (!build.intent.trim()) return withError(state, tuiT(state.language, 'Describe the change in any language · the model returns three branch names'));
        return updateBuild(state, (current) => ({
          ...current,
          step: 'name',
          names: [],
          namesLoading: true,
          error: undefined
        }));
      }
      if (build.step === 'name') return useName(state, build);
      if (build.step === 'bases') {
        return updateBuild(state, (current) => ({
          ...current,
          step: 'preview',
          bases: initialBases(current),
          error: undefined
        }));
      }
      return startBuild(state, build);
    }
    case 'buildBack': {
      if (build.step === 'projects') return { ...state, overlays: state.overlays.slice(0, -1) };
      if (build.step === 'intent') return updateBuild(state, (current) => ({ ...current, step: 'projects', error: undefined }));
      if (build.step === 'name') return updateBuild(state, (current) => ({ ...current, step: 'intent', namesLoading: false, error: undefined }));
      if (build.step === 'preview') return updateBuild(state, (current) => ({ ...current, step: 'bases', error: undefined }));
      return updateBuild(state, (current) => ({
        ...current,
        step: current.mode === 'create' ? 'name' : 'projects',
        error: undefined
      }));
    }
    case 'baseMove': {
      if (build.selected.length === 0) return state;
      const baseCursor = Math.min(Math.max(build.baseCursor + action.delta, 0), build.selected.length - 1);
      return updateBuild(state, (current) => ({ ...current, baseCursor }));
    }
    case 'pickerOpen': {
      const branches = branchesFor(action.project);
      const current = build.bases[action.project] ?? branches[0];
      const selected = Math.max(0, branches.indexOf(current));
      return {
        ...state,
        overlays: [
          ...state.overlays,
          { kind: 'picker', title: tuiTr(state.language, 'Base · {project}', { project: action.project }), project: action.project, value: '', selected }
        ]
      };
    }
    case 'chooseBase':
      return chooseBaseState(state, action.project, action.base);
    case 'buildCreate':
      return startBuild(state, build);
    default:
      return null;
  }
}

function visibleBuild(build: BuildState): number[] {
  const query = build.filter.trim().toLowerCase();
  if (!query) return build.projects.map((_, index) => index);
  return build.projects
    .map((item, index) => ({ index, hit: `${item.name} ${item.branch}`.toLowerCase().includes(query) }))
    .filter((entry) => entry.hit)
    .map((entry) => entry.index);
}

