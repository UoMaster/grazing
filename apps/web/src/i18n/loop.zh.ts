export const loopZh = {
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
    ship: {
      tag: 'ship',
      title: '一次功能，交付一组 PR。',
      body: 'commit、push、开互链 PR、等 CI、合入；跨仓库的收尾动作合成一条链路。',
      command: 'grazing ship -a -m "feat: passkey" --land --cleanup',
      points: [
        '每个项目一个互链 PR，共享工作区意图。',
        'checks --wait 聚合 CI；land 只合入已就绪的 PR。',
        'PR 编号写入注册表，重复执行不会重复开 PR。'
      ],
      preview: [
        'api  #12  passing  ready',
        'web  #13  passing  ready',
        '2 PRs merged  ·  workspace removed'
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
    foot: 'create 负责创建工作区；status、diff、exec、sync、ship、path 让它在每一天都好用。'
};
