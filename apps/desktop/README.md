# Grazing Desktop

Grazing Desktop 是本机 Core 的只读工作区检视台（macOS，Electron + React 19 + TypeScript）。所有工作区、项目、状态、改动、任务与设置数据都只通过本机 Core HTTP/SSE 获取；写操作只在本机 Core 内以 job/原子命令执行，桌面端不直接读写 registry、Git 或工作区文件。

- 设计来源：`design/desktop/PRODUCT_AND_DESIGN.md` 与 8 张批准设计稿（`design/desktop/screens/`）
- 技术栈：Electron 45、React 19、TypeScript 5.9、Tailwind CSS v4、Radix Primitives、cmdk、TanStack Query / Virtual、Lezer、fast-diff、`diff`、i18next、Zod
- 入口：`src/main/index.ts`、`src/preload/index.ts`、`src/renderer/src/main.tsx`
- 仅修改 `apps/desktop/`，未改动 Rust/Core/TUI/`apps/docs`

## 快速开始

环境要求：macOS 13+、Node 24、`corepack pnpm@10.34.10`；本地 Core 可通过 `grazing serve` 运行，或使用内置 mock Core。

```bash
cd apps/desktop
corepack pnpm@10.34.10 install
corepack pnpm@10.34.10 dev            # electron-vite dev
corepack pnpm@10.34.10 build          # 生产构建到 out/
corepack pnpm@10.34.10 typecheck
corepack pnpm@10.34.10 test           # Vitest 单元测试
corepack pnpm@10.34.10 test:e2e       # 构建后运行 Playwright Electron E2E
corepack pnpm@10.34.10 verify:visual  # 真实渲染截图到 verification/screenshots/
corepack pnpm@10.34.10 verify:real-core # 仅 GET 验证真实本机 Core（需 Core 运行）
corepack pnpm@10.34.10 bench          # 冷启动 / idle RSS / 大 diff / 滚动 FPS 基准
corepack pnpm@10.34.10 bakeoff        # diff 技术栈 bake-off（Lezer + fast-diff vs CodeMirror 6 merge）
corepack pnpm@10.34.10 package:mac    # arm64 .app + ad-hoc 签名 + DMG
corepack pnpm@10.34.10 release:check  # 检查 Developer ID / 公证 / 更新 feed 环境变量
corepack pnpm@10.34.10 release:mac    # 非交互正式签名 + 公证 + DMG/ZIP（需凭据）
```

所有脚本都支持纯参数的非交互调用；`--help` 约定未启用，参数见各脚本顶部（如 `bench --runs 5 --large-runs 5 --output ...`、`verify-visual --only <name>`、`bakeoff --runs 5`）。

## 安全与进程边界

- 窗口启用 `contextIsolation`、`sandbox`、`webSecurity`，关闭 `nodeIntegration` / `webviewTag` / 新窗口；`will-navigate` / `will-redirect` 仅允许打包页面 URL；CSP 在构建时注入并禁止外部资源。
- Core token 只存在于主进程；preload 只暴露白名单 IPC 方法（`window.grazing`），IPC 参数全部经 `src/shared/schemas.ts` 的 Zod schema 校验并校验 sender。
- 渲染进程无 Node / 网络访问；Core 请求统一由主进程 `src/main/transport.ts` 发起（默认 20s 超时、128 MiB 响应上限、取消信号），事件流由 `src/main/events.ts` 解析 SSE 并在断开时按 2/4/8/15s 重连。
- 冷启动发现 Core 未运行/未注册时，主进程先探测 `/api/info`，失败后通过允许的 `grazing service start` 调用 `grazing-client` 的 service ensure，再回到只读 HTTP。
- 错误统一为 `{ error: { code, message } }`，客户端按 `code` 分支；诊断信息（复制到剪贴板）明确排除 token。
- 退出默认只关闭窗口并保留 Core；只有设置页“退出并停止 Core…”或显式 `app.quitAndStopCore` 菜单才调用 `POST /api/shutdown`。
- 自动更新默认关闭，仅打包版本且显式设置 `GRAZING_DESKTOP_AUTO_UPDATE=1` 时才会动态加载 `electron-updater` 并联网检查。

目录职责：

