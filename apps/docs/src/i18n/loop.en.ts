export const loopEn = {
    label: '03 — The daily loop',
    title: 'Create is the start.',
    titleAccent: 'Then run the workspace.',
    body:
      'The workspace is not a one-shot scaffold. See every project at a glance, review changes, run tests, and hand it off without leaving it.',
    status: {
      tag: 'status',
      title: 'One workspace, one health view.',
      body: 'Branch, base, dirty files with staged/unstaged/untracked breakdown, ahead/behind against the local base ref (not fetched), unpushed commits, conflicts, and the latest commit for every project.',
      command: 'grazing status --fetch',
      points: [
        'Optional fetch; local base refs are used unless you pass --fetch.',
        'Conflict, missing worktree, and base comparison errors.',
        'JSON for scripts and agents.'
      ],
      preview: [
        'PROJECT  BASE  DIRTY  STAGED  UNSTAGED  UNTRACKED  AHEAD  BEHIND  UNPUSHED',
        'api      main  clean       0         0          0      3       1         2',
        'web      main      2       1         1          0      1       0         1',
        'db       main  clean       0         0          0      -       -         -'
      ]
    },
    diff: {
      tag: 'diff',
      title: 'Review every repo in one pass.',
      body: 'Working tree, staged changes, or the resolved base, grouped by project. Working mode includes untracked new files and notes hidden staged changes; base mode follows the recorded base, its upstream, or the stored base commit with fallback warnings. File entries expose rename/type/conflict status and old paths, and combined conflict diffs, escaped non-UTF-8 bytes, and structured truncation remain visible; untracked lists cap at 2000 entries with total/truncation notices and nested repositories are shown as unexpanded entries.',
      command: 'grazing diff --base -p api',
      points: [
        'Patch, diffstat, or file names.',
        'Per-project filtering.',
        'Resolved base, merge base, and fallback warnings in JSON.'
      ],
      preview: [
        '== api  checkout  base main ==',
        'src/auth.ts | 12 ++++++----',
        'src/passkey.ts | 9 +++++++++',
        '2 files changed, 17 insertions(+), 4 deletions(-)'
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
        'Status, diff, and exec are non-interactive.'
      ],
      preview: [
        '{"project":"api","exit_code":0,"timed_out":false}',
        '{"project":"web","exit_code":1,"timed_out":false}',
        '{"project":"db","exit_code":0,"timed_out":false}'
      ]
    },
    foot: 'Create builds the workspace. Status, diff, exec, and path keep it useful every day.'
};
