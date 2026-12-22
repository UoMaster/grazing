# grazing 通用本地运行管理（Track 1）设计稿

> 范围：在 grazing 内实现通用的「单活运行目标」本地运行管理。项目侧通过 `.grazing/runtime.toml` 声明运行契约，Core 提供运行引擎、协议与 SSE，CLI、TUI 与 Web 文档/模拟通过 Core HTTP/SSE 使用该能力；Desktop 端按最新指示留待后续（不在本次范围）。Core 与任何具体项目（包括 mindengine）完全解耦。

## 1. 目标与边界

- 一个项目（`source` 目录，即工作区的 group/source root）同一时间只有一个运行中的工作区目标。
- 状态、锁、命令执行、健康检查、日志、持久化都在 `grazing-core`；`grazing-server` 只做 HTTP/SSE/鉴权转发；客户端不读文件、不执行命令。
- 没有 `.grazing/runtime.toml` 时：状态为 `unconfigured`（未配置运行方式），activate/stop 明确报错，界面禁用入口，不影响其他功能。
- 不修改 mindengine 或任何项目脚本；本仓库只提供通用协议和示例文档。

## 2. 运行契约 `.grazing/runtime.toml`

位置：工作区所属源目录 `<workspace.source>/.grazing/runtime.toml`（同一 source 下的多个工作区共享一份契约和一个运行目标）。

```toml
[runtime]
activate = "./scripts/activate.sh"
stop = "./scripts/stop.sh"
verify = "./scripts/verify.sh"        # 可选
health_timeout = 15                   # 可选，秒；默认 15
command_timeout = 300                 # 可选，秒；默认 300

[[runtime.services]]
name = "web"
url = "http://127.0.0.1:5173"

[[runtime.services]]
name = "api"
url = "http://127.0.0.1:8080/health"

[[runtime.params]]
name = "webid"
label = "Web ID"
default = "default"
```

字段规则：

| 字段 | 必需 | 说明 |
| --- | --- | --- |
| `runtime.activate` | 是 | 非空命令字符串，经 shell 执行（Unix `sh -c`，Windows `cmd /C`） |
| `runtime.stop` | 是 | 非空命令字符串 |
| `runtime.verify` | 否 | 非空命令字符串；在健康检查通过后执行，退出码 0 才算验证通过 |
| `runtime.health_timeout` | 否 | 正整数秒，默认 `15`；激活后等待所有服务健康的总体截止时间，也用于状态探测单次 HTTP 超时上限 |
| `runtime.command_timeout` | 否 | 正整数秒，默认 `300`；单条 activate/stop/verify 命令超时 |
| `runtime.services[].name` | 是 | 非空且唯一；展示与日志标识 |
| `runtime.services[].url` | 是 | `http://` 或 `https://` URL；用于健康检查和展示 |
| `runtime.params[].name` | 是 | 非空且唯一；只允许 ASCII 字母、数字、下划线，转为大写后拼环境变量名 |
| `runtime.params[].label` | 否 | 展示名；缺省用 name |
| `runtime.params[].default` | 否 | 字符串默认值；缺省为空字符串 |

契约非法（TOML 解析失败、缺必需字段、重复 name、非法 URL、非法参数名、数量超过 64 个服务/参数）时，状态为 `config_error` 展示错误，activate/stop 返回 `runtime_invalid_config`。

### 2.1 命令执行环境

- 工作目录：activate / verify 为 `GRAZING_WORKSPACE_PATH`；stop 为当前活跃工作区路径（若路径已不存在则回退到 source 根）。
- 环境变量：
  - `GRAZING_WORKSPACE_ID`：工作区 id
  - `GRAZING_WORKSPACE_NAME`：工作区名称（`workspace.name`）
  - `GRAZING_WORKSPACE_PATH`：工作区 worktree 根目录
  - `GRAZING_REPOS`：JSON 对象，仓库名 → 工作区 worktree 路径
  - `GRAZING_PARAM_<大写参数名>`：每个契约参数的解析结果（显式覆盖 > 该工作区上次成功使用的值 > 契约默认值 > 空字符串）
  - 另设 `GRAZING_TUI=1` 与 `GIT_TERMINAL_PROMPT=0`，与现有 CLI bridge 行为一致。
