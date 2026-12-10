import type { JobSpec, LogLine, Project, Workspace } from './types';

function scope(workspace: Workspace, project?: string) {
  return project ? workspace.projects.filter((item) => item.name === project) : workspace.projects;
}

export function syncJob(workspace: Workspace, project: string | undefined, autostash: boolean): JobSpec {
  const items = scope(workspace, project);
  const conflicts = items.filter((item) => item.conflicts > 0);
  const lines: LogLine[] = [
    { text: 'fetch origin', kind: 'dim', pause: 420 },
    ...items.map<LogLine>((item) => {
      if (item.conflicts > 0) {
        return {
          text: `${item.name.padEnd(6)} ${item.branch} -> ${item.base}  conflict (${item.conflicts} file)`,
          kind: 'error',
          pause: 320
        };
      }
      if ((item.behind ?? 0) > 0) {
        return {
          text: `${item.name.padEnd(6)} ${item.branch} -> ${item.base}  rebased (${item.behind} commits)`,
          kind: 'output',
          pause: 320
        };
      }
      return {
        text: `${item.name.padEnd(6)} ${item.branch} -> ${item.base}  up to date`,
        kind: 'output',
        pause: 260
      };
    }),
    conflicts.length > 0
      ? {
          text: `! sync paused · ${conflicts.map((item) => item.name).join(', ')} in a rebase`,
          kind: 'stderr',
          pause: 380
        }
      : { text: `✓ sync complete · ${items.length} projects · 1.8s`, kind: 'success', pause: 280 }
  ];
  const command = `grazing sync --workspace ${workspace.name}${project ? ` --project ${project}` : ''}${autostash ? ' --autostash' : ''}`;
  return {
    title: project ? `sync ${project}` : 'sync workspace',
    command,
    lines,
    effect: { kind: 'sync', workspaceId: workspace.id, project },
    result:
      conflicts.length > 0
        ? { kind: 'info', text: `${conflicts[0].name} paused in a rebase · run sync --continue` }
        : { kind: 'success', text: `${workspace.reference} synced · ${items.length} projects` }
  };
}

export function runJob(workspace: Workspace, project: string | undefined, command: string): JobSpec {
  const items = scope(workspace, project);
  const fail = project ? project === 'web' : items.some((item) => item.name === 'web');
  const lines: LogLine[] = [];
  for (const item of items) {
    lines.push({ text: `${item.name}  $ ${command}`, kind: 'command', pause: 180 });
    if (fail && item.name === 'web') {
      lines.push({ text: `${item.name}  assertion failed: passkey challenge must be single-use`, kind: 'error', pause: 370 });
      lines.push({ text: `${item.name}  exit 1   0.8s`, kind: 'stderr', pause: 180 });
    } else {
      lines.push({ text: `${item.name}  ok       ${item.name === 'db' ? '1.1s' : '1.2s'}`, kind: 'output', pause: 260 });
    }
  }
  lines.push({
    text: `${items.length} projects  ·  ${fail ? `${items.length - 1} ok  ·  1 failed` : `${items.length} ok`}`,
    kind: fail ? 'stderr' : 'success',
    pause: 260
  });
  return {
    title: project ? `grazing exec · ${project}` : 'grazing exec · every project',
    command: `grazing exec --changed${project ? ` -p ${project}` : ''} -- ${command}`,
    lines,
    effect: { kind: 'run' },
    result: fail
      ? { kind: 'error', text: `${project ?? 'web'} failed · 1 project needs attention` }
      : { kind: 'success', text: `${items.length} projects passed` }
  };
}