| 路径 | 职责 |
| --- | --- |
| `src/main/` | 窗口/安全壳、Core HTTP 传输、SSE、prefs、菜单、IPC、service ensure、updater |
| `src/preload/` | 类型化 IPC 桥（`window.grazing`） |
| `src/shared/` | 共享类型、IPC 契约、Zod 校验 schema |
| `src/renderer/src/state/` | Core 连接/重连/重同步、导航、TanStack Query、偏好、toast、活动账本 |
| `src/renderer/src/components/` | 总览、工作区详情（概览/改动/活动 Tab）、改动阅读器、向导、移除/附加/设置/命令面板等 |
| `src/renderer/src/lib/diff/` | patch 解析、Worker 解析+Lezer 高亮、词级 diff、文件树、渐进高亮 |
| `scripts/mock-core/` | 隔离 mock Core（所有写/删除/附件/设置写入验证只在 mock 上执行） |
| `scripts/` | 打包、基准、bake-off、真实渲染截图、真实 Core 只读验证 |
| `tests/` | 单元测试、Playwright E2E、真实 Core 只读 GET fixture（无 token） |

## 功能清单

- **总览**：指标条、分组工作区表、过滤/排序/折叠、键盘 roving 焦点、检查器（当前工作区、最近提交、待处理改动与预览、评分/路径复制）。
- **工作区详情**：标题/状态行/元信息、`概览 / 改动 / 活动` 三个 Tab、项目与基准分支表、待处理改动与预览、路径区、同步状态、代理工具（Orca）、移除/附加入口。
- **改动阅读器**：文件树（过滤/折叠/范围）、未暂存/已暂存/基准模式、并排/统一视图、自动换行、hunk 导航与跳转、文件内查找高亮、词级 diff（按可见配对行计算）、省略行提示、复制路径/patch、文本弹窗、二进制/超大/解析错误/空态、虚拟滚动；并排两栏在可用宽度内 `minmax(0,1fr)` 等分，长行只在各自 pane 内横向滚动（底部双轨同步、边缘渐隐、行号固定），不会撑开容器或挤出另一栏；浅色/深色主题下 gutter、旧/新行号、hunk、增删与词级高亮全部使用对应主题 token。
- **改动与专注阅读**：改动默认在详情页 `改动` Tab 内打开并保留侧栏/面包屑/头部/Tab 上下文；全屏“专注阅读”是二级操作（按钮 / `⇧⌘D` / 命令面板），`esc` 或“退出专注”返回详情改动 Tab 并还原焦点与已选文件。
- **新建与添加项目向导**：扫描目录、刷新失效提示、项目多选、意图/名称校验与分支建议、基准分支加载/重试、预览冲突阻断、任务执行日志/取消/失败返回修改、后台关闭向导、成功后刷新快照并可附加 Orca。
- **移除工作区计划**：真实 `removal-plan` 展示、未提交/未推送/未合并/分支占用/源缺失等阻断项、保留分支/强制工作树/强制分支选项、确认前重新校验与 SSE 更新提示、“查看这 2 处改动”、任务执行/取消/失败重读。
- **附加到 Orca**：防抖预览（创建/复用）、名称校验与本地记忆、可用性/失败重试、成功后 toast 动作（复制路径/切换过去）、活动记录。
- **设置**：外观（系统/浅色/深色即时生效，默认深色）、语言保存到 Core 并失败回滚/重试、减弱动态效果、恢复窗口/工作区、侧栏宽度重置、关于/数据边界、快捷键帮助、退出并停止 Core 确认。
- **命令面板与快捷键**：上下文分组（工作区/当前工作区操作/全局/改动块/文件/文件操作）、中文/英文检索、最近使用、禁用原因、IME 组合保护、`⌘1–9` 快速切换、焦点还原、菜单动作分发。
- **连接生命周期**：离线启动、诊断复制（无 token）、自动重试恢复、断连清理旧视图、重连重新拉取 snapshot、检测 Core 重启并把运行中/排队 job 标记为已中断并提示。
- **可访问性**：语义表格/树/标签页/网格、焦点管理、键盘可达、axe-core WCAG 2.1 A/AA 自动扫描（serious/critical 为 0）、对比度修正。
- **国际化与主题**：简体中文/English 全量 985+ 文案键、系统菜单语言同步、深浅色 token 与全部页面/弹窗/预览样式。

