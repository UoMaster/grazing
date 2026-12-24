import { loopEn } from './loop.en';
export const en = {
  meta: {
    title: 'grazing — one branch, every project, one dashboard',
    description:
      'grazing turns a directory of Git repositories into one workspace, with the same branch checked out in every project. Inspect status, diff across repos, run commands in parallel, and hand the workspace to your tools or agent. AI branch names, one JSON registry, a daemonless CLI, and one local core service for the dashboard. The interactive TUI dashboard is playable in the browser.'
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
    core: 'Core',
    agents: 'Agents',
    quickstart: 'Quickstart',
    version: 'v0.12.0'
  },
  hero: {
    eyebrow: 'Multi-project Git worktree workspaces',
    platform: 'macOS · Linux · Windows',
    lines: ['One branch.', 'Every project.', 'One workspace.'] as [string, string, string],
    ledeBefore: 'grazing turns a directory of Git repositories into ',
    ledeStrong: 'one workspace',
    ledeAfter:
      ', with the same branch checked out in every project. Pick the projects, pick each base branch, and get back to the code.',
    watch: 'Try the dashboard',
    meta: ['Rust binary', 'Interactive TUI', 'Daemonless CLI', 'One JSON registry', 'AI branch names', '--json outputs'],
    chrome: 'grazing — create · ~/Code/apps',
    workspace: 'workspace',
    worktrees: 'worktrees',
    created: 'created ~/.grazing/workspace/apps/checkout',
    copied: 'AGENTS.md copied · 3 worktrees · 1 branch',
    synced: 'registry updated',
    fig: 'FIG. 01',
    figCaption: 'one workspace · three worktrees · one branch'
  },
  stats: {
    branch: 'branch across the stack',
    commands: 'commands, one model',
    registry: 'registry file',
    daemons: 'core service'
  },
  dashboard: {
    label: '00 — The dashboard',
    title: 'Not a screenshot.',
    titleAccent: 'The real dashboard, in your browser.',
    body:
      'The same screen you get from grazing with no arguments, rebuilt as a live DOM. Click it, type the real keys, open menus, create a workspace, run a command. Every action runs against an in-memory registry, so nothing touches your machine.',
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
      agentTools: 'agent tools',
      run: 'run command',
      upgrade: 'upgrade',
      help: 'keys',
      theme: 'theme',
      settings: 'settings',
      palette: 'palette'
    },
    stageHint: 'Click the window, then use the real keys and mouse. Hover to preview buttons, drag across text to select and copy it, and press ? for the full map.',
    themeNote: 'Themes live in ~/.grazing/config.toml. Press t, preview any of the 19 palettes, and Enter writes the choice. Press s for settings: language switches between English and 简体中文 immediately and is saved in ~/.grazing/settings.json; until set it follows the system language. NO_COLOR or TERM=dumb falls back to a monochrome theme.',
    features: [
      {
        tag: '01 · sidebar',
        title: 'Every workspace in reach.',
        body: 'Health dot, change count, a push or sync hint, conflicts, and the intent you described. Unselected rows never claim a clean green state from stale list data; the header shows when the list was refreshed, and F fetches remotes when you want fresh ahead/behind counts. Rows compact to one line on short screens, the sidebar hides itself on narrow terminals and comes back with z, and / filters, h/l folds groups, and every row answers to a click or a right-click.'
      },
      {
        tag: '02 · review',
        title: 'See the change, not a list.',
        body: 'Working tree, staged, or the resolved base. Working mode includes untracked new files (respecting .gitignore) as added files and notes how many staged changes are hidden; staged mode follows the index only. Base mode follows the recorded base branch, its configured upstream when the local base stays behind, or the stored base commit when the branch was rewritten, recreated, or deleted, and exposes the resolved base, merge base and fallback warning. File entries report rename/type/unmerged/untracked status and old paths; special paths stay literal; merge conflicts render combined diffs; patches preserve whitespace, escape invalid UTF-8, and truncate at 2 MiB with structured metadata; project errors stay visible without hiding healthy projects; untracked listings cap at 2000 entries with total/truncation metadata and warnings, and nested repositories appear as unexpanded entries. The header shows when the diff was fetched and refreshes on re-entry, focus, and r. Changes form a collapsible file tree per project with single-child folders compacted into one path, drag the divider to resize it, h/l or space folds directories, Enter focuses the patch while the tree stays visible. The patch shows old and new line numbers, wraps long lines by default like an editor with W to toggle, h/l pans when unwrapped, f goes fullscreen, and w / S / b switches modes.'
      },
      {
        tag: '03 · jobs',
        title: 'Long jobs keep streaming.',
        body: 'create, add, remove, ws rm, and exec become a live log that records the job title plus its key parameters, workspace, and projects for later tracing. The run dialog lists the exact projects it will run in, or all of them. Move around, inspect another workspace, and press e to stop the job after a confirmation.'
      },
      {
        tag: '04 · safety',
        title: 'The sharp edges are guarded.',
        body: 'Removal builds a live plan from the current state before asking: every affected project, worktree path, branch action, uncommitted changes, unpushed commits, and unmerged commits against base. The whole workspace directory and non-Git files are called out. Unpushed or unmerged commits block branch deletion unless you keep branches or turn on the separate force-branch toggle (x); dirty worktrees need f. If the state changes while the dialog is open, confirming revalidates and shows the updated plan. Create and add end with a preview of the workspace path, branch, intent, AGENTS.md source, bases, and worktrees, and preflight conflicts before running.'
      },
      {
        tag: '05 · agent tools',
        title: 'Create the workspace, then hand it off.',
        body: 'A new workspace ends with one more question: where else should it live. Nothing is the default. Pick Orca and the naming step shows the workspace path, the editable project name prefilled from the intent, and whether it will create or reuse an existing Orca project before you confirm. The core runs orca repo add on the workspace path as a folder project and attaches; then it switches to Orca, or opens a focused window when the running Orca cannot activate the workspace. Right-click any workspace to open the same handoff later.'
      },
      {
        tag: '06 · updates',
        title: 'New release? One key.',
        body: 'The core checks GitHub Releases and shows ↑ vX available · u Upgrade in the top bar. Press u, confirm, and the binary is replaced after SHA256 verification; active jobs block the upgrade until they finish.'
      },
      {
        tag: '07 · settings',
        title: 'English or 简体中文, immediately.',
        body: 'Press s or pick settings in the palette. Language is the first global setting, saved by the core in ~/.grazing/settings.json and shared with the CLI (grazing settings --language en|zh-CN|system); choosing a language updates every view, dialog, hint, and toast without restarting. With no stored choice it follows the system language.'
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
    bodyBefore: 'Every workspace command is a pure-argument CLI with a ',
    bodyCode: '--json',
    bodyAfter: ' mode, so the same workflow works for you, your scripts, and your agents. Pick one and watch it work.',
    tablist: 'grazing commands',
    auto: 'auto'
  },
  loop: loopEn,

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
    usage: {
      short: 'See the memory and disk the scaffold really uses.',
      caption:
        'usage counts every running grazing process and walks every workspace once. The dashboard sidebar keeps the same numbers fresh, and --json feeds scripts, budgets, and alerts.',
      runtime: 'runtime',
      memory: 'system memory',
      disk: 'workspace disk',
      processes: 'processes',
      process: 'process',
      workspaces: 'workspaces',
      workspace: 'workspace',
      size: 'size',
      path: 'path',
      rss: 'rss',
      free: 'free',
      summary: '2 processes · 3.62 GB across 6 workspaces'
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
        'A live plan lists changes, unpushed and unmerged commits. Dirty worktrees need --force; unpushed or unmerged branches need --keep-branches or --force-branch; --dry-run previews.',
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
        'A live plan lists every project, worktree path, branch action, changes, unpushed and unmerged commits, plus the whole directory and non-Git files. Dirty worktrees need --force; unpushed or unmerged commits block branch deletion unless you keep branches or pass --force-branch.',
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
    },
    upgrade: {
      short: 'Update grazing to the latest release.',
      caption:
        'The core checks GitHub Releases and shows a notice in the dashboard. grazing upgrade downloads the archive, verifies SHA256SUMS, replaces the binary, and asks you to restart.',
      release: 'latest release',
      version: 'version',
      current: 'current',
      latest: 'latest',
      steps: 'upgrade',
      download: 'download grazing-aarch64-apple-darwin.tar.gz',
      verify: 'verify SHA256SUMS',
      replace: 'replace ~/.local/bin/grazing',
      restart: 'restart grazing to use v0.12.0',
      installed: 'installed ~/.local/bin/grazing',
      done: 'updated v0.11.1 → v0.12.0 · restart grazing'
    }
  },
  features: {
    label: '05 — The details',
    title: 'Small surface.',
    titleAccent: 'Sharp edges handled.',
    body:
      'The CLI stays daemonless. The dashboard shares one local core service, while Git and a single JSON registry remain the source of truth. grazing creates and manages workspaces, runs commands, and reports their state; commits, pushes, pull requests, merges, and syncs stay with git and your tools.',
    registryTag: 'registry',
    registryTitle: 'One source of truth.',
    registryBody:
      'is created on first use, reconciled on every command, and atomically backed up to workspace.json.bak. A missing, corrupt, or truncated primary restores IDs, bases, upstreams, and intents from the backup; only unusable primary and backup fall back to workspace-directory rebuild with a warning.',
    registryMicro: 'auto-repair',
    basesTag: 'bases',
    basesTitle: 'Every project keeps its base.',
    basesBody: 'api from main, web from release, db from origin/main. Each project remembers where its branch came from.',
    scriptingTag: 'scripting',
    scriptingTitle: 'Pure flags. JSON out.',
    scriptingBody: 'Workspace commands support non-interactive flags and --json. No TTY required, no prompts to babysit.',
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
  core: {
    label: 'The core',
    title: 'One core.',
    titleAccent: 'Every client.',
    body:
      'The dashboard is no longer a local app. It is a client of a local core service. The same core will serve the web and desktop clients, so state, jobs, and events stay in one place.',
    clients: ['TUI', 'Web', 'Desktop'],
    coreTitle: 'grazing core',
    coreBody: 'jobs · events · cache · service discovery',
    bridge: 'executes domain commands',
    domainTitle: 'grazing domain',
    domainBody: 'registry · worktrees · status · diff · usage',
    notes: [
      {
        title: 'Jobs survive the window.',
        body: 'Close the dashboard and a create, add, remove, ws rm, or exec job keeps running in the core. Reopen it and reconnect.'
      },
      {
        title: 'The CLI stays daemonless.',
        body: 'One-shot commands still run in-process. The core starts when a client needs it and stops with grazing service stop.'
      },
      {
        title: 'Local by default.',
        body: 'The core binds 127.0.0.1, uses a private token from ~/.grazing/service.json, and rejects cross-site requests.'
      },
      {
        title: 'Integrations belong to the core.',
        body: 'Agent tool handoff is a core capability, not a client script: GET /api/agent-tools lists the platforms, POST /api/agent-tools/preview checks whether a path maps to an existing project, POST /api/agent-tools/attach runs the handoff, and POST /api/agent-tools/open switches to the tool on that workspace. Orca is the first and its CLI is resolved from GRAZING_ORCA, PATH, the macOS app bundle, or the standard Windows install locations; every client only draws the dialog.'
      },
      {
        title: 'Updates come from the core.',
        body: 'The core compares its version with the latest GitHub release and caches the result. GET /api/update returns the snapshot, POST /api/update/check refreshes it, and update.available reaches clients over SSE. The dashboard prompt and grazing upgrade share one path.'
      }
    ],
    commands: [
      { command: 'grazing serve', body: 'Run the core in the foreground.' },
      { command: 'grazing service status', body: 'Show the running core and its port.' },
      { command: 'grazing upgrade', body: 'Download, verify, and replace the binary with the latest release.' },
      { command: 'grazing service stop', body: 'Stop the core and its jobs explicitly.' }
    ],
    layers: 'schema → protocol → domain · core → server · clients',
    release: 'Read the v0.12.0 release notes',
    releaseHref: 'https://github.com/UoMaster/grazing/releases/tag/v0.12.0'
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
      'AGENTS.md is copied into every workspace.',
      'Run grazing --skill to print the official embedded agent skill, then save it in your agent\'s skill directory.'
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
    requires: 'Requires Git and a terminal. macOS, Linux, or Windows.',
    installWith: 'macOS / Linux:',
    installWithWindows: 'Windows:',
    readme: 'Read the README'
  },
  end: {
    label: '08 — Install',
    title1: 'Give every task',
    titleAccent: 'its own pasture.',
    body:
      'One branch across the whole stack. One command to set it up. Describe the work, or type the name yourself. A daemonless CLI, one local core for the dashboard, and no extra state to keep in sync.',
    star: 'Star on GitHub',
    commands: 'See the commands',
    meta: 'Rust binary · macOS, Linux & Windows · one JSON registry · AI branch names · --json outputs'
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