- stdout/stderr 逐行清洗 ANSI/回车后写入项目日志（有界 5000 行），并通过 SSE `runtime.log` 实时推送；同时写入 `runtime.updated` 状态事件。
- 退出码 0 表示该命令成功，非 0 或启动失败表示失败；命令超时按失败处理并终止进程组。
- 参数解析：API/CLI 可覆盖契约参数；未知参数返回 `unknown_runtime_param`。参数值允许任意字符串。成功切换后按工作区记住本次参数；再次激活该工作区且未显式传参时恢复上次值，否则使用契约默认值。变更由 `grazing run` 显式传参或 `params` 字段覆盖。

### 2.2 激活顺序

1. 解析工作区并读取契约（无契约 → `runtime_not_configured`；非法 → `runtime_invalid_config`）。
2. 获取项目级锁；已有切换/停止进行中 → `runtime_busy`（HTTP 409）。
3. 状态进入 `switching`（保留旧 `active`，`pending` 指向新目标），推送事件。
4. 执行 `activate` 命令；失败则进入失败/回滚流程。
5. 对所有 `services` 做 HTTP 健康检查：在 `health_timeout` 内以 250ms 间隔轮询，每次请求使用剩余时间上限（单次不超过 2s）；HTTP 2xx/3xx 视为健康，其余状态码或连接错误视为不健康；全部服务健康才算通过（services 为空直接通过）。
6. 若配置 `verify`，执行 verify 命令，退出码 0 才算验证通过。
7. 全部通过后才提交：`active = 新工作区`、`params = 本次参数`、`services` 健康结果、`verify` 结果、`switched_at = now`、`phase = running`、清空 `last_error` / `pending`，记住该工作区参数，持久化并推送。
8. 任一步失败：保留旧 `active`，自动回滚（见第 3 节）；日志保留失败与回滚记录。

## 3. 状态机与失败 / 回滚语义

状态枚举：

```text
unconfigured ── 契约出现 ──▶ stopped
stopped ── activate ──▶ switching ── 成功 ──▶ running
running ── activate ──▶ switching ── 成功 ──▶ running（active 换新）
running/degraded/failed ── stop ──▶ stopping ──▶ stopped
running ── 健康探测失败 ──▶ degraded ── 探测恢复 ──▶ running
switching/stopping ── Core 重启恢复 ──▶ failed（保留旧 active）/ stopped
```

- `unconfigured`：当前 source 没有有效 `runtime.toml`（`configured=false`），不运行任何命令；`config_error` 记录非法原因。契约缺失优先于历史持久化状态展示。
- `stopped`：无活跃工作区；`services` 展示契约地址但 `healthy=null`。
- `switching`：正在激活新目标；保留旧 `active`，`pending` 为新目标；持有项目锁。
- `stopping`：正在执行 stop；持有项目锁。
- `running`：目标已提交且最近一次健康探测/激活确认所有服务健康。
- `degraded`：历史活跃目标仍存在，但健康探测有服务不可达或非 2xx/3xx（包括 Core 重启后的实际探测结果）。不假装运行中。
- `failed`：最近一次操作失败；若存在旧活跃目标则仍保留 `active`，`last_error` 记录失败原因。

### 3.1 失败与自动回滚

- 失败发生在 activate/健康检查/verify 任一步时，先记录失败原因和错误日志。
- 若切换前存在旧 `active`：
  1. 以旧工作区的持久化路径/仓库映射与旧参数重新执行旧工作区的 `activate`，并做健康检查（使用当前契约 services）。
  2. 回滚成功：`active` 保持旧工作区、参数恢复旧值、`phase=running`、`last_error` 保留本次切换失败说明（便于界面显示），`switched_at` 保持旧时间；持久化并推送；日志写入回滚成功行。
  3. 回滚失败：`active` 仍保留旧工作区引用、参数恢复旧值、`phase=failed`、`services` 为最后一次探测结果、`last_error` 合并 `切换失败原因; rollback failed: 原因`；持久化并推送。
- 若切换前没有旧 `active`：尽力执行一次 `stop` 清理半启动资源（记录日志但不覆盖主失败原因），清空活跃状态，`phase=failed`，`last_error` 记录失败原因，持久化并推送。
- 失败流程不会把新工作区写入 `active`，也不会更新该工作区记住的参数。

### 3.2 stop 语义

- 无契约 → `runtime_not_configured`；锁被占用 → `runtime_busy`。
- 状态进入 `stopping`，若存在 `active`：以其环境与工作目录执行 `stop` 命令；无论 stop 退出码如何都清空 `active`（满足「stop 调用 stop 命令并清空活跃状态」）。
- stop 命令成功：`phase=stopped`、清空 `last_error`/`verify`/`switched_at`；失败：`phase=failed`、`last_error` 记录 stop 失败，活跃状态仍清空。
- 没有 `active` 时为幂等 no-op：不启动子进程，`phase=stopped`。

