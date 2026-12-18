import type { JobSpec, LogLine, Project, Workspace } from './types';

function scope(workspace: Workspace, project?: string) {
  return project ? workspace.projects.filter((item) => item.name === project) : workspace.projects;
}

export function runJob(workspace: Workspace, project: string | undefined, command: string): JobSpec {
  const items = scope(workspace, project);
  const fail = project ? project === 'web' : items.some((item) => item.name === 'web');
  const lines: LogLine[] = [
    {
      text: `workspace ${workspace.reference} · ${project ? `project ${project}` : `all projects (${items.map((item) => item.name).join(', ')})`}`,
      kind: 'dim',
      pause: 160
    }
  ];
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

export function removeProjectJob(workspace: Workspace, project: string, force: boolean, keep: boolean, forceBranch = false): JobSpec {
  const item = workspace.projects.find((entry) => entry.name === project);
  const dirty = item && item.dirty > 0;
  const lines: LogLine[] = [
    { text: `workspace ${workspace.reference} · project ${project}`, kind: 'dim', pause: 200 },
    { text: `path ${workspace.path}/${project}`, kind: 'dim', pause: 200 },
    { text: 'preflight', kind: 'dim', pause: 240 },
    {
      text: dirty && !force ? `! ${project} has uncommitted changes` : `${project} · worktree ${dirty ? 'dirty · force' : 'clean'}`,
      kind: dirty && !force ? 'error' : 'output',
      pause: 300
    },
    { text: `changes ${item?.dirty ?? 0} · unpushed ${item?.unpushed ?? 0} · unmerged ${item?.ahead ?? 0}`, kind: 'dim', pause: 220 },
    { text: `remove worktree ${workspace.path}/${project}`, kind: 'output', pause: 260 },
    { text: `branch ${workspace.branch} ${keep ? 'kept' : forceBranch ? 'deleted · forced' : 'deleted'}`, kind: 'dim', pause: 220 },
    { text: `✓ ${project} removed from ${workspace.reference} · registry updated`, kind: 'success', pause: 260 }
  ];
  const flags = `${keep ? ' --keep-branches' : ''}${force ? ' --force' : ''}${!keep && forceBranch ? ' --force-branch' : ''}`;
  return {
    title: `remove ${project} from ${workspace.reference}`,
    command: `grazing remove --workspace ${workspace.reference} --project ${project}${flags} --yes`,
    lines,
    effect: { kind: 'removeProject', workspaceId: workspace.id, project },
    result: { kind: 'success', text: `${project} removed · branch ${keep ? 'kept' : 'deleted'}` }
  };
}

export function removeWorkspaceJob(workspace: Workspace, force: boolean, keep: boolean, forceBranch = false): JobSpec {
  const lines: LogLine[] = [
    { text: `workspace ${workspace.reference} · path ${workspace.path}`, kind: 'dim', pause: 200 },
    { text: 'preflight', kind: 'dim', pause: 240 }
  ];
  for (const item of workspace.projects) {
    lines.push(
      { text: `${item.name} · branch ${workspace.branch} · ${keep ? 'keep' : 'delete'}`, kind: 'output', pause: 180 },
      { text: `  changes ${item.dirty} · unpushed ${item.unpushed ?? 0} · unmerged ${item.ahead ?? 0} (base ${item.base})`, kind: 'dim', pause: 160 }
    );
  }
  lines.push(
    { text: `branches ${keep ? 'kept' : forceBranch ? 'deleted · forced' : 'deleted'} · ${workspace.projects.length}`, kind: 'dim', pause: 220 },
    { text: `remove ${workspace.path} including non-Git files`, kind: 'output', pause: 240 },
    { text: `✓ workspace removed · ${workspace.projects.length} worktrees · registry updated`, kind: 'success', pause: 280 }
  );
  const flags = `${keep ? ' --keep-branches' : ''}${force ? ' --force' : ''}${!keep && forceBranch ? ' --force-branch' : ''}`;
  return {
    title: `remove ${workspace.reference}`,
    command: `grazing ws rm ${workspace.reference}${flags} --yes`,
    lines,
    effect: { kind: 'removeWorkspace', workspaceId: workspace.id },
    result: { kind: 'success', text: `${workspace.reference} removed · ${workspace.projects.length} worktrees` }
  };
}

export function createJob(workspace: Workspace, dir: string, bases: Record<string, string>, intent: string): JobSpec {
  const lines: LogLine[] = [
    { text: `workspace ${workspace.reference} · path ${workspace.path} · branch ${workspace.branch}`, kind: 'dim', pause: 220 },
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

export function upgradeJob(from: string, version: string): JobSpec {
  const lines: LogLine[] = [
    { text: `updating grazing ${from} -> ${version}`, kind: 'output', pause: 420 },
    { text: 'downloading release archive', kind: 'dim', pause: 360 },
    { text: 'verifying checksum', kind: 'dim', pause: 300 },
    { text: 'installed ~/.local/bin/grazing', kind: 'output', pause: 320 },
    { text: `✓ upgrade complete · restart grazing to use v${version}`, kind: 'success', pause: 280 }
  ];
  return {
    title: `upgrade grazing to v${version}`,
    command: 'grazing upgrade',
    lines,
    effect: { kind: 'upgrade', version },
    result: { kind: 'success', text: `updated to v${version} · restart grazing` }
  };
}
