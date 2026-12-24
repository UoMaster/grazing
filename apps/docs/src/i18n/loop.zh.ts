export const loopZh = {
    label: '03 — 日常工作流',
    title: '创建只是开始。',
    titleAccent: '之后每天都在用。',
    body:
      '工作区不是一次性脚手架。一眼看清每个项目、审查跨仓库改动、跑测试、把工作区交出去，都不用离开工作区。',
    status: {
      tag: 'status',
      title: '一个工作区，一张体检表。',
      body: '每个项目的分支、基础分支、改动（含 staged / unstaged / untracked 分项）、相对本地 base 引用的领先/落后（默认不 fetch）、未推送提交、冲突和最近一次提交。',
      command: 'grazing status --fetch',
      points: [
        '按需 fetch；默认基于本地 base 引用，不自动联网。',
        '冲突、缺失工作树和基准比较错误都会单独报告。',
        'JSON 输出给脚本和智能体。'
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
      title: '一次审查所有仓库。',
      body: '查看工作区改动、暂存区，或解析后的基准改动，按项目分组。未暂存模式会把未跟踪新文件作为新增文件纳入，并提示未显示的已暂存改动；基准模式会跟随记录的基准、其 upstream 或存储的基准提交，并暴露回退警告。文件条目会暴露重命名/类型/冲突状态与旧路径，冲突组合 diff、非 UTF-8 转义与结构化截断信息也会明确展示；未跟踪列表超过 2000 项会展示总数/截断提示，嵌套仓库作为不可展开条目显示。',
      command: 'grazing diff --base -p api',
      points: [
        'patch、diffstat 或文件名。',
        '按项目过滤。',
        'JSON 输出实际基准、merge-base 与回退警告。'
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
        'status、diff、exec 都支持非交互。'
      ],
      preview: [
        '{"project":"api","exit_code":0,"timed_out":false}',
        '{"project":"web","exit_code":1,"timed_out":false}',
        '{"project":"db","exit_code":0,"timed_out":false}'
      ]
    },
    foot: 'create 负责创建工作区；status、diff、exec、path 让它在每一天都好用。'
};