export function removeProjectJob(workspace: Workspace, project: string, force: boolean, keep: boolean): JobSpec {
  const item = workspace.projects.find((entry) => entry.name === project);
  const dirty = item && item.dirty > 0;
  const lines: LogLine[] = [
    { text: 'preflight', kind: 'dim', pause: 240 },
    {
      text: dirty && !force ? `! ${project} has uncommitted changes` : `${project} · worktree ${dirty ? 'dirty · force' : 'clean'}`,
      kind: dirty && !force ? 'error' : 'output',
      pause: 300
    },
    { text: `remove worktree ${workspace.path}/${project}`, kind: 'output', pause: 260 },
    { text: `branch ${workspace.branch} ${keep ? 'kept' : 'deleted'}`, kind: 'dim', pause: 220 },
    { text: `✓ ${project} removed from ${workspace.reference} · registry updated`, kind: 'success', pause: 260 }
  ];
  return {
    title: `remove ${project}`,
    command: `grazing remove --workspace ${workspace.name} --project ${project}${force ? ' --force' : ''}${keep ? '' : ' --delete-branch'} --yes`,
    lines,
    effect: { kind: 'removeProject', workspaceId: workspace.id, project },
    result: { kind: 'success', text: `${project} removed · branch ${keep ? 'kept' : 'deleted'}` }
  };
}

export function removeWorkspaceJob(workspace: Workspace, force: boolean, keep: boolean): JobSpec {
  const lines: LogLine[] = [{ text: 'preflight', kind: 'dim', pause: 240 }];
  for (const item of workspace.projects) {
    lines.push({ text: `remove ${item.name} · ${item.dirty > 0 ? 'dirty' : 'clean'}`, kind: item.dirty > 0 && !force ? 'error' : 'output', pause: 220 });
  }
  lines.push(
    { text: `branches ${keep ? 'kept' : 'deleted'} · ${workspace.projects.length}`, kind: 'dim', pause: 220 },
    { text: `remove ${workspace.path}`, kind: 'output', pause: 240 },
    { text: `✓ workspace removed · ${workspace.projects.length} worktrees · registry updated`, kind: 'success', pause: 280 }
  );
  return {
    title: `remove ${workspace.name}`,
    command: `grazing ws rm ${workspace.reference}${force ? ' --force' : ''}${keep ? '' : ' --delete-branches'} --yes`,
    lines,
    effect: { kind: 'removeWorkspace', workspaceId: workspace.id },
    result: { kind: 'success', text: `${workspace.reference} removed · ${workspace.projects.length} worktrees` }
  };
}

export function createJob(workspace: Workspace, dir: string, bases: Record<string, string>, intent: string): JobSpec {
  const lines: LogLine[] = [
    { text: `scanning ${dir}`, kind: 'dim', pause: 260 },
    ...workspace.projects.map<LogLine>((item) => ({
      text: `${item.name.padEnd(6)} ${bases[item.name] ?? item.base} -> ${workspace.branch}  worktree created`,
      kind: 'output',
      pause: 300
    })),
    { text: 'AGENTS.md copied to the workspace root', kind: 'dim', pause: 240 },
    { text: `✓ ${workspace.path}`, kind: 'success', pause: 220 },
    { text: `✓ registry updated · ${workspace.projects.length} worktrees · 1 branch`, kind: 'success', pause: 300 }
  ];
  return {
    title: `create ${workspace.name}`,
    command: `grazing create ${workspace.name} --dir ${dir} --project ${workspace.projects.map((item) => item.name).join(' --project ')}${intent ? ` --describe "${intent}"` : ''}`,
    lines,
    effect: { kind: 'create', workspace },
    result: { kind: 'success', text: `${workspace.reference} created · path copied` }
  };
}

export function addJob(workspace: Workspace, projects: Project[], bases: Record<string, string>): JobSpec {
  const lines: LogLine[] = [
    { text: `workspace ${workspace.reference}`, kind: 'dim', pause: 220 },
    ...projects.map<LogLine>((item) => ({
      text: `${item.name.padEnd(6)} ${bases[item.name] ?? item.base} -> ${workspace.branch}  worktree created`,
      kind: 'output',
      pause: 300
    })),
    { text: `✓ ${projects.length} project${projects.length === 1 ? '' : 's'} added · registry updated`, kind: 'success', pause: 280 }
  ];
  return {
    title: `add ${projects.map((item) => item.name).join(' ')}`,
    command: `grazing add --workspace ${workspace.reference} ${projects.map((item) => `--project ${item.name}`).join(' ')}`,
    lines,
    effect: { kind: 'add', workspaceId: workspace.id, projects },
    result: { kind: 'success', text: `${projects.map((item) => item.name).join(', ')} added to ${workspace.reference}` }
  };
}
