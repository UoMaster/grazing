import type { BuildProject, BuildState, Project, Workspace } from './types';

export { initialLines, initialWorkspaces } from './workspaces';
export { diffFiles, patchFor } from './diff';

export const PROJECT_BRANCHES: Record<string, string[]> = {
  api: ['main', 'dev', 'release', 'origin/main', 'origin/dev'],
  web: ['main', 'dev', 'release', 'origin/main'],
  db: ['main', 'release', 'origin/main'],
  worker: ['main', 'dev', 'origin/main'],
  search: ['main', 'dev', 'origin/main'],
  docs: ['main', 'release', 'origin/main'],
  indexer: ['main', 'dev', 'origin/main']
};

export function branchesFor(name: string): string[] {
  return PROJECT_BRANCHES[name] ?? ['main', 'dev', 'origin/main'];
}

export function scanProjects(dir: string, existing: string[]): BuildProject[] {
  const labs = dir.toLowerCase().includes('labs');
  const names = labs ? ['search', 'worker', 'indexer'] : ['api', 'web', 'db', 'worker', 'docs'];
  return names.map((name) => ({
    name,
    branch: name === 'web' ? 'dev' : 'main',
    exists: existing.includes(name)
  }));
}

export function suggestNames(intent: string): string[] {
  const slug = intent
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .split('-')
    .filter(Boolean)
    .slice(0, 3)
    .join('-')
    .slice(0, 26);
  const base = slug || 'feature-work';
  const unique = [base, `${base}-api`, `${base}-ui`].filter((value, index, all) => all.indexOf(value) === index);
  return unique.slice(0, 3);
}

export function fuzzy(query: string, candidate: string): number | null {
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

export function workspaceHealth(workspace: Workspace): 'green' | 'yellow' | 'red' | 'blue' {
  if (workspace.projects.length === 0) return 'yellow';
  if (workspace.projects.some((item) => !item.present || item.error || item.conflicts > 0)) return 'red';
  if (workspace.projects.some((item) => item.dirty > 0)) return 'yellow';
  if (workspace.projects.some((item) => (item.ahead ?? 0) > 0 || (item.unpushed ?? 0) > 0)) return 'blue';
  return 'green';
}

export function workspaceBadge(workspace: Workspace): string {
  const parts: string[] = [];
  const conflicts = workspace.projects.reduce((sum, item) => sum + (item.present ? item.conflicts : 0), 0);
  const dirty = workspace.projects.filter((item) => item.dirty > 0).length;
  const ahead = workspace.projects.reduce((sum, item) => sum + (item.ahead ?? 0), 0);
  const behind = workspace.projects.reduce((sum, item) => sum + (item.behind ?? 0), 0);
  if (conflicts > 0) parts.push(`⚑${conflicts}`);
  else if (dirty > 0) parts.push(`${dirty}Δ`);
  if (ahead > 0) parts.push(`↑${ahead}`);
  if (behind > 0) parts.push(`↓${behind}`);
  if (workspace.projects.some((item) => !item.present)) parts.push('missing');
  return parts.join(' ');
}

export function workspaceSummary(workspace: Workspace): string {
  const parts: string[] = [];
  const dirty = workspace.projects.filter((item) => item.dirty > 0).length;
  const conflicts = workspace.projects.reduce((sum, item) => sum + item.conflicts, 0);
  const ahead = workspace.projects.reduce((sum, item) => sum + (item.ahead ?? 0), 0);
  const behind = workspace.projects.reduce((sum, item) => sum + (item.behind ?? 0), 0);
  const unpushed = workspace.projects.reduce((sum, item) => sum + (item.unpushed ?? 0), 0);
  const missing = workspace.projects.filter((item) => !item.present).length;
  if (dirty > 0) parts.push(`${dirty} dirty`);
  if (conflicts > 0) parts.push(`${conflicts} conflict`);
  if (ahead > 0) parts.push(`↑${ahead}`);
  if (behind > 0) parts.push(`↓${behind}`);
  if (unpushed > 0) parts.push(`${unpushed} unpushed`);
  if (missing > 0) parts.push(`${missing} missing`);
  return parts.join(' · ') || 'clean';
}

export function workspaceSubtitle(workspace: Workspace): string {
  if (workspace.intent) return workspace.intent;
  return workspace.projects.map((item) => item.name).join(' · ') || 'empty workspace';
}

export function projectStatusText(project: Project): string {
  const parts: string[] = [];
  parts.push(project.dirty > 0 ? `${project.dirty} changes` : 'clean');
  if (project.ahead) parts.push(`${project.ahead} ahead`);
  if (project.behind) parts.push(`${project.behind} behind`);
  if (project.unpushed) parts.push(`${project.unpushed} unpushed`);
  if (project.conflicts) parts.push(`${project.conflicts} conflict`);
  return parts.join(' · ');
}

export function emptyBuild(mode: BuildState['mode'], dir: string, targetId?: string, existing: string[] = []): BuildState {
  return {
    mode,
    step: 'projects',
    dir,
    filter: '',
    scanning: true,
    projects: [],
    selected: [],
    cursor: 0,
    intent: '',
    names: [],
    nameCursor: 0,
    namesLoading: false,
    manualMode: false,
    manual: '',
    chosen: '',
    bases: {},
    baseCursor: 0,
    targetId,
    existing
  };
}

export const helpSections = [
  {
    title: 'navigation',
    items: [
      ['j/k  ↑/↓', 'move selection'],
      ['h/l  ←/→', 'sidebar / main'],
      ['g / G', 'first / last'],
      ['tab', 'next view'],
      ['1 / 2 / 3 / 4', 'overview / changes / activity / ship'],
      ['m', 'context menu'],
      ['↵', 'open, menu, or patch'],
      ['esc', 'back']
    ]
  },
  {
    title: 'workspaces',
    items: [
      ['n', 'new workspace'],
      ['a', 'add project'],
      ['s', 'sync workspace'],
      ['S / C / L', 'ship / check / land'],
      ['x', 'run command in every project'],
      ['d / D', 'changes · all / project'],
      ['y / o', 'copy / open path'],
      ['r', 'refresh']
    ]
  },
  {
    title: 'changes',
    items: [
      ['w / S / b', 'working / staged / base'],
      ['A', 'toggle all projects or one'],
      ['↵', 'focus the patch']
    ]
  },
  {
    title: 'everywhere',
    items: [
      ['/', 'filter workspaces'],
      ['^p  :', 'command palette'],
      ['?', 'this help'],
      ['q  ^c', 'quit']
    ]
  }
];

export function relativeUpdated(at: number): string {
  const seconds = Math.max(0, Math.round((Date.now() - at) / 1000));
  if (seconds < 5) return 'just now';
  if (seconds < 60) return `${seconds}s ago`;
  return `${Math.floor(seconds / 60)}m ago`;
}