## 4. 持久化与重启恢复

- 文件：`~/.grazing/runtime.json`，不写入 workspace registry；通过临时文件 + 原子替换写入。
- 内容（version=1）：每个项目（canonical source 路径为 key）保存 `phase`、`active`（含 workspace id/name/reference/path/params 与内部 repos 映射）、`pending`、`services`、`verify`、`switched_at`、`last_error`、`workspaces`（按工作区记住的参数）与检查时间。日志只在 Core 内存中存在（有界 5000 行），不持久化。
- Core 启动后执行一次恢复（状态查询/activate/stop 会等待恢复完成）：
  - 读取文件；损坏时备份为 `runtime.corrupt-<ts>.json` 并从空状态开始。
  - `switching` / `stopping` 中断 → 标记为 `failed`（switching 保留旧 `active`；stopping 清空 `active`），`last_error` 说明 Core 重启中断；随后按下面的健康探测规则归一化。
  - 对存在 `active` 的项目立即做实际 HTTP 健康探测：全部健康 → `running`；任一不健康 → `degraded`。不盲信文件里的 `running`。
  - 无 `active` 的项目归一化为 `stopped`（仍保留记住的参数与 `last_error`）。
  - 恢复结果写回文件并推送 `runtime.updated`。
- 运行期间 Core 每 4 秒刷新活跃项目的健康状态；健康状态在 `running`/`degraded` 间切换时持久化并推送。

## 5. 锁与并发

- 项目级锁在 Core 内存中以 `source` 为 key 的信号量（容量 1）实现；activate / stop 用 `try_acquire`，不排队。
- 已有切换/停止进行中时，新请求立即返回 HTTP 409 `{ "error": { "code": "runtime_busy", "message": "..." } }`。
- 不同项目可并行切换。锁覆盖整个后台任务（activate → 健康检查 → verify → 提交/回滚，或 stop → 清理），任务结束或崩溃释放。
- 单活提交在锁内完成：`active` 只在全部检查通过后替换；停止和切换互斥。
- 持久化写入在同一把内存互斥锁保护下生成快照后原子落盘，Core 是唯一写入者。

## 6. API 与 SSE

所有接口位于现有鉴权中间件之后（Bearer token + Origin 校验），错误统一 `{ "error": { "code": "...", "message": "..." } }`。

| 方法 | 路径 | 请求 | 响应 |
| --- | --- | --- | --- |
| GET | `/api/runtime` | 无 | `RuntimePayload { runtimes: RuntimeProjectStatus[] }` |
| POST | `/api/runtime/activate` | `RuntimeActivateRequest { workspace, params: { key: value } }` | `202` + `RuntimeProjectStatus`（`phase=switching` 已进入；后台执行） |
| POST | `/api/runtime/stop` | `RuntimeStopRequest { workspace }` | `202` + `RuntimeProjectStatus`（`phase=stopping` 或 `stopped`） |
| GET | `/api/runtime/logs?workspace=<id>` | workspace id | `RuntimeLogsPayload { source, workspace, lines: RuntimeLogLine[] }` |

`RuntimeProjectStatus`（schema）：`source`、`name`、`workspace_ids`、`configured`、`config_error`、`phase`、`active`（workspace_id/name/reference/path/params）、`pending`、`params`（契约参数声明 name/label/default）、`services`（name/url/healthy/status_code/error/latency_ms/checked_at；未检测时 healthy=null）、`verify`（ok/exit_code/error/checked_at）、`switched_at`、`last_error`、`workspaces`（每个工作区解析后的参数值，供 UI 预填）。

`RuntimeLogLine`：`{ seq, at, stream: "stdout"|"stderr"|"system", text }`，`seq` 全局单调递增。

错误码：`workspace_not_found` 404、`runtime_not_configured` 400、`runtime_invalid_config` 400、`unknown_runtime_param` 400、`runtime_busy` 409、`runtime_log_not_found` 404。

SSE 事件（复用 `/api/events`）：

- `runtime.updated`：`RuntimeProjectStatus`，任何 phase/active/services/params/last_error 变化推送。
- `runtime.log`：`RuntimeLogEvent { source, line: RuntimeLogLine }`，命令输出与系统日志逐行实时推送。

