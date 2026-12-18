import type { ConfirmState, UpdateState, Workspace } from './types';

export function removalBlockers(workspace: Workspace, project: string | undefined, force: boolean, keep: boolean, forceBranch: boolean): string[] {
  const blockers: string[] = [];
  const items = project ? workspace.projects.filter((item) => item.name === project) : workspace.projects;
  for (const item of items) {
    if (item.present && item.dirty > 0 && !force) {
      blockers.push(`${item.name} has ${item.dirty} uncommitted change${item.dirty === 1 ? '' : 's'}; enable f to force removal`);
    }
    if (keep) continue;
    if ((item.unpushed ?? 0) > 0 && !forceBranch) {
      blockers.push(`${item.name} has ${item.unpushed} unpushed commit${item.unpushed === 1 ? '' : 's'} on branch ${workspace.branch}; keep branches or enable x`);
    }
    if ((item.ahead ?? 0) > 0 && !forceBranch) {
      blockers.push(`${item.name} has ${item.ahead} commit${item.ahead === 1 ? '' : 's'} not merged into base ${item.base}; keep branches or enable x`);
    }
  }
  return blockers;
}

export function removeProjectConfirm(workspace: Workspace, project: string): ConfirmState {
  const item = workspace.projects.find((entry) => entry.name === project);
  const lines: ConfirmState['lines'] = [
    { text: `workspace ${workspace.reference}`, kind: 'text' },
    { text: `path: ${workspace.path}`, kind: 'muted' },
    { text: 'removes the project worktree, including non-Git files in it', kind: 'warning' },
    { text: 'branches are kept in their source projects unless b is turned off', kind: 'muted' }
  ];
  if (item) {
    lines.push(
      { text: `${item.name} · branch ${workspace.branch}`, kind: 'text' },
      { text: `  ${workspace.path}/${item.name}`, kind: 'muted' },
      {
        text: `  changes ${item.dirty} · unpushed ${item.unpushed ?? 0} · unmerged ${item.ahead ?? 0} (base ${item.base})`,
        kind: 'muted'
      }
    );
  }
  return {
    title: `remove ${project}`,
    lines,
    action: { kind: 'removeProject', workspaceId: workspace.id, project },
    danger: true,
    force: false,
    keep: true,
    forceBranch: false,
    toggles: true
  };
}

export function removeWorkspaceConfirm(workspace: Workspace): ConfirmState {
  const lines: ConfirmState['lines'] = [
    { text: `workspace ${workspace.reference}`, kind: 'text' },
    { text: `path: ${workspace.path}`, kind: 'muted' },
    { text: 'deletes the entire workspace directory, including non-Git files (AGENTS.md, ignored files)', kind: 'warning' },
    { text: 'branches are kept in their source projects unless b is turned off', kind: 'muted' }
  ];
  for (const item of workspace.projects) {
    lines.push(
      { text: `${item.name} · branch ${workspace.branch}`, kind: 'text' },
      { text: `  ${workspace.path}/${item.name}`, kind: 'muted' },
      {
        text: `  keep · changes ${item.dirty} · unpushed ${item.unpushed ?? 0} · unmerged ${item.ahead ?? 0} (base ${item.base})`,
        kind: 'muted'
      }
    );
  }
  return {
    title: 'remove workspace',
    lines,
    action: { kind: 'removeWorkspace', workspaceId: workspace.id },
    danger: true,
    force: false,
    keep: true,
    forceBranch: false,
    toggles: true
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
    forceBranch: false,
    toggles: false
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
    forceBranch: false,
    toggles: false
  };
}

export function upgradeConfirm(update: UpdateState): ConfirmState {
  return {
    title: 'upgrade grazing',
    lines: [
      { text: `v${update.current} -> v${update.latest}`, kind: 'text' },
      { text: 'download from GitHub Releases and verify the checksum', kind: 'muted' },
      { text: 'running core jobs must finish before upgrading', kind: 'warning' }
    ],
    action: { kind: 'upgrade', version: update.latest },
    danger: false,
    force: false,
    keep: false,
    forceBranch: false,
    toggles: false
  };
}
