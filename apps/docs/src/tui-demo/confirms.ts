import { tuiT, tuiTr, type TuiLanguage } from './copy';
import type { ConfirmState, UpdateState, Workspace } from './types';

export function removalBlockers(
  workspace: Workspace,
  project: string | undefined,
  force: boolean,
  keep: boolean,
  forceBranch: boolean,
  language: TuiLanguage = 'English'
): string[] {
  const blockers: string[] = [];
  const items = project ? workspace.projects.filter((item) => item.name === project) : workspace.projects;
  for (const item of items) {
    if (item.present && item.dirty > 0 && !force) {
      blockers.push(
        tuiTr(language, '{project} has {count} uncommitted change(s); turn on f to force removal', {
          project: item.name,
          count: item.dirty
        })
      );
    }
    if (keep) continue;
    if ((item.unpushed ?? 0) > 0 && !forceBranch) {
      blockers.push(
        tuiTr(language, '{project} has {count} unpushed commit(s) on branch {branch}; keep branches or turn on x', {
          project: item.name,
          count: item.unpushed ?? 0,
          branch: workspace.branch
        })
      );
    }
    if ((item.ahead ?? 0) > 0 && !forceBranch) {
      blockers.push(
        tuiTr(language, '{project} has {count} commit(s) not merged into base {base}; keep branches or turn on x', {
          project: item.name,
          count: item.ahead ?? 0,
          base: item.base
        })
      );
    }
  }
  return blockers;
}

export function removeProjectConfirm(workspace: Workspace, project: string, language: TuiLanguage): ConfirmState {
  const t = (en: string) => tuiT(language, en);
  const item = workspace.projects.find((entry) => entry.name === project);
  const lines: ConfirmState['lines'] = [
    { text: tuiTr(language, 'Workspace {workspace}', { workspace: workspace.reference }), kind: 'text' },
    { text: tuiTr(language, 'Path: {path}', { path: workspace.path }), kind: 'muted' },
    { text: t('Removes the project worktree, including non-Git files in it'), kind: 'warning' },
    { text: t('Branches are kept in their source projects'), kind: 'muted' }
  ];
  if (item) {
    lines.push(
      { text: tuiTr(language, '{project} · branch {branch}', { project: item.name, branch: item.branch }), kind: 'text' },
      { text: `  ${workspace.path}/${item.name}`, kind: 'muted' },
      {
        text: tuiTr(language, '  {action} · changes {changes} · unpushed {unpushed} · unmerged {unmerged} (base {base})', {
          action: tuiTr(language, 'Delete {branch}', { branch: workspace.branch }),
          changes: item.dirty,
          unpushed: item.unpushed ?? 0,
          unmerged: item.ahead ?? 0,
          base: item.base
        }),
        kind: 'muted'
      }
    );
  }
  return {
    title: tuiTr(language, 'Remove {project}', { project }),
    lines,
    action: { kind: 'removeProject', workspaceId: workspace.id, project },
    danger: true,
    force: false,
    keep: true,
    forceBranch: false,
    toggles: true
  };
}

export function removeWorkspaceConfirm(workspace: Workspace, language: TuiLanguage): ConfirmState {
  const t = (en: string) => tuiT(language, en);
  const lines: ConfirmState['lines'] = [
    { text: tuiTr(language, 'Workspace {workspace}', { workspace: workspace.reference }), kind: 'text' },
    { text: tuiTr(language, 'Path: {path}', { path: workspace.path }), kind: 'muted' },
    {
      text: t('Deletes the entire workspace directory, including non-Git files (AGENTS.md, ignored files)'),
      kind: 'warning'
    },
    { text: t('Branches are kept in their source projects'), kind: 'muted' }
  ];
  for (const item of workspace.projects) {
    lines.push(
      { text: tuiTr(language, '{project} · branch {branch}', { project: item.name, branch: item.branch }), kind: 'text' },
      { text: `  ${workspace.path}/${item.name}`, kind: 'muted' },
      {
        text: tuiTr(language, '  {action} · changes {changes} · unpushed {unpushed} · unmerged {unmerged} (base {base})', {
          action: tuiT(language, 'Keep'),
          changes: item.dirty,
          unpushed: item.unpushed ?? 0,
          unmerged: item.ahead ?? 0,
          base: item.base
        }),
        kind: 'muted'
      }
    );
  }
  return {
    title: t('Remove workspace'),
    lines,
    action: { kind: 'removeWorkspace', workspaceId: workspace.id },
    danger: true,
    force: false,
    keep: true,
    forceBranch: false,
    toggles: true
  };
}

export function cancelJobConfirm(title: string, language: TuiLanguage): ConfirmState {
  return {
    title: tuiT(language, 'Stop job'),
    lines: [
      { text: title, kind: 'text' },
      { text: tuiT(language, 'Stop this job and every process it started'), kind: 'warning' }
    ],
    action: { kind: 'cancelJob' },
    danger: true,
    force: false,
    keep: false,
    forceBranch: false,
    toggles: false
  };
}

export function quitConfirm(title: string, language: TuiLanguage): ConfirmState {
  return {
    title: tuiT(language, 'Quit grazing'),
    lines: [
      { text: title, kind: 'text' },
      { text: tuiT(language, 'The job will continue in the background after grazing exits'), kind: 'warning' }
    ],
    action: { kind: 'quit' },
    danger: true,
    force: false,
    keep: false,
    forceBranch: false,
    toggles: false
  };
}

export function upgradeConfirm(update: UpdateState, language: TuiLanguage): ConfirmState {
  return {
    title: tuiT(language, 'Upgrade grazing'),
    lines: [
      { text: `v${update.current} -> v${update.latest}`, kind: 'text' },
      { text: tuiT(language, 'Download from GitHub Releases and verify the checksum'), kind: 'muted' },
      { text: tuiT(language, 'Running core jobs must finish before upgrading'), kind: 'warning' }
    ],
    action: { kind: 'upgrade', version: update.latest },
    danger: false,
    force: false,
    keep: false,
    forceBranch: false,
    toggles: false
  };
}
