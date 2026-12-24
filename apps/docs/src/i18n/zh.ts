import type { Dictionary } from './en';
import { loopZh } from './loop.zh';

export const zh: Dictionary = {
  meta: {
    title: 'grazing — 一个分支，所有项目，一块面板',
    description:
      'grazing 把一个包含多个 Git 仓库的目录变成一个工作区，每个项目都检出同一个分支。查看状态、跨仓 diff、并行执行命令，把工作区交给工具或智能体；AI 分支命名，一个 JSON 注册表，CLI 无需守护进程，面板共享一个本地 Core 服务。交互式 TUI 面板现在可以直接在浏览器里体验。'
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
    core: '核心',
    agents: '智能体',
    quickstart: '快速开始',
    version: 'v0.11.1'
  },
  hero: {
    eyebrow: '多项目 Git Worktree 工作区',
    platform: 'macOS · Linux · Windows',
    lines: ['一个分支。', '覆盖所有项目。', '一个工作区。'],
    ledeBefore: 'grazing 把一个包含多个 Git 仓库的目录变成一个',
    ledeStrong: '工作区',
    ledeAfter: '，每个项目都检出同一个分支。选好项目，为每个项目选好基础分支，然后回到代码。',
    watch: '试用交互面板',
    meta: ['Rust 单文件二进制', '交互式 TUI', 'CLI 无守护进程', '一个 JSON 注册表', 'AI 分支名', '支持 --json 输出'],
    chrome: 'grazing — create · ~/Code/apps',
    workspace: '工作区',
    worktrees: '个工作树',
    created: '已创建 ~/.grazing/workspace/apps/checkout',
    copied: 'AGENTS.md 已复制 · 3 个工作树 · 1 个分支',
    synced: '注册表已更新',
    fig: '图 01',
    figCaption: '一个工作区 · 三个工作树 · 一个分支'
  },
  stats: {
    branch: '个分支贯穿整个技术栈',
    commands: '条命令，一个模型',
    registry: '个注册表文件',
    daemons: '个本地 Core'
  },
  dashboard: {
    label: '00 — 交互面板',
    title: '这不是截图。',
    titleAccent: '浏览器里的真面板。',
    body:
      '直接运行 grazing，终端里看到的就是这块面板。现在我们把它原样搬进了 DOM：可以点、可以按真实快捷键、可以打开菜单、创建工作区、执行命令。所有操作都跑在内存注册表里，不会碰你的机器。',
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
      agentTools: 'agent 工具',
      run: '执行命令',
      upgrade: '升级',
      help: '快捷键',
      theme: '主题',
      settings: '设置',
      palette: '命令面板'
    },
    stageHint: '点击窗口后即可使用真实快捷键和鼠标：悬停预览按钮，拖选文本即可复制，按 ? 查看完整键位。',
    themeNote: '主题保存在 ~/.grazing/config.toml。按 t 预览 19 套内置配色，回车即可写入。按 s 打开设置：语言可在 English 与简体中文之间立即切换，并保存到 ~/.grazing/settings.json；未设置时跟随系统语言。NO_COLOR 或 TERM=dumb 会回退到单色主题。',
    features: [
      {
        tag: '01 · 侧边栏',
        title: '所有工作区，一屏掌握。',
        body: '健康状态点、改动数、推送或同步提示、冲突，以及你写下的需求。未选中的工作区不会用过期列表数据冒充绿色干净状态；侧栏标题显示列表刷新时间，按 F 可获取远端更新刷新领先/落后数据。屏幕不够高时每个工作区自动收成一行，屏幕变窄时侧栏自动隐藏、按 z 重新展开；/ 过滤，h/l 折叠分组，每一行都支持点击和右键。'
      },
      {
        tag: '02 · 审查',
        title: '看到改动本身，而不只是文件列表。',
        body: '工作树、暂存区，或解析后的基准。未暂存模式会把未跟踪的新文件（遵守 .gitignore）作为新增文件纳入，并提示还有多少已暂存改动未显示；已暂存模式只看暂存区。基准模式会跟随记录的基准分支；本地基准落后时优先其 upstream，基准被重写、重建或删除时回退到创建时记录的基准提交，并在输出中显示实际基准、merge-base 和回退警告。文件条目会报告重命名/类型变更/冲突/未跟踪状态与旧路径；特殊路径按字面处理；冲突显示组合 diff；patch 保留空白、转义非法 UTF-8，并在 2 MiB 处按行截断且带结构化信息；项目错误保持可见且不隐藏正常项目；未跟踪列表最多展示 2000 项，通过总数/截断字段与警告提示，嵌套仓库会作为不可展开条目显示。视图会显示 diff 的获取时间，并在重新进入、窗口聚焦和按 r 时刷新。改动按项目以可折叠文件树展示，单链目录会压缩成一条路径，拖动分隔线可调整宽度，h/l 或空格折叠目录，回车聚焦 patch 但保留文件树。patch 显示新旧行号，默认像编辑器一样自动换行并按词边界断行，W 切换换行，取消换行后 h/l 横向平移，f 全屏沉浸查看，w / S / b 切换模式。'
      },
      {
        tag: '03 · 任务',
        title: '长任务持续输出。',
        body: 'create、add、remove、ws rm、exec 都会变成实时日志，记录任务标题以及关键参数、工作区和项目，方便事后追溯。运行命令弹窗会列出将在哪些项目（或全部项目）中运行。你可以继续浏览、查看别的工作区；按 e 并在确认后停止任务。'
      },
      {
        tag: '04 · 安全',
        title: '锋利边缘都有护栏。',
        body: '删除前会按实时状态生成计划：列出全部受影响项目、工作树路径、分支保留或删除、未提交改动数、未推送提交数，以及相对 base 未合并的提交数，并明确会删除整个工作区目录及非 Git 文件。存在未推送或未合并提交时默认拦截分支删除，可以选择保留分支或单独开启强制删除分支开关（x）；未提交改动由 f 强制移除。若弹窗打开后状态变化，确认时会重新校验并提示更新后的计划。创建/添加向导最后会预览落地路径、分支名、意图、AGENTS.md 来源、各项目基准与工作树，并提前检查冲突。'
      },
      {
        tag: '05 · agent 工具',
        title: '工作区建好，顺手交接。',
        body: '新建工作区结束后会多问一句：还要出现在哪里。默认「什么都不做」；选 Orca 后命名步骤会展示工作区路径、可编辑的项目名（默认填入当时写的需求），以及将创建还是复用已有 Orca 项目，确认后才 attach。core 调用 orca repo add，把工作区目录作为 folder 项目加入；attach 成功后会自动切到 Orca，激活不了时退回到新开一个窗口。之后在左侧右键任意工作区，可以再次打开同一个交接弹窗。'
      },
      {
        tag: '06 · 更新',
        title: '新版本发布？按一个键。',
        body: 'Core 会检查 GitHub Releases，并在顶栏显示 ↑ vX available · u Upgrade。按 u 并确认，二进制会在 SHA256 校验后替换；还有运行中的任务时会阻止升级直到任务结束。'
      },
      {
        tag: '07 · 设置',
        title: 'English 或简体中文，立即生效。',
        body: '按 s 或在命令面板选择设置。语言是第一项平台级设置，由 Core 持久化在 ~/.grazing/settings.json 并与 CLI 共享（grazing settings --language en|zh-CN|system）；切换后所有视图、弹窗、提示和 toast 无需重启立即更新。未设置时跟随系统语言。'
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
    bodyBefore: '每条工作区命令都是纯参数 CLI，支持 ',
    bodyCode: '--json',
    bodyAfter: ' 模式，所以同一套流程既适合你，也适合脚本和智能体。选一条命令，看它如何工作。',
    tablist: 'grazing 命令',
    auto: '自动'
  },
  loop: loopZh,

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
    usage: {
      short: '看清脚手架真正占用的内存和硬盘。',
      caption:
        'usage 会统计所有正在运行的 grazing 进程，并遍历每个工作区。TUI 侧栏底部会持续刷新同样的数据，也可以用 --json 接到脚本、预算和告警里。',
      runtime: '运行时',
      memory: '系统内存',
      disk: '工作区磁盘',
      processes: '进程',
      process: '进程',
      workspaces: '工作区',
      workspace: '工作区',
      size: '大小',
      path: '路径',
      rss: '常驻',
      free: '可用',
      summary: '2 个进程 · 3.62 GB · 6 个工作区'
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
        '删除前按实时状态生成计划，列出改动、未推送和未合并提交。有改动需要 --force；未推送或未合并分支需要 --keep-branches 或 --force-branch；--dry-run 可预览。',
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
        '实时计划会列出每个项目、worktree 路径、分支操作、改动、未推送与未合并提交，并明确删除整个目录及非 Git 文件。有改动的工作树需要 --force；未推送或未合并提交默认拦截分支删除，除非保留分支或显式传 --force-branch。',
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
    },
    upgrade: {
      short: '把 grazing 升级到最新版本。',
      caption:
        'Core 会检查 GitHub Releases 并在面板里提示。grazing upgrade 下载压缩包、校验 SHA256SUMS、替换二进制，然后提示重启。',
      release: '最新版本',
      version: '版本',
      current: '当前',
      latest: '最新',
      steps: '升级',
      download: '下载 grazing-aarch64-apple-darwin.tar.gz',
      verify: '校验 SHA256SUMS',
      replace: '替换 ~/.local/bin/grazing',
      restart: '重启 grazing 使用 v0.11.1',
      installed: '已安装 ~/.local/bin/grazing',
      done: '已更新 v0.11.0 → v0.11.1 · 重启 grazing'
    }
  },
  features: {
    label: '05 — 细节',
    title: '表面很小。',
    titleAccent: '锋利边缘都处理好了。',
    body:
      'CLI 保持无守护进程；面板共享一个本地 Core 服务。Git 和一个 JSON 注册表仍然是事实来源。grazing 负责创建和管理工作区、并行运行命令并展示状态，提交、推送、PR、合并和同步交给 git 与你的工具。',
    registryTag: '注册表',
    registryTitle: '唯一事实来源。',
    registryBody: '在首次使用时创建，每条命令都会校准，并原子备份到 workspace.json.bak。主文件缺失、损坏或截断时优先从备份恢复 ID、基准、upstream 与意图；只有主备都不可用时才从工作区目录重建并告警。',
    registryMicro: '自动修复',
    basesTag: '基础分支',
    basesTitle: '每个项目记住自己的基础。',
    basesBody: 'api 基于 main，web 基于 release，db 基于 origin/main。每个项目都记得自己的分支从哪里来。',
    scriptingTag: '脚本化',
    scriptingTitle: '纯参数，JSON 输出。',
    scriptingBody: '每条工作区命令都支持非交互参数和 --json。不需要 TTY，也没有需要照看的提示。',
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
  core: {
    label: '核心',
    title: '一个 Core。',
    titleAccent: '所有客户端。',
    body:
      '面板不再是本地应用，而是本地 Core 的客户端。未来的 Web 和桌面端也会连接同一个 Core，状态、任务和事件都集中在一个地方。',
    clients: ['TUI', 'Web', 'Desktop'],
    coreTitle: 'grazing core',
    coreBody: '任务 · 事件 · 缓存 · 服务发现',
    bridge: '执行领域命令',
    domainTitle: 'grazing domain',
    domainBody: 'registry · worktree · status · diff · usage',
    notes: [
      {
        title: '关掉窗口，任务还在跑。',
        body: '关闭面板后，create、add、remove、ws rm 或 exec 任务仍然在 Core 中运行；重新打开会重新连接。'
      },
      {
        title: 'CLI 仍然无守护进程。',
        body: '一次性命令仍在进程内执行；只有客户端需要时才启动 Core，用 grazing service stop 显式停止。'
      },
      {
        title: '默认只在本机。',
        body: 'Core 只监听 127.0.0.1，使用 ~/.grazing/service.json 中的私有 token，并拒绝跨站请求。'
      },
      {
        title: '对接外部工具是 Core 的能力。',
        body: 'Agent 工具交接不写在客户端里：GET /api/agent-tools 列出可用平台，POST /api/agent-tools/preview 检查路径是否已有对应项目，POST /api/agent-tools/attach 执行交接，POST /api/agent-tools/open 切到对应工作区。今天只有 Orca；Core 会从 GRAZING_ORCA、PATH、macOS app bundle 或 Windows 标准安装位置找到它的 CLI，客户端只负责画弹窗。'
      },
      {
        title: '更新由 Core 驱动。',
        body: 'Core 会对比最新 GitHub Release 并缓存结果。GET /api/update 返回快照，POST /api/update/check 立即刷新，update.available 通过 SSE 推给客户端；面板提示和 grazing upgrade 共用同一套逻辑。'
      }
    ],
    commands: [
      { command: 'grazing serve', body: '前台运行 Core。' },
      { command: 'grazing service status', body: '查看运行中的 Core 和端口。' },
      { command: 'grazing upgrade', body: '下载、校验并替换为最新版本的二进制。' },
      { command: 'grazing service stop', body: '显式停止 Core 及其任务。' }
    ],
    layers: 'schema → protocol → domain · core → server · 客户端',
    release: '阅读 v0.11.1 更新公告',
    releaseHref: 'https://github.com/UoMaster/grazing/releases/tag/v0.11.1'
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
      'AGENTS.md 会复制到每个工作区。',
      '运行 grazing --skill 打印官方内置的智能体 skill，并保存到智能体的 skill 目录。'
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
    requires: '需要 Git 和终端，支持 macOS、Linux 与 Windows。',
    installWith: 'macOS / Linux：',
    installWithWindows: 'Windows：',
    readme: '阅读 README'
  },
  end: {
    label: '08 — 安装',
    title1: '给每个任务',
    titleAccent: '一片自己的牧场。',
    body:
      '一个分支贯穿整个技术栈。一条命令完成设置。描述要做的事，或者自己输入名字。CLI 无守护进程，面板共享一个本地 Core，没有额外状态需要同步。',
    star: '在 GitHub 上加星',
    commands: '查看命令',
    meta: 'Rust 二进制 · macOS、Linux 与 Windows · 一个 JSON 注册表 · AI 分支名 · 支持 --json 输出'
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