客户端重连后重新拉取 `/api/runtime` 与 `/api/runtime/logs?workspace=`，不依赖事件补历史。

## 7. CLI（纯参数、非交互）

```bash
grazing run <workspace> [--param key=value]... [--json]
grazing run status [--json]
grazing run stop [--json]
grazing run logs [--json] [--workspace <target>] [--limit N]
```

- 目标解析：支持工作区 reference、id、name 或路径；stop/logs 可省略目标，从当前目录推断，推断不到时在唯一活跃项目场景取该项目，否则报错。
- `run <workspace>`：调用 activate，立即获得 `switching`；非 JSON 模式轮询并实时打印新增日志，非 JSON 结束打印结果摘要；JSON 模式等待结束后输出最终 `RuntimeProjectStatus`（pretty JSON）。失败（最终 `failed`/`degraded` 或非预期 stop）退出码非 0，错误写入 stderr 并保留日志。
- `run status`：输出全部项目运行状态（phase、source、active、services 健康、last_error）；`--json` 输出 `RuntimePayload`。
- `run stop`：调用 stop，等待完成并输出最终状态；stop 命令失败退出码非 0。
- `run logs`：输出项目日志（默认全部，`--limit N` 取末尾 N 行）；`--json` 输出 `RuntimeLogsPayload`。
- 所有命令都先通过 `grazing_client::ensure()` 懒启动/连接 Core，不直接读 registry/runtime 文件。

## 8. TUI 交互

遵守 `UI.md`（无散落魔法数字、`Modal::render`、`design.rs` 档位/间距、语义 token、中英文文案、符号+文字不单靠颜色）。

- 顶部全局运行指示（第 0 行品牌右侧，跨视图、跨选中工作区、侧栏隐藏时仍可见）：按状态显示 `● Running <reference>`、`! Degraded <reference>`、`● Switching to <reference>`、`● Stopping <reference>`、`✕ Failed <reference>` / `✕ Failed`，无活跃目标时显示选中工作区的 `○ Stopped`、`○ Not configured` 或 `! Invalid runtime config`；多项目活跃用 ` · ` 连接，窄宽度省略引用头部保留工作区名尾部并追加 ` +N`。
- 侧栏工作区行：活跃/过渡状态在第一行名称右侧显示语义色药丸（实心语义底 + 对比前景 + 粗体），窄侧栏优先截断名称与摘要，徽标始终完整：`running` 且活跃 → `● Running` / `● 运行中`（成功）；`degraded` 且活跃 → `! Degraded`（警告）；`switching` 的待切换目标 → `● Switching`；`stopping` 的活跃目标 → `● Stopping`；`failed` 且保留活跃目标 → `✕ Failed`（危险）；`stopped` / 未配置不显示行徽标。原变更徽标在有第二行且摘要仍保留 `SIDEBAR_SUBTITLE_MIN_WIDTH` 时移到第二行右侧，否则省略；副标题不再前置 `● Running ·`。
- Overview：当选中工作区所属 source 有运行数据时，在分隔线下显示 1 行运行状态条（成功/警告/错误/弱化语义色 + 符号）：
  - `● Running <reference> · 2/2 services healthy` / `● Running <reference> · 1/2 services healthy`（降级用 `!`/warning）
  - `● Switching to <reference>` / `● Stopping <reference>` / `○ Stopped` / `✕ Failed <reference> · <error 截断>` / `✕ Failed · <error 截断>` / `○ Not configured · add .grazing/runtime.toml` / `! Invalid runtime config · <error>`
  - 高度不足时该行可省略，table/detail 布局按剩余高度自适应。
- 实时更新：`runtime.updated` / `runtime.log` SSE 事件与 `/api/runtime` 重连快照直接刷新顶部指示、侧栏徽标与 Overview 状态条；切换、停止、降级、失败、未配置状态变化不需要重新启动或重新选择工作区。
- 按键与入口：
  - `R`：切换到这里运行。未配置 → toast 提示 `No runtime configured · add .grazing/runtime.toml`，不打开表单；进行中 → toast `Runtime is busy`。
  - `v`：打开 Runtime 状态与日志浮层。未加载时显示 spinner。
  - 上下文菜单/命令面板（仅运行数据加载后出现）：`Switch runtime here`、`Stop runtime`（有活跃目标时）、`Runtime log`。
