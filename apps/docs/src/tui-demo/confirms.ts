import type { ConfirmState, UpdateState, Workspace } from './types';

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
    toggles: true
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
    toggles: false
  };
}