### 改动入口约定

- 默认进入详情内 `改动` Tab 的入口：详情页 `打开改动` 按钮、`改动` Tab、待处理改动文件行/预览链接、总览检查器文件/“在改动阅读器中打开”、移除弹窗“查看这 2 处改动”、设置实时预览“打开改动”、`⌘D`、菜单“打开改动”、命令面板“打开改动”。
- 二级全屏入口：改动面板右上角“专注阅读”按钮、`⇧⌘D`、命令面板“专注阅读改动”；退出：面板“退出专注”按钮或 `esc`。
- `esc` 语义：专注阅读返回详情改动 Tab；详情改动 Tab 内返回同一工作区的概览 Tab；弹窗/查找框优先关闭自身。
- 快捷键说明：`?` 打开快捷键帮助；“改动与导航”分组已列入两项。

## 验证与结果

- 完整报告：[`verification/VERIFICATION.md`](verification/VERIFICATION.md)
- 摘要：[`VERIFICATION.md`](VERIFICATION.md)
- 真实渲染截图（17 张，3024×1964）：[`verification/screenshots/`](verification/screenshots/)
- 浅色 diff 专项：split + unified、working/staged/base 状态与 axe 对比度扫描全部通过；见 `13-diff-light-split.png`、`14-diff-light-unified.png`
- 并排 split 布局断言：`04-changes-tab.png`、`05-diff-focus.png`、`13-diff-light-split.png`、`17-large-diff.png` 在 `manifest.json` 中均记录两栏等宽且完全位于 `.diff-scroll` 内、页面无横向溢出；长行截图记录每栏独立横向滚动轨道
- 布局/焦点检查：`verification/screenshots/manifest.json`
- 性能基准：[`benchmarks/results.json`](benchmarks/results.json)
- Diff bake-off：[`benchmarks/diff-bakeoff.json`](benchmarks/diff-bakeoff.json) 与 [`benchmarks/DIFF_BAKEOFF.md`](benchmarks/DIFF_BAKEOFF.md)
- 真实 Core 只读验证：[`verification/real-core-readonly.json`](verification/real-core-readonly.json)
- 打包清单：[`verification/packaging.json`](verification/packaging.json)

## 打包与发布状态

- `package:mac` 生成 `release/mac-arm64/Grazing Desktop.app`（arm64，ad-hoc hardened runtime 签名）与 `release/Grazing-Desktop-1.0.0-arm64.dmg`；执行 `codesign --verify --deep --strict` 与 `hdiutil verify` 均通过。
- 当前没有 Developer ID 证书与公证凭据，`spctl` 拒绝 ad-hoc 包属于预期；`release:check` 报告缺少 `CSC_NAME`、公证凭据、`GRAZING_DESKTOP_UPDATE_URL`。
- 正式发布待办：配置 Developer ID Application 证书、Apple 公证凭据/keychain profile、更新 feed URL；运行 `release:mac`（或 `scripts/notarize-staple.sh` 补公证/装订）并验证 `spctl`/`stapler`；配置真实更新 feed 与签名后再启用 `GRAZING_DESKTOP_AUTO_UPDATE=1`。
- App 图标源为 `build/icon.png`（1024×1024）并生成 `build/icon.icns`。

## 已知限制

- 性能硬门槛中，Electron 栈的 idle RSS 与打开大 diff 的内存增量未达标（详见验证报告）；冷启动/首屏、大 diff 首屏与滚动帧率达标。Electron 栈按决策保留，未切换 Tauri。
- Playwright 页面截图不包含 macOS 原生标题栏红绿灯；截图为内容区 1512×982@2x。
- 所有写入/破坏性流程只在隔离 mock Core 上验证；真实 Core 只执行只读 GET/SSE，并记录在案。
- 视觉截图脚本使用隔离临时 HOME，因此截图显示绝对路径且 `~/.grazing/service.json` 诊断路径一致；真实用户 HOME 下路径会显示为 `~/...`。
- 自动更新、Developer ID 签名与公证未配置；详见上文发布待办。
- VoiceOver 人工走查未在自动化环境中执行；自动 axe 扫描、键盘与焦点回归已覆盖。
