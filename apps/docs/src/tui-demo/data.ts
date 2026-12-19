import type { AgentTool, BuildProject, BuildState, Project, Workspace } from './types';
import { tuiT, tuiTr, type TuiLanguage } from './copy';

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
    exists: existing.includes(name),
    changes: name === 'web' ? 2 : name === 'docs' ? 1 : 0,
    hasCommits: name !== 'worker'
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

export function agentTools(): AgentTool[] {
  return [
    {
      id: 'orca',
      name: 'Orca',
      description: 'Create an Orca project for this workspace',
      available: true
    }
  ];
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

export function workspaceBadge(workspace: Workspace, language: TuiLanguage): string {
  const conflicts = workspace.projects.reduce((sum, item) => sum + (item.present ? item.conflicts : 0), 0);
  const dirty = workspace.projects.reduce((sum, item) => sum + item.dirty, 0);
  const unpushed = workspace.projects.reduce((sum, item) => sum + (item.unpushed ?? 0), 0);
  const behind = workspace.projects.reduce((sum, item) => sum + (item.behind ?? 0), 0);
  if (conflicts > 0) {
    return tuiTr(language, conflicts === 1 ? '1 conflict' : '{count} conflicts', { count: conflicts });
  }
  if (dirty > 0) {
    return tuiTr(language, dirty === 1 ? '1 change' : '{count} changes', { count: dirty });
  }
  if (workspace.projects.some((item) => !item.present)) return tuiT(language, 'Missing');
  if (unpushed > 0) return tuiTr(language, 'Push {count}', { count: unpushed });
  if (behind > 0) return tuiT(language, 'Sync');
  return '';
}

export function workspaceSummary(workspace: Workspace, language: TuiLanguage): string {
  const parts: string[] = [];
  const dirty = workspace.projects.reduce((sum, item) => sum + item.dirty, 0);
  const conflicts = workspace.projects.reduce((sum, item) => sum + item.conflicts, 0);
  const behind = workspace.projects.reduce((sum, item) => sum + (item.behind ?? 0), 0);
  const missing = workspace.projects.filter((item) => !item.present).length;
  if (conflicts > 0) {
    parts.push(tuiTr(language, conflicts === 1 ? '1 conflict' : '{count} conflicts', { count: conflicts }));
  } else if (behind > 0) {
    parts.push(tuiT(language, 'Sync'));
  }
  if (dirty > 0) parts.push(tuiTr(language, '{count} changes', { count: dirty }));
  if (missing > 0) parts.push(tuiTr(language, '{count} missing', { count: missing }));
  return parts.join(' · ') || tuiT(language, 'Clean');
}

export function workspaceSubtitle(workspace: Workspace, language: TuiLanguage): string {
  if (workspace.intent) return workspace.intent;
  return workspace.projects.map((item) => item.name).join(' · ') || tuiT(language, 'No projects');
}

export function projectChangesText(project: Project, language: TuiLanguage): string {
  return project.dirty > 0
    ? tuiTr(
        language,
        '{changes} changes (staged {staged} · unstaged {unstaged} · untracked {untracked})',
        {
          changes: project.dirty,
          staged: project.staged,
          unstaged: project.unstaged,
          untracked: project.untracked
        }
      )
    : tuiT(language, 'Clean');
}

export function projectGitText(project: Project, language: TuiLanguage): string {
  const parts: string[] = [];
  if (project.conflicts) {
    parts.push(
      tuiTr(language, project.conflicts === 1 ? '1 conflict' : '{count} conflicts', {
        count: project.conflicts
      })
    );
  }
  if (project.ahead) parts.push(tuiTr(language, 'Ahead {count}', { count: project.ahead }));
  if (project.behind) parts.push(tuiTr(language, 'Pull {count}', { count: project.behind }));
  if (project.unpushed) parts.push(tuiTr(language, 'Push {count}', { count: project.unpushed }));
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

export function helpSections(language: TuiLanguage) {
  return [
    {
      title: tuiT(language, 'Navigation'),
      items: [
        ['j/k  ↑/↓', tuiT(language, 'Move selection')],
        ['h/l  ←/→', tuiT(language, 'Sidebar / main')],
        ['[ / ]', tuiT(language, 'Previous / next workspace')],
        ['z', tuiT(language, 'Show or hide the sidebar')],
        ['g / G', tuiT(language, 'First / last')],
        ['tab', tuiT(language, 'Next view')],
        ['1 / 2 / 3', tuiT(language, 'Overview / Changes / Activity')],
        ['m', tuiT(language, 'Context menu')],
        ['↵', tuiT(language, 'Open, menu, or patch')],
        ['esc', tuiT(language, 'Back')]
      ]
    },
    {
      title: tuiT(language, 'Mouse'),
      items: [
        [tuiT(language, 'Click'), tuiT(language, 'Open, focus, or run')],
        [tuiT(language, 'Drag'), tuiT(language, 'Select and copy text')]
      ]
    },
    {
      title: tuiT(language, 'Workspaces'),
      items: [
        ['n', tuiT(language, 'New workspace')],
        ['a', tuiT(language, 'Add project')],
        ['x', tuiT(language, 'Run command in every project')],
        ['d / D', tuiT(language, 'Changes · all / project')],
        ['y / o', tuiT(language, 'Copy / open path')],
        ['r', tuiT(language, 'Refresh')],
        ['F', tuiT(language, 'Fetch remotes and refresh status')],
        ['u', tuiT(language, 'Upgrade or check for updates')],
        ['X', tuiT(language, 'Remove workspace from its menu')]
      ]
    },
    {
      title: tuiT(language, 'Changes'),
      items: [
        ['w / S / b', tuiT(language, 'Working / Staged / Base')],
        ['A', tuiT(language, 'Toggle all projects or one')],
        ['enter / space', tuiT(language, 'Open directory or focus patch')],
        ['h / l', tuiT(language, 'Fold tree / pan focused patch')],
        ['W', tuiT(language, 'Wrap or unwrap long lines')],
        ['0', tuiT(language, 'Reset the patch pan')],
        ['f', tuiT(language, 'Fullscreen changes')]
      ]
    },
    {
      title: tuiT(language, 'Git status'),
      items: [
        [tuiT(language, 'Changes'), tuiT(language, 'Files modified in the project')],
        [tuiT(language, 'Ahead'), tuiT(language, 'Commits on top of the local base ref')],
        [tuiT(language, 'Sync'), tuiT(language, 'Yes when the local base ref has commits to bring in')],
        [tuiT(language, 'Pull'), tuiT(language, 'Commits behind the local base ref')],
        [tuiT(language, 'Push'), tuiT(language, 'Commits not pushed to the remote')],
        [tuiT(language, 'Conflict'), tuiT(language, 'Files with merge conflicts')],
        [tuiT(language, 'Local refs'), tuiT(language, 'Ahead/behind use local refs and do not fetch; press F to fetch')]
      ]
    },
    {
      title: tuiT(language, 'Everywhere'),
      items: [
        ['/', tuiT(language, 'Filter workspaces')],
        ['^p  :', tuiT(language, 'Command palette')],
        ['t', tuiT(language, 'Theme')],
        ['s', tuiT(language, 'Settings')],
        ['?', tuiT(language, 'This help')],
        ['q  ^c', tuiT(language, 'Quit')]
      ]
    }
  ];
}

export function relativeUpdated(at: number, language: TuiLanguage): string {
  const seconds = Math.max(0, Math.round((Date.now() - at) / 1000));
  if (seconds < 5) return tuiT(language, 'Just now');
  if (seconds < 60) return tuiTr(language, '{seconds}s ago', { seconds });
  return tuiTr(language, '{minutes}m ago', { minutes: Math.floor(seconds / 60) });
}
