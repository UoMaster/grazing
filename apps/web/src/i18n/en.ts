export const en = {
  meta: {
    title: 'grazing — one branch, every project, one dashboard',
    description:
      'grazing turns a directory of Git repositories into one workspace, with the same branch checked out in every project. Inspect status, diff across repos, run commands in parallel, and sync every branch with its base. AI branch names, one JSON registry, no daemon. The interactive TUI dashboard is playable in the browser.'
  },
  common: {
    skip: 'Skip to content',
    openMenu: 'Open menu',
    closeMenu: 'Close menu',
    copy: 'copy',
    copied: 'copied',
    replay: 'replay',
    install: 'Install',
    github: 'GitHub',
    readme: 'README',
    language: 'Language',
    ground: 'Color ground',
    previous: 'Previous command',
    next: 'Next command',
    autoplayOn: 'Pause autoplay',
    autoplayOff: 'Start autoplay',
    backTop: 'Back to top'
  },
  nav: {
    dashboard: 'Dashboard',
    commands: 'Commands',
    loop: 'Daily loop',
    naming: 'AI naming',
    details: 'Details',
    agents: 'Agents',
    quickstart: 'Quickstart',
    version: 'v0.3.0'
  },
  hero: {
    eyebrow: 'Multi-project Git worktree workspaces',
    platform: 'macOS · Linux',
    lines: ['One branch.', 'Every project.', 'One workspace.'] as [string, string, string],
    ledeBefore: 'grazing turns a directory of Git repositories into ',
    ledeStrong: 'one workspace',
    ledeAfter:
      ', with the same branch checked out in every project. Pick the projects, pick each base branch, and get back to the code.',
    watch: 'Try the dashboard',
    meta: ['Rust binary', 'Interactive TUI', 'No daemon', 'One JSON registry', 'AI branch names', '--json everywhere'],
    chrome: 'grazing — create · ~/Code/apps',
    workspace: 'workspace',
    worktrees: 'worktrees',
    created: 'created ~/.grazing/workspace/apps/checkout',
    copied: 'AGENTS.md copied · 3 worktrees · 1 branch',
    synced: 'registry synced',
    fig: 'FIG. 01',
    figCaption: 'one workspace · three worktrees · one branch'
  },
  stats: {
    branch: 'branch across the stack',
    commands: 'commands, one model',
    registry: 'registry file',
    daemons: 'daemons running'
  },
  dashboard: {
    label: '00 — The dashboard',
    title: 'Not a screenshot.',
    titleAccent: 'The real dashboard, in your browser.',
    body:
      'The same screen you get from grazing with no arguments, rebuilt as a live DOM. Click it, type the real keys, open menus, create a workspace, run a sync. Every action runs against an in-memory registry, so nothing touches your machine.',
    badges: ['keyboard-first', 'mouse ready', 'in-memory'],
    chrome: {
      expand: 'expand',
      close: 'close',
      reset: 'reset',
      focus: 'keyboard active',
      idle: 'click to control'
    },
    tryLabel: 'Try it',
    try: {
      newWorkspace: 'new workspace',
      sync: 'sync',
      run: 'run command',
      help: 'keys',
      palette: 'palette'
    },
    stageHint: 'Click the window, then use the real keys. Press ? for the full map.',
    features: [
      {
        tag: '01 · sidebar',
        title: 'Every workspace in reach.',
        body: 'Health dot, dirty count, ahead/behind, conflicts, and the intent you described. Type / to filter, h/l folds groups, and every row answers to a click or a right-click.'
      },
      {
        tag: '02 · review',
        title: 'See the change, not a list.',
        body: 'Working tree, staged, or everything since the recorded base. Files group by project, the patch stays one key away, and w / S / b switches modes.'
      },
      {
        tag: '03 · jobs',
        title: 'Long jobs keep streaming.',
        body: 'create, add, remove, sync, and exec become a live log. Move around, inspect another workspace, and press e to stop the job after a confirmation.'
      },
      {
        tag: '04 · safety',
        title: 'The sharp edges are guarded.',
        body: 'Dirty worktrees, branch deletion, autostash, and quitting with a running job all ask first. f / b / a toggle the options before you confirm.'
      }
    ],
    noteBefore: 'Everything runs in memory. ',
    noteStrong: 'Nothing is written, cloned, or executed.',
    noteAfter:
      ' The real dashboard maps every action to the same CLI flags; bare grazing without a TTY prints help and exits 2.',
    commands: 'See the CLI commands'
  },
  problem: {
    label: '01 — The problem',
    titleBefore: "A feature branch shouldn't be ",
    titleAccent: 'a multi-repo ritual.',
    body:
      'Your work spans the API, the web app, and the database. Git only knows about one repository at a time. So you repeat the same steps for every project, remember a different base branch for each, and hope you did not leave a stash behind.',
    byHand: 'By hand',
    projects: '3 projects',
    steps: 'steps',
    missed: 'one missed base branch, one more stash',
    checks: ['worktrees, one branch', 'base branches recorded', 'AGENTS.md copied to the workspace'],
    oneCommand: 'one command, one workspace',
    stepsByHand: 'steps by hand',
    commandWith: 'command with grazing'
  },
  commands: {
    label: '02 — The commands',
    title: 'The commands.',
    titleAccent: 'One mental model.',
    bodyBefore: 'Every command is a pure-argument CLI with a ',
    bodyCode: '--json',
    bodyAfter: ' mode, so the same workflow works for you, your scripts, and your agents. Pick one and watch it work.',
    tablist: 'grazing commands',
    auto: 'auto'
  },
  loop: {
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
    foot: 'Create builds the workspace. Status, diff, exec, sync, and path keep it useful every day.'
  },
  naming: {
    label: '04 — AI branch names',
    title1: 'Describe the work.',
    titleAccent: 'Pick the name.',
    body:
      'grazing asks what the branch is for, then asks DeepSeek for three valid names. Choose one, regenerate, or press Tab and type your own. Configure the model once; thinking is disabled so the names come back fast.',
    defaultTag: 'default',
    defaultBody: 'Describe the work in any language. Pick from three names.',
    tabTag: 'tab',
    tabBody: 'Already know the name? Switch to manual and type it.',
    scriptTag: 'scripts',
    scriptBody: 'Use --describe "..." --pick 2 when no one is at the keyboard.',
    wsTag: 'ws',
    wsBody: 'The description is saved with the workspace. Run grazing ws show to read it later.',
    setupLabel: 'one-time setup',
    setupPath: '~/.grazing/model.config.json',
    setupNote: '0600 · key stays on this machine',
    terminalTitle: 'grazing — branch names',
    descPrompt: 'What are you working on?',
    descValue: 'add passkey login',
    loading: 'asking deepseek-flash for 3 branch names...',
    selected: 'selected',
    successLabel: 'Branch name',
    success: 'add-passkey-auth',
    foot: '↑↓ select · enter confirm · tab type a name · r regenerate',
    thinking: 'thinking disabled'
  },
  scenes: {
    doctor: {
      short: 'See what is ready before you build on it.',
      caption:
        'Scan a directory before you commit to it. doctor ignores non-repos and shows which projects are clean, dirty, or still waiting for their first commit.',
      scanning: 'scanning directory',
      branch: 'branch',
      git: 'git',
      clean: 'clean',
      changes: '2 changes',
      noCommits: 'no commits',
      projects: 'Git projects',
      needsCommit: '1 needs a commit'
    },
    create: {
      short: 'One workspace, one branch, every project.',
      caption:
        'Pick the projects and each base branch. Every selected project gets a worktree on the same new branch, AGENTS.md comes along, and the workspace path is copied for your next cd.',
      source: 'source',
      workspace: 'workspace',
      copied: 'copied',
      from: 'from',
      foot: '3 worktrees · 1 branch · registry updated'
    },
    model: {
      short: 'Connect DeepSeek once, then name branches by describing the work.',
      caption:
        'model login verifies the key, reads the available DeepSeek models, and stores the choice in ~/.grazing/model.config.json. Branch generation keeps thinking disabled.',
      provider: 'provider',
      key: 'api key',
      model: 'model',
      config: 'config',
      secured: '0600',
      ready: 'logged in',
      thinking: 'thinking disabled',
      fast: 'fast, recommended',
      deepseek: 'DeepSeek',
      flash: 'deepseek-flash',
      keyMask: '••••••••••••••••',
      note: 'key stays on this machine'
    },
    add: {
      short: 'Bring another project into the workspace.',
      caption:
        'The workspace already exists. add creates a worktree on the same branch for one more project and records its base branch in the registry.',
      workspace: 'workspace',
      available: 'available',
      from: 'from',
      added: '1 project added',
      total: '3 total',
      branch: 'branch checkout',
      foot: 'db added to apps/checkout · registry updated'
    },
    projects: {
      short: 'Every worktree, across every workspace.',
      caption:
        'One query across every workspace. Filter by project name, workspace, dirty worktrees, or missing paths. The table is sorted by project name.',
      all: 'all',
      workspace: 'workspace',
      project: 'project',
      branch: 'branch',
      status: 'status',
      clean: 'clean',
      changes: '2 changes',
      missing: 'missing',
      sorted: 'sorted by project name · all workspaces',
      dirtyOnly: '--dirty keeps only worktrees with changes'
    },
    ws: {
      short: 'List workspaces or inspect one in detail.',
      caption:
        'List every workspace with a stable ID, or show one with its source, AGENTS.md status, project bases, branches, worktree paths, and the intent you described.',
      workspaces: 'workspaces',
      present: 'present',
      missing: 'missing',
      project: 'project',
      projects: 'projects',
      show: 'ws show',
      id: 'id',
      intent: 'intent',
      intentValue: 'add passkey login',
      agents: 'agents',
      projectCol: 'project',
      base: 'base',
      branch: 'branch',
      status: 'status',
      clean: 'clean',
      changes: '2 changes',
      foot: 'registry reconciled · stable IDs · branch and worktree per project'
    },
    remove: {
      short: 'Take one project out without leaving a branch.',
      caption:
        'Dirty worktrees stop the command. --dry-run previews, --keep-branches preserves, --force is explicit, and the last project cannot be removed this way.',
      workspace: 'workspace',
      preflight: 'preflight',
      checks: '3 checks',
      clean: 'worktree clean',
      rowClean: 'clean',
      branch: 'branch not checked out elsewhere',
      last: 'not the last project',
      force: 'dirty worktrees require --force',
      toast: 'removed web from apps/checkout'
    },
    wsrm: {
      short: 'Clear a whole workspace, with a dry run first.',
      caption:
        'Remove the worktrees, branches, directory, and registry entry in one pass. Missing workspaces are cleaned up too; --dry-run shows the plan first.',
      workspace: 'workspace',
      projects: '3 projects',
      dryRun: 'dry run',
      plan: 'plan',
      worktrees: 'worktrees',
      branches: 'branches',
      registry: 'registry entries',
      yes: '--yes',
      keep: '--keep-branches leaves branches behind',
      agents: 'AGENTS.md present',
      clean: 'clean',
      done: 'workspace removed · 3 worktrees · 3 branches'
    }
  },
  features: {
    label: '05 — The details',
    title: 'Small surface.',
    titleAccent: 'Sharp edges handled.',
    body:
      'No daemon, no database, no hidden state. A single JSON registry and Git do the work. The rest is there to make the sharp edges safe.',
    registryTag: 'registry',
    registryTitle: 'One source of truth.',
    registryBody:
      'is created on first use, reconciled on every command, and rebuilt from workspace directories if it is lost.',
    registryMicro: 'auto-repair',
    basesTag: 'bases',
    basesTitle: 'Every project keeps its base.',
    basesBody: 'api from main, web from release, db from origin/main. Each project remembers where its branch came from.',
    scriptingTag: 'scripting',
    scriptingTitle: 'Pure flags. JSON out.',
    scriptingBody: 'Every command supports non-interactive flags and --json. No TTY required, no prompts to babysit.',
    safetyTag: 'safety',
    safetyTitle: 'Deletion that checks first.',
    safetyBody:
      'Dirty worktrees block the command. --dry-run previews, --keep-branches preserves, and --yes is required in scripts.',
    safetyMicro: '3 checks passed',
    safetySub: 'clean · unused branch · not last',
    globalTag: 'global view',
    globalTitle: 'Find the worktree you forgot.',
    globalBody:
      'projects --dirty and --missing cut across every workspace, sorted by project name so the same repo lines up.',
    agentsTag: 'agents',
    agentsTitle: 'One workspace per task.',
    agentsBody:
      'AGENTS.md is copied into each workspace. Parallel agents get isolated worktrees instead of sharing a checkout.',
    agentsEditing: 'editing',
    agentsTesting: 'testing'
  },
  agents: {
    label: '06 — For agents',
    title1: 'Two agents.',
    title2: 'Same repos.',
    titleAccent: 'Zero collisions.',
    body:
      'Give every task its own workspace and every agent gets a clean branch across the whole stack. The worktrees are isolated, the registry knows where everything is, and AGENTS.md comes along for the ride.',
    checks: [
      'One workspace per task, one branch across the stack.',
      "Worktrees are isolated; neither agent touches the other's checkout.",
      'AGENTS.md is copied into every workspace.'
    ],
    workspace: 'workspace',
    editing: 'editing api/src/auth.rs',
    testing: 'running integration tests',
    sameSource: 'same source · isolated worktrees',
    clean: 'clean'
  },
  quickstart: {
    label: '07 — Quickstart',
    title: 'From zero to a workspace',
    titleAccent: 'in one command.',
    body:
      'No setup command, no configuration file to write. The registry appears on first use, and every command can run without a terminal prompt. AI branch names are optional: connect DeepSeek once with grazing model login.',
    steps: [
      {
        title: 'Look around.',
        body: 'See which projects are ready, which are dirty, and which still need a first commit.',
        command: 'grazing doctor --dir ~/Code/apps'
      },
      {
        title: 'Make the workspace.',
        body: 'One branch across every selected project, each from its own base branch. Or describe the work and let DeepSeek name it.',
        command: 'grazing create checkout --dir ~/Code/apps --project api --project web --base web=dev'
      },
      {
        title: 'Find anything later.',
        body: 'Query every worktree across every workspace, then filter down to what needs attention.',
        command: 'grazing projects --dirty'
      }
    ],
    requires: 'Requires Git and a terminal. macOS or Linux.',
    installWith: 'Install with',
    readme: 'Read the README'
  },
  end: {
    label: '08 — Install',
    title1: 'Give every task',
    titleAccent: 'its own pasture.',
    body:
      'One branch across the whole stack. One command to set it up. Describe the work, or type the name yourself. No daemon, no database, no extra state to keep in sync.',
    star: 'Star on GitHub',
    commands: 'See the commands',
    meta: 'Rust binary · macOS & Linux · one JSON registry · AI branch names · --json everywhere'
  },
  footer: {
    registry: 'one registry',
    copyright: '© 2026 grazing'
  },
  units: {
    project: 'project',
    projects: 'projects',
    workspace: 'workspace',
    workspaces: 'workspaces',
    worktree: 'worktree',
    worktrees: 'worktrees',
    branch: 'branch',
    branches: 'branches'
  }
};

export type Dictionary = typeof en;