- 参数弹窗（`Overlay::RuntimeParams`，Narrow=60，`Modal::render`，高度 `body_rows + 6` 上限 `area-2`）：
  - 标题 `Switch runtime here · <reference>`；每项显示 label（缺省 name）+ 单行输入框（默认/上次参数预填，当前字段高亮 `control_active`）；显示工作区 reference 与提示；
  - `tab`/`↑↓` 切换字段，输入编辑，`↵ Switch` 提交，`esc Cancel`；无参数时直接提交，不弹窗。
  - 提交后关闭弹窗、调用 Core activate、立即刷新 runtime；拒绝错误以 toast + 弹窗内 `!` 错误显示（如 busy/未配置）。
- 停止：`Stop runtime` 打开普通确认弹窗（`ConfirmAction::StopRuntime`，标题 `Stop runtime`，说明当前活跃工作区），确认后调用 Core stop；进度由 SSE `runtime.updated`/`runtime.log` 更新。
- Runtime 浮层（Wide=88，`Modal::render`，内容驱动高度 + 滚动，上限 30）：显示项目/phase/active/参数/各服务地址与健康/verify/last_error，以及日志（有界、自动跟随末尾，`j/k`/`PgUp/PgDn`/`g/G` 滚动）。Footer 键帽提示 `j/k Scroll`、`esc Close`；无配置时显示 `! Not configured · add .grazing/runtime.toml to <source>`。
- 中英文文案补齐 `i18n/zh.rs`，整屏快照与布局断言新增 runtime 场景（包括 120×36 / 100×30 / 80×24 / 64×20 中英文、选中非运行与选中运行、侧栏隐藏、Changes、切换中、服务降级、失败、停止、未配置、参数弹窗、Runtime 日志浮层），并保持既有 golden 不变。
- `apps/docs` 的 TUI 模拟同步上述状态条、侧栏标记、Runtime 浮层、参数弹窗、停止确认、未配置提示与交互（`R`/`v` 与 Playground 快捷按钮），遵守 `UI.md` 与真实 TUI 同一套 token/文案。

## 9. Web 交互与 Desktop 范围说明

- 本次范围按最新指示不包含 Desktop（Electron+React）实现与改动；桌面端交互设计保留为后续通过 Core HTTP/SSE 对接（`runtime` 状态查询、`activate`/`stop`、参数默认预填、运行中徽标、服务健康与日志）。
- Web 侧交付：
  - `apps/docs` 新增 Runtime 功能章节：契约格式、命令执行环境、切换/回滚/重启恢复语义、CLI 与 TUI 交互说明，并给出完整 `runtime.toml` 示例；中英文同步。
  - `apps/docs` 的 TUI 模拟同步真实 TUI 的顶部持续运行指示、侧栏运行状态药丸、运行状态条、`R` 参数弹窗（默认值/记住值预填）、`v` 运行状态与日志浮层、停止确认、未配置提示与 Playground 快捷按钮，遵守 `UI.md` 同一套 token/文案。

## 10. 测试与验证

- `grazing-core`：契约解析（合法/缺字段/重复/非法 URL/默认值）、状态机与成功激活、健康检查（200/503/超时）、verify 失败、activate 失败、回滚成功/失败、并发锁冲突、stop 清空状态、持久化与重启恢复（healthy→running，不可达→degraded，switching 中断→failed）、参数覆盖与按工作区记忆。
- `grazing-protocol` / `grazing-server`：接口路径、鉴权/Origin/错误格式通过现有中间件；集成测试用真实 Core 验证 `/api/runtime*`、SSE 事件与 CLI。
- `grazing-client`：runtime 请求与 `runtime.updated` / `runtime.log` 事件映射单测。
- `grazing-tui`：runtime 状态条/侧栏标记/参数弹窗/Runtime 浮层/停止确认/未配置提示的交互、布局与快照断言。
- `apps/docs`：`npm run build`，TUI 模拟与文档章节更新。
- 脚本：`scripts/check-core-boundary.sh`、`scripts/check-line-limit.sh`、`cargo fmt --all --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked --all-targets`。

## 11. 已知限制

- 日志仅保存在 Core 内存（有界 5000 行），Core 重启后清空；状态与按工作区记忆的参数持久化。
- 健康检查只做 HTTP GET 状态码（2xx/3xx 健康），不做响应体身份校验；身份校验通过可选 `verify` 命令表达。
- 单活粒度是 source 目录（项目契约），同一 source 下多个工作区共享一个运行目标。
- 运行时命令本身不受项目契约之外的权限沙箱约束，与用户终端权限一致；命令输出可能有敏感信息，仅保存在本机 Core 内存。
