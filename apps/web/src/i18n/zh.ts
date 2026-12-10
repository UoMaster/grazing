import type { Dictionary } from './en';

export const zh: Dictionary = {
  meta: {
    title: 'grazing — 一个分支，所有项目，一块面板',
    description:
      'grazing 把一个包含多个 Git 仓库的目录变成一个工作区，每个项目都检出同一个分支。查看状态、跨仓 diff、并行执行命令、把每个分支同步到基础分支；AI 分支命名，一个 JSON 注册表，无需守护进程。交互式 TUI 面板现在可以直接在浏览器里体验。'
  },
  common: {
    skip: '跳到正文',
    openMenu: '打开菜单',
    closeMenu: '关闭菜单',
    copy: '复制',
    copied: '已复制',
    replay: '重播',
    install: '安装',
    github: 'GitHub',
    readme: 'README',
    language: '语言',
    ground: '配色',
    previous: '上一个命令',
    next: '下一个命令',
    autoplayOn: '暂停自动播放',
    autoplayOff: '开始自动播放',
    backTop: '回到顶部'
  },
  nav: {
    dashboard: '交互面板',
    commands: '命令',
    loop: '日常工作流',
    naming: 'AI 命名',
    details: '细节',
    agents: '智能体',
    quickstart: '快速开始',
    version: 'v0.3.0'
  },
  hero: {
    eyebrow: '多项目 Git Worktree 工作区',
    platform: 'macOS · Linux',
    lines: ['一个分支。', '覆盖所有项目。', '一个工作区。'],
    ledeBefore: 'grazing 把一个包含多个 Git 仓库的目录变成一个',
    ledeStrong: '工作区',
    ledeAfter: '，每个项目都检出同一个分支。选好项目，为每个项目选好基础分支，然后回到代码。',
    watch: '试用交互面板',
    meta: ['Rust 单文件二进制', '交互式 TUI', '无守护进程', '一个 JSON 注册表', 'AI 分支名', '所有命令支持 --json'],
    chrome: 'grazing — create · ~/Code/apps',
    workspace: '工作区',
    worktrees: '个工作树',
    created: '已创建 ~/.grazing/workspace/apps/checkout',
    copied: 'AGENTS.md 已复制 · 3 个工作树 · 1 个分支',
    synced: '注册表已同步',
    fig: '图 01',
    figCaption: '一个工作区 · 三个工作树 · 一个分支'
  },
  stats: {
    branch: '个分支贯穿整个技术栈',
    commands: '条命令，一个模型',
    registry: '个注册表文件',
    daemons: '个守护进程'
  },
  dashboard: {
    label: '00 — 交互面板',
    title: '这不是截图。',
    titleAccent: '浏览器里的真面板。',
    body:
      '直接运行 grazing，终端里看到的就是这块面板。现在我们把它原样搬进了 DOM：可以点、可以按真实快捷键、可以打开菜单、创建工作区、执行同步。所有操作都跑在内存注册表里，不会碰你的机器。',
    badges: ['键盘优先', '支持鼠标', '纯内存'],
    chrome: {
      expand: '全屏',
      close: '退出全屏',
      reset: '重置',
      focus: '键盘已激活',
      idle: '点击以操作'
    },
    tryLabel: '试试看',
    try: {
      newWorkspace: '新建工作区',
      sync: '同步',
      run: '执行命令',
      help: '快捷键',
      palette: '命令面板'
    },
    stageHint: '点击窗口后即可使用真实快捷键，按 ? 查看完整键位。',
    features: [
      {
        tag: '01 · 侧边栏',
        title: '所有工作区，一屏掌握。',
        body: '健康状态点、改动数、领先/落后、冲突，以及你写下的需求。/ 过滤，h/l 折叠分组，每一行都支持点击和右键。'
      },
      {
        tag: '02 · 审查',
        title: '看到改动本身，而不只是文件列表。',
        body: '工作区、暂存区，或相对基础分支的全部改动。文件按项目分组，patch 就在一次按键之外，w / S / b 切换模式。'
      },
      {
        tag: '03 · 任务',
        title: '长任务持续输出。',
        body: 'create、add、remove、sync、exec 都会变成实时日志。你可以继续浏览、查看别的工作区；按 e 并在确认后停止任务。'
      },
      {
        tag: '04 · 安全',
        title: '锋利边缘都有护栏。',
        body: '有改动的工作树、删除分支、autostash，以及任务运行时退出，都会先询问。f / b / a 可以在确认前切换选项。'
      }
    ],
    noteBefore: '所有操作都只发生在内存里。',
    noteStrong: '不会写入、克隆或执行任何东西。',
    noteAfter:
      ' 真实的 TUI 把每个操作映射到同一条 CLI 命令；在没有 TTY 时，裸跑 grazing 会打印帮助并以状态码 2 退出。',
    commands: '查看 CLI 命令'
  },
  problem: {
    label: '01 — 问题',
    titleBefore: '功能分支不该是',
    titleAccent: '多仓库的仪式。',
    body:
      '你的工作横跨 API、Web 应用和数据库，但 Git 一次只知道一个仓库。于是你为每个项目重复同样的步骤，记住每个项目不同的基础分支，还要祈祷自己没有漏掉某个 stash。',
    byHand: '手动操作',
    projects: '3 个项目',
    steps: '步',
    missed: '漏掉一个基础分支，就多一个 stash',
    checks: ['个工作树，一个分支', '个基础分支已记录', 'AGENTS.md 已复制到工作区'],
    oneCommand: '一条命令，一个工作区',
    stepsByHand: '步手动操作',
    commandWith: '条 grazing 命令'
  },
  commands: {
    label: '02 — 命令',
    title: '这些命令。',
    titleAccent: '一个心智模型。',
    bodyBefore: '每条命令都是纯参数 CLI，支持 ',
    bodyCode: '--json',
    bodyAfter: ' 模式，所以同一套流程既适合你，也适合脚本和智能体。选一条命令，看它如何工作。',
    tablist: 'grazing 命令',
    auto: '自动'
  },
  loop: {
    label: '03 — 日常工作流',
    title: '创建只是开始。',
    titleAccent: '之后每天都在用。',
    body:
      '工作区不是一次性脚手架。一眼看清每个项目、审查跨仓库改动、跑测试、让分支保持最新，都不用离开工作区。',
    status: {
      tag: 'status',
      title: '一个工作区，一张体检表。',
      body: '每个项目的分支、基础分支、改动、领先/落后、未推送提交、冲突和最近一次提交。',
      command: 'grazing status --fetch',
      points: [
        '按需 fetch；网络失败也保留本地状态。',
        '冲突、缺失工作树、失效基础分支都会单独报告。',
        'JSON 输出给脚本和智能体。'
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
      title: '一次审查所有仓库。',
      body: '查看工作区改动、暂存区，或相对记录的基础分支的全部改动，按项目分组。',
      command: 'grazing diff --base -p api',
      points: [
        'patch、diffstat 或文件名。',
        '按项目过滤。',
        '只包含 tracked 改动；未跟踪文件由 status 统计。'
      ],
      preview: [
        '== api  checkout  base main ==',
        'src/auth.ts | 12 ++++++----',
        '1 file changed, 8 insertions(+), 4 deletions(-)'
      ]
    },
    exec: {
      tag: 'exec',
      title: '一条命令，跑遍所有项目。',
      body: '在工作区里并行跑测试、lint、安装或任意命令，并发数可控。',
      command: 'grazing exec --changed -- cargo test',
      points: [
        '带项目前缀的流式输出；单项目直接透传。',
        'JSON / JSONL、fail-fast、超时、shell。',
        '每个子进程都有工作区上下文。'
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
      title: '让长期分支保持最新。',
      body: 'fetch 后把每个 workspace 分支 rebase 或 merge 到它的基础分支，内置冲突处理流程。',
      command: 'grazing sync --dry-run',
      points: [
        '本地基础分支自动解析 upstream。',
        '冲突只停住一个项目，其他项目继续。',
        '用 sync --continue 继续，或安全地 --abort。'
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
      title: '和 shell 组合使用。',
      body: '打印工作区或项目路径，用于 cd、编辑器集成和脚本。',
      command: 'cd "$(grazing path -p api)"',
      points: ['不需要 shell hook。', '从当前目录推断工作区。', 'JSON 输出包含稳定 ID。'],
      preview: [
        '$ grazing path apps/checkout',
        '~/.grazing/workspace/apps/checkout',
        '$ grazing path -p api',
        '~/.grazing/workspace/apps/checkout/api'
      ]
    },
    automation: {
      tag: 'automation',
      title: '默认可被机器读取。',
      body: '同一套命令同时服务人类、脚本和智能体。不需要 TTY，没有提示，没有隐藏状态。',
      command: 'grazing exec --jsonl -- cargo test',
      points: [
        '需要时提供 JSON 和 JSONL。',
        '退出码区分失败和冲突。',
        'status、diff、exec、sync 都支持非交互。'
      ],
      preview: [
        '{"project":"api","exit_code":0,"timed_out":false}',
        '{"project":"web","exit_code":1,"timed_out":false}',
        '{"project":"db","exit_code":0,"timed_out":false}'
      ]
    },
    foot: 'create 负责创建工作区；status、diff、exec、sync、path 让它在每一天都好用。'
  },
  naming: {
    label: '04 — AI 分支命名',
    title1: '描述要做的事。',
    titleAccent: '挑一个分支名。',
    body:
      'grazing 会先问这个分支要做什么，再让 DeepSeek 生成三个合法分支名。你可以直接选择、重新生成，或按 Tab 自己输入。模型只需配置一次；生成时关闭思考模式，让名字更快返回。',
    defaultTag: '默认',
    defaultBody: '用中文描述要做的事，从三个名字里挑一个。',
    tabTag: 'Tab',
    tabBody: '已经想好名字？切到手写模式直接输入。',
    scriptTag: '脚本',
    scriptBody: '没人守着终端时，用 --describe "..." --pick 2。',
    wsTag: 'ws',
    wsBody: '需求会随工作区一起保存，之后用 grazing ws show 随时查看。',
    setupLabel: '一次性配置',
    setupPath: '~/.grazing/model.config.json',
    setupNote: '0600 · key 只保存在本机',
    terminalTitle: 'grazing — 分支命名',
    descPrompt: '这个分支要做什么？',
    descValue: '新增 Passkey 登录',
    loading: '正在让 deepseek-flash 生成 3 个分支名...',
    selected: '已选择',
    successLabel: '分支名',
    success: 'add-passkey-auth',
    foot: '↑↓ 选择 · enter 确认 · tab 手写 · r 重新生成',
    thinking: '思考模式已关闭'
  },
  scenes: {
    doctor: {
      short: '在建工作区之前，先看看哪些项目准备好了。',
      caption:
        '先扫描目录，再决定要不要动手。doctor 会忽略非仓库目录，并告诉你哪些项目干净、哪些有改动、哪些还没有第一次提交。',
      scanning: '正在扫描目录',
      branch: '分支',
      git: 'git',
      clean: '干净',
      changes: '2 个改动',
      noCommits: '无提交',
      projects: '个 Git 项目',
      needsCommit: '1 个需要提交'
    },
    create: {
      short: '一个工作区，一个分支，覆盖所有项目。',
      caption:
        '选好项目，再为每个项目选基础分支。每个选中的项目都会在同一个新分支上创建一个工作树，AGENTS.md 也会一起带过去，工作区路径会自动复制，方便直接 cd。',
      source: '源目录',
      workspace: '工作区',
      copied: '已复制',
      from: '基于',
      foot: '3 个工作树 · 1 个分支 · 注册表已更新'
    },
    model: {
      short: '连接一次 DeepSeek，之后描述工作就能得到分支名。',
      caption:
        'model login 会校验 key、读取可用的 DeepSeek 模型，并把选择保存到 ~/.grazing/model.config.json。生成分支名时会关闭思考模式。',
      provider: '提供方',
      key: 'API key',
      model: '模型',
      config: '配置',
      secured: '0600',
      ready: '已登录',
      thinking: '思考模式已关闭',
      fast: '快，推荐',
      deepseek: 'DeepSeek',
      flash: 'deepseek-flash',
      keyMask: '••••••••••••••••',
      note: 'key 只保存在本机'
    },
    add: {
      short: '把另一个项目加入现有工作区。',
      caption:
        '工作区已经存在。add 会为新增项目在同一个分支上创建工作树，并把它的基础分支记进注册表。',
      workspace: '工作区',
      available: '可添加',
      from: '基于',
      added: '已添加 1 个项目',
      total: '共 3 个',
      branch: '分支 checkout',
      foot: 'db 已加入 apps/checkout · 注册表已更新'
    },
    projects: {
      short: '跨所有工作区查看每个工作树。',
      caption:
        '一次查询覆盖所有工作区。可以按项目名、工作区、有改动的工作树或缺失路径筛选，表格按项目名排序。',
      all: '全部',
      workspace: '工作区',
      project: '项目',
      branch: '分支',
      status: '状态',
      clean: '干净',
      changes: '2 个改动',
      missing: '缺失',
      sorted: '按项目名排序 · 所有工作区',
      dirtyOnly: '--dirty 只保留有改动的工作树'
    },
    ws: {
      short: '列出工作区，或查看其中一个的详情。',
      caption:
        '列出每个工作区及其稳定 ID，或查看某个工作区的源目录、AGENTS.md 状态、项目基础分支、分支、工作树路径，以及你描述过的需求。',
      workspaces: '工作区',
      present: '存在',
      missing: '缺失',
      project: '个项目',
      projects: '个项目',
      show: 'ws show',
      id: 'ID',
      intent: '需求',
      intentValue: '新增 Passkey 登录',
      agents: 'AGENTS',
      projectCol: '项目',
      base: '基础分支',
      branch: '分支',
      status: '状态',
      clean: '干净',
      changes: '2 个改动',
      foot: '注册表已校准 · 稳定 ID · 每个项目都有分支和工作树'
    },
    remove: {
      short: '移除一个项目，不留下分支。',
      caption:
        '有改动的工作树会阻止命令执行。--dry-run 预览，--keep-branches 保留分支，--force 需要明确指定，而且不能用这种方式删除最后一个项目。',
      workspace: '工作区',
      preflight: '预检',
      checks: '3 项检查',
      clean: '工作树干净',
      rowClean: '干净',
      branch: '分支未被其他工作树占用',
      last: '不是最后一个项目',
      force: '有改动的工作树需要 --force',
      toast: '已从 apps/checkout 移除 web'
    },
    wsrm: {
      short: '清空整个工作区，先做一次预演。',
      caption:
        '一次删除工作树、分支、目录和注册表条目。缺失的工作区也会被清理；--dry-run 可以先看计划。',
      workspace: '工作区',
      projects: '3 个项目',
      dryRun: '预演',
      plan: '计划',
      worktrees: '工作树',
      branches: '分支',
      registry: '注册表条目',
      yes: '--yes',
      keep: '--keep-branches 会保留分支',
      agents: 'AGENTS.md 存在',
      clean: '干净',
      done: '工作区已删除 · 3 个工作树 · 3 个分支'
    }
  },
  features: {
    label: '05 — 细节',
    title: '表面很小。',
    titleAccent: '锋利边缘都处理好了。',
    body:
      '没有守护进程，没有数据库，没有隐藏状态。一个 JSON 注册表和 Git 完成所有工作，其余部分用来把锋利边缘变安全。',
    registryTag: '注册表',
    registryTitle: '唯一事实来源。',
    registryBody: '在首次使用时创建，每条命令都会校准；如果文件丢失，会从工作区目录重建。',
    registryMicro: '自动修复',
    basesTag: '基础分支',
    basesTitle: '每个项目记住自己的基础。',
    basesBody: 'api 基于 main，web 基于 release，db 基于 origin/main。每个项目都记得自己的分支从哪里来。',
    scriptingTag: '脚本化',
    scriptingTitle: '纯参数，JSON 输出。',
    scriptingBody: '每条命令都支持非交互参数和 --json。不需要 TTY，也没有需要照看的提示。',
    safetyTag: '安全',
    safetyTitle: '删除之前先检查。',
    safetyBody: '有改动的工作树会阻止命令。--dry-run 预览，--keep-branches 保留，脚本中必须显式传 --yes。',
    safetyMicro: '3 项检查通过',
    safetySub: '干净 · 分支未占用 · 不是最后一个',
    globalTag: '全局视图',
    globalTitle: '找到你忘了的工作树。',
    globalBody: 'projects --dirty 和 --missing 跨所有工作区查询，按项目名排序，同一个仓库会对齐在一起。',
    agentsTag: '智能体',
    agentsTitle: '一个任务一个工作区。',
    agentsBody: 'AGENTS.md 会复制到每个工作区。并行的智能体各自拥有隔离的工作树，不再共享同一个 checkout。',
    agentsEditing: '编辑中',
    agentsTesting: '测试中'
  },
  agents: {
    label: '06 — 为智能体而做',
    title1: '两个智能体。',
    title2: '同一批仓库。',
    titleAccent: '零冲突。',
    body:
      '给每个任务一个独立工作区，每个智能体都能拿到贯穿整个技术栈的干净分支。工作树彼此隔离，注册表知道所有东西在哪里，AGENTS.md 也会一起带过去。',
    checks: [
      '一个任务一个工作区，一个分支贯穿整个技术栈。',
      '工作树彼此隔离，两个智能体不会碰对方的 checkout。',
      'AGENTS.md 会复制到每个工作区。'
    ],
    workspace: '工作区',
    editing: '正在编辑 api/src/auth.rs',
    testing: '正在运行集成测试',
    sameSource: '同一源目录 · 隔离的工作树',
    clean: '干净'
  },
  quickstart: {
    label: '07 — 快速开始',
    title: '从零到一个工作区，',
    titleAccent: '只需要一条命令。',
    body:
      '没有初始化命令，没有要手写的配置文件。注册表在首次使用时出现，每条命令都可以在没有终端提示的情况下运行。AI 分支名是可选的：运行一次 grazing model login 连接 DeepSeek。',
    steps: [
      {
        title: '先看看。',
        body: '查看哪些项目准备好了、哪些有改动、哪些还需要第一次提交。',
        command: 'grazing doctor --dir ~/Code/apps'
      },
      {
        title: '创建工作区。',
        body: '一个分支覆盖所有选中的项目，每个项目基于自己的基础分支。也可以描述要做的事，让 DeepSeek 来命名。',
        command: 'grazing create checkout --dir ~/Code/apps --project api --project web --base web=dev'
      },
      {
        title: '以后随时查找。',
        body: '查询所有工作区里的每个工作树，再筛选出需要关注的部分。',
        command: 'grazing projects --dirty'
      }
    ],
    requires: '需要 Git 和终端，支持 macOS 与 Linux。',
    installWith: '安装：',
    readme: '阅读 README'
  },
  end: {
    label: '08 — 安装',
    title1: '给每个任务',
    titleAccent: '一片自己的牧场。',
    body:
      '一个分支贯穿整个技术栈。一条命令完成设置。描述要做的事，或者自己输入名字。没有守护进程，没有数据库，没有额外状态需要同步。',
    star: '在 GitHub 上加星',
    commands: '查看命令',
    meta: 'Rust 二进制 · macOS 与 Linux · 一个 JSON 注册表 · AI 分支名 · 所有命令支持 --json'
  },
  footer: {
    registry: '一个注册表',
    copyright: '© 2026 grazing'
  },
  units: {
    project: '个项目',
    projects: '个项目',
    workspace: '个工作区',
    workspaces: '个工作区',
    worktree: '个工作树',
    worktrees: '个工作树',
    branch: '个分支',
    branches: '个分支'
  }
};
