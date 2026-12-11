export const loopEn = {
    label: '03 — The daily loop',
    title: 'Create is the start.',
    titleAccent: 'Then run the workspace.',
    body:
      'The workspace is not a one-shot scaffold. See every project at a glance, review changes, run tests, and keep branches current without leaving it.',
    status: {
      tag: 'status',
      title: 'One workspace, one health view.',
      body: 'Branch, base, dirty files, ahead/behind, unpushed commits, conflicts, and the latest commit for every project.',
      command: 'grazing status --fetch',
      points: [
        'Optional fetch; local state stays visible if the network fails.',
        'Conflict, missing worktree, and stale base reporting.',
        'JSON for scripts and agents.'
      ],
      preview: [
        'PROJECT  BASE  DIRTY  AHEAD  BEHIND  UNPUSHED',
        'api      main  clean      3       1         2',
        'web      main      2      1       0         1',
        'db       main  clean      -       -         -'
      ]
    },
    diff: {
      tag: 'diff',
      title: 'Review every repo in one pass.',
      body: 'Working tree, staged changes, or everything since the recorded base, grouped by project.',
      command: 'grazing diff --base -p api',
      points: [
        'Patch, diffstat, or file names.',
        'Per-project filtering.',
        'Tracked changes; status counts untracked files.'
      ],
      preview: [
        '== api  checkout  base main ==',
        'src/auth.ts | 12 ++++++----',
        '1 file changed, 8 insertions(+), 4 deletions(-)'
      ]
    },
    exec: {
      tag: 'exec',
      title: 'One command, every project.',
      body: 'Run tests, lint, installs, or any command across the workspace with bounded parallel jobs.',
      command: 'grazing exec --changed -- cargo test',
      points: [
        'Prefixed streaming output; single-project passthrough.',
        'JSON / JSONL, fail-fast, timeout, shell.',
        'Workspace context in every child process.'
      ],
      preview: [
        'api  ok       1.2s',
        'web  exit 1   0.8s',
        'db   ok       1.1s',
        '3 projects  ·  2 ok  ·  1 failed'
      ]
    },
    sync: {
      tag: 'sync',
      title: 'Keep long-lived branches current.',
      body: 'Fetch and rebase or merge every workspace branch onto its base, with a conflict workflow built in.',
      command: 'grazing sync --dry-run',
      points: [
        'Local bases resolve to their upstream.',
        'Conflicts pause one project; the rest continue.',
        'Resume with sync --continue or abort safely.'
      ],
      preview: [
        'api  main -> origin/main  rebased',
        'web  main -> origin/main  conflict (1 file)',
        'db   main -> origin/main  up to date',
        'web is paused in a rebase → grazing sync --continue'
      ]
    },
    ship: {
      tag: 'ship',
      title: 'One feature, one pull request set.',
      body:
        'Commit, push, open linked pull requests, wait for CI, and merge as one flow across the whole stack.',
      command: 'grazing ship -a -m "feat: passkey" --land --cleanup',
      points: [
        'One linked PR per project, sharing the workspace intent.',
        'checks --wait aggregates CI; land merges what is ready.',
        'PR numbers live in the registry, so reruns are idempotent.'
      ],
      preview: [
        'api  #12  passing  ready',
        'web  #13  passing  ready',
        '2 PRs merged  ·  workspace removed'
      ]
    },
    path: {
      tag: 'path',
      title: 'Compose with the shell.',
      body: 'Print a workspace or project path for cd, editor integrations, and scripts.',
      command: 'cd "$(grazing path -p api)"',
      points: [
        'No shell hook required.',
        'Infers the workspace from the current directory.',
        'JSON output includes the stable ID.'
      ],
      preview: [
        '$ grazing path apps/checkout',
        '~/.grazing/workspace/apps/checkout',
        '$ grazing path -p api',
        '~/.grazing/workspace/apps/checkout/api'
      ]
    },
    automation: {
      tag: 'automation',
      title: 'Machine-readable by default.',
      body: 'The same commands work for humans, scripts, and agents. No TTY, no prompts, no hidden state.',
      command: 'grazing exec --jsonl -- cargo test',
      points: [
        'JSON and JSONL where it matters.',
        'Exit codes distinguish failures and conflicts.',
        'Status, diff, exec, and sync are non-interactive.'
      ],
      preview: [
        '{"project":"api","exit_code":0,"timed_out":false}',
        '{"project":"web","exit_code":1,"timed_out":false}',
        '{"project":"db","exit_code":0,"timed_out":false}'
      ]
    },
    foot: 'Create builds the workspace. Status, diff, exec, sync, ship, and path keep it useful every day.'
};
