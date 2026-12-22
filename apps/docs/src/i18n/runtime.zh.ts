import type { runtimeEn } from './runtime.en';

export const runtimeZh: typeof runtimeEn = {
  navLabel: '运行',
  label: '03 — 本地运行',
  title: '一个工作区在运行。',
  titleAccent: '不用猜是哪一个。',
  body:
    '项目只需在 .grazing/runtime.toml 声明如何启动和停止本地服务。grazing 为每个项目源目录保持单活工作区：调用 activate / stop 命令，等待所有服务 URL 通过 HTTP 健康检查，并把切换过程的日志实时推送出来；任何一步失败都会保留旧工作区。',
  contractTitle: '运行契约',
  contractBody:
    '.grazing/runtime.toml 放在项目源目录（包含多个仓库的目录）。命令通过 sh -c（Windows 为 cmd /C）在 workspace 路径下执行。',
  fields: [
    { name: 'runtime.activate', desc: '必填，启动当前工作区服务的命令；退出码 0 为成功。' },
    { name: 'runtime.stop', desc: '必填，停止活跃工作区服务的命令。' },
    { name: 'runtime.verify', desc: '可选，健康检查通过后的身份校验；退出码 0 为通过。' },
    { name: 'runtime.health_timeout', desc: '可选，等待所有服务健康的秒数（默认 15）。' },
    { name: 'runtime.command_timeout', desc: '可选，单条运行命令的超时秒数（默认 300）。' },
    { name: 'runtime.services[]', desc: 'name + url；HTTP GET 返回 2xx / 3xx 视为健康。' },
    { name: 'runtime.params[]', desc: 'name + 可选 label + default；值通过 GRAZING_PARAM_<NAME> 传入。' }
  ],
  envTitle: '传给命令的环境变量',
  envBody: '每条命令都会收到工作区、仓库映射和解析后的参数值：',
  envVars: [
    ['GRAZING_WORKSPACE_ID', '活跃工作区 id'],
    ['GRAZING_WORKSPACE_NAME', '工作区名称'],
    ['GRAZING_WORKSPACE_PATH', '工作区工作树根目录（也是命令工作目录）'],
    ['GRAZING_REPOS', '仓库名到工作树路径的 JSON 对象'],
    ['GRAZING_PARAM_<NAME>', '解析后的运行参数（显式覆盖 > 上次记住 > 契约默认）']
  ],
  exampleTitle: 'runtime.toml 示例',
  stateTitle: '切换、回滚与重启恢复',
  stateItems: [
    'activate 持有项目级锁：并发切换或停止返回 runtime_busy（409）。',
    '顺序：activate 退出 0 → 轮询所有服务 URL 直到健康或 health_timeout → 可选 verify → 才提交新的活跃工作区。',
    '任何一步失败都会保留旧活跃工作区并自动回滚重新激活旧目标；回滚失败则标记 failed，保留旧目标并在日志中记录错误。',
    '状态持久化在 ~/.grazing/runtime.json，不进入 workspace registry。Core 重启后以实际健康探测区分 running / degraded，不会把挂掉的服务假装成运行中。',
    '每个工作区上次使用的参数会被记住，下次切回时自动预填。'
  ],
  cliTitle: 'CLI',
  cliCommands: [
    { cmd: 'grazing run apps/checkout --param webid=web-7 --json', desc: '切换项目运行目标到此工作区并等待结果。' },
    { cmd: 'grazing run status --json', desc: '查看活跃工作区、服务、健康和最近错误。' },
    { cmd: 'grazing run logs apps/checkout', desc: '查看有界的运行日志流。' },
    { cmd: 'grazing run stop --json', desc: '调用 stop 命令并清空活跃工作区。' }
  ],
  clientsTitle: 'TUI 与 Web',
  clientsBody:
    'TUI 在顶部栏持续显示当前运行目标，并在侧栏标记运行中的工作区；在概览显示运行状态条；按 R 打开预填参数的切换弹窗，按 v 查看服务健康、参数与日志；没有契约时禁用入口并提示未配置运行方式。所有客户端只通过 Core HTTP API 与 SSE 工作，不直接读文件或执行命令。桌面端按最新范围安排留待后续。可以在上方面板体验：按 R 切换运行工作区，按 v 查看运行日志。',
  example: `[runtime]
activate = "./scripts/activate.sh"
stop = "./scripts/stop.sh"
verify = "./scripts/verify.sh"
health_timeout = 15

[[runtime.services]]
name = "web"
url = "http://127.0.0.1:5173"

[[runtime.services]]
name = "api"
url = "http://127.0.0.1:8080/health"

[[runtime.params]]
name = "webid"
label = "Web ID"
default = "default"`
};
