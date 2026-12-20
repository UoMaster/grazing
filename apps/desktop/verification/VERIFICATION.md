# Grazing Desktop v1 验证报告

验证时间：2026-12-20（本机 macOS）
验证对象：`apps/desktop` 最终工作区代码与打包产物
真机环境：macOS 27.3 (26C62)、Apple M4 Pro、48 GB 内存、Node v24.22.1、`corepack pnpm@10.34.10`、Electron 45.8.2、React 19.3.1、Vite 8.4.4

本报告覆盖：自动化测试、无障碍扫描、真实渲染视觉验收、真实 Core 只读验证、性能基准、diff 技术栈 bake-off、打包/签名/公证状态、老板反馈修复证据与已知缺口。

---

## 1. 结论摘要

| 项目 | 结果 |
| --- | --- |
| 单元测试（Vitest） | 3 个文件 / 18 个测试全部通过 |
| E2E（Playwright Electron） | 10 个 spec / 49 个测试全部通过（约 1.4 分钟） |
| 无障碍（axe-core WCAG 2.1 A/AA） | 关键/严重违规 0；覆盖 12+ 关键页面、弹窗与浅色 diff 全状态 |
| 浅色 diff 专项 | split/unified、working/staged/base 全状态与词级/查找高亮 token 化；旧行号暗底修复；axe 0 违规 |
| split 布局专项 | 长行被限制在各自 pane 内横向滚动，两栏等分且均在 `.diff-scroll` 内；embedded/focus、暗/浅、侧栏显隐、超大 diff 几何断言通过，页面无横向溢出 |
| 真实渲染截图 | 17 张，全部 3024×1964（1512×982@2x），已保留在 `verification/screenshots/` |
| 真实 Core 只读验证 | 通过（Core v0.11.1；3 工作区 / 8 项目；仅 GET/SSE；无写入） |
| 冷启动到首屏（中位数） | 进程启动到 `list-ready` DOM 提交 **290.86 ms**；spawn 到就绪 **400 ms**（达标 ≤1.0 s / 目标 ≤500 ms） |
| 大 diff 首屏（6,670 配对行 / 1.01 MB patch） | 点击到首行可见 **55.99 ms**（内部 DOM 提交 36.3–36.9 ms；达标 ≤200 ms） |
| 大 diff 5 秒连续滚动 | **119.71 fps**，平均 8.35 ms，p95 9.8 ms，0 长任务，0 掉帧（达标 ≥60 fps） |
| idle RSS（硬门槛 ≤300 MiB） | **465.7 MiB — 未达标**（Electron 栈地板上限，见 §6） |
| 大 diff 内存增量（目标 ≤80 MiB） | **+131.2 MiB — 未达标**（见 §6） |
| 打包 | `.app` 268.66 MiB、DMG 128.23 MiB、asar 10.78 MB；ad-hoc + hardened runtime 签名校验通过；DMG CRC 校验通过 |
| 正式发布签名/公证 | 未配置 Developer ID / 公证 / 更新 feed；`release:check` 明确报缺项；`spctl` 拒绝 ad-hoc 属预期 |

**诚实结论**：功能、交互、视觉对齐、自动测试、无障碍自动扫描、真实 Core 只读链路、冷启动、大 diff 首屏与滚动性能全部通过；Electron 栈的 idle RSS 与打开大 diff 的内存增量仍不满足设计硬门槛（`≤300 MiB` / `≤80 MiB`），这是按决策保留 Electron 栈后的真实缺口，未做任何数据粉饰。

---

## 2. 自动化测试

### 2.1 单元测试

命令：`corepack pnpm@10.34.10 test`（Vitest，3 个文件，18 个测试，约 0.15 s）

覆盖：patch 解析/高亮与 13k 行大 patch 性能回归、词级 diff/文件树/分组/阻断项/job 参数/格式化/命令过滤/IME 等逻辑、i18n 中英文 key 对等与静态 key 扫描。

### 2.2 Playwright Electron E2E

命令：`corepack pnpm@10.34.10 test:e2e`（先 `electron-vite build` 再运行）

| spec | 数量 | 覆盖要点 |
| --- | --- | --- |
| `overview.spec.ts` | 7 | 真实 fixture 指标/表格/检查器、过滤排序、侧栏键盘筛选、roving 行导航、复制路径、局部状态错误/告警、空快照 |
| `diff.spec.ts` | 7 | 并排 diff 树/hunk/省略行、模式切换与每模式选择、筛选与树键盘导航、hunk 跳转/查找/换行/统一视图/复制/文本弹窗、二进制/超大/错误重试、命令面板上下文与空态、**split 双栏等宽/不溢出/双轨横向滚动同步/专注模式/侧栏显隐/统一视图无溢出** |
| `changes-flow.spec.ts`（新增） | 3 | 改动默认在详情 Tab 内打开并保留壳层；专注阅读二级进入/退出、状态保持与焦点还原；`⌘D` / `⇧⌘D` / 命令面板 / 总览入口默认路由与快捷键帮助 |
| `wizard.spec.ts` | 5 | 四步创建成功（含 attach 后置）、扫描刷新/分支错误重试/预览冲突、失败任务/取消/后台关闭、添加项目、添加冲突 |
| `remove.spec.ts` | 8 | 阻断计划与安全初始焦点、保留/强制选项联动、未推送/分支占用/源缺失、确认前重新校验与 SSE 更新提示、真实移除 job 与参数、查看待处理改动入口、失败重读、取消确认 |
| `attach.spec.ts` | 3 | 预览刷新/复制路径/切换过去动作、复用预览与失败重试/open 失败、Orca 不可用原因与命令面板禁用原因 |
| `settings.spec.ts` | 5 | 主题/动态效果/恢复窗口即时生效并持久化、语言 PUT Core/菜单切换/失败回滚重试、侧栏宽度重置/退出确认/代理工具刷新/快捷键帮助/关于、断连时设置可用与语言禁用、重启恢复主题/语言/侧栏/上次工作区 |
| `palette.spec.ts` | 4 | 上下文分组/中英文过滤/最近使用/空态、键盘导航与 `⌘1–9`、焦点还原/菜单动作/IME 组合、全局快捷键/输入保护/快捷键帮助/斜杠聚焦 |
| `lifecycle.spec.ts` | 3 | 启动断连诊断复制（无 token）/ensure 失败/自动恢复、断连清空陈旧视图并自动重同步、Core 重启识别与运行中 job 已中断提示 |
| `a11y.spec.ts` | 4 | axe-core 扫描总览、详情、详情内改动 Tab、命令面板、设置、快捷键弹窗、向导、移除、附加、断连、浅色主题；新增浅色 diff split/unified/working/base/空态 staged 的 gutter 计算样式与对比度断言 |

注：验证过程中临时调试 spec 已删除，最终仓库只保留上述 10 个正式 spec。

### 2.3 无障碍

- 规则集：`wcag2a`、`wcag2aa`、`wcag21a`、`wcag21aa`（禁用 `region` 地标规则），以 critical / serious 为阻断阈值。
- 修复记录：对比度 token（`--text-4` 深/浅色、浅色 `--text-3`、`--diff-add-text`/`--diff-del-text` 浅色加深、diff 词级/查找高亮底色、注释 token、keycap）、`label-content-name-mismatch`（移除工具栏/树/代码格上覆盖可见文本的 `aria-label`）、快捷键滚动区域 `tabIndex`。
- 模态/弹窗焦点陷阱、焦点归还、安全初始焦点（移除计划取消聚焦、附加名称输入聚焦、向导目录聚焦）等由 E2E 断言覆盖。
- 未执行 VoiceOver 人工走查（环境限制），列为后续人工项。

---

## 3. 真实渲染视觉验收

脚本：`node scripts/verify-visual.mjs`（`corepack pnpm@10.34.10 verify:visual`）
输出：`verification/screenshots/`（17 张 3024×1964 PNG）与 `verification/screenshots/manifest.json`

- 通过 CDP `Emulation.setDeviceMetricsOverride` 强制 1512×982 @2x，全部截图尺寸一致。
- 使用隔离临时 HOME + mock Core（fixture 来自真实 Core 只读 GET 录制），因此截图显示绝对路径且诊断行显示 `~/.grazing/service.json`；真实用户 HOME 下路径会按 home 缩写。
- 页面截图不包含 macOS 原生标题栏红绿灯（OS chrome 不在页面视口内）。

| 截图 | 内容 | 验收结论 |
| --- | --- | --- |
| `01-overview-dark.png` | 深色总览（指标、分组表、检查器、侧栏） | 与设计稿 01 结构/密度/层级一致 |
| `02-workspace-detail.png` | 工作区详情（概览 Tab、项目表、待处理改动预览、右侧栏） | 标题/meta/Tab/项目区同一 32px 左基线（修复后） |
| `03-workspace-activity.png` | 详情内活动 Tab（空态） | 对齐/留白正常 |
| `04-changes-tab.png` | **默认改动**：详情 Tab 内嵌改动阅读器，保留侧栏/面包屑/头部/Tab；面板右上有“专注阅读”按钮 | 新交互主证据；面板与头部/Tab 同 32px 基线；重截后实测两栏 460+460px 位于 559–1479，容器/页面无横向溢出（短行无横向滚动轨道） |
| `05-diff-focus.png` | **专注阅读**二级全屏模式（隐藏侧栏，面包屑“专注阅读”，模式栏“退出专注”） | 新交互主证据；模式/文件保持；重截后实测两栏 617+617px 位于 278–1512（隐藏侧栏），无横向溢出 |
| `06-changes-tab-returned.png` | `esc` 退出专注返回详情改动 Tab | 侧栏/头部/Tab/所选文件恢复，焦点环显示在“专注阅读”按钮（`focusRestored: "专注阅读"`） |
| `07-changes-unified-find.png` | 详情内改动 Tab 的统一视图 + 文件内查找 | 面板内布局/高亮/计数正常 |
| `08-palette.png` | 详情背景上的命令面板 | 分组/计数/快捷键与设计稿 05 一致 |
| `09-create-wizard.png` | 创建向导预览与确认 | 与设计稿 04 一致 |
| `10-remove-dialog.png` | 移除计划（阻断态、选项、阻断原因） | 与设计稿 06 一致 |
| `11-attach-orca.png` | 附加到 Orca 弹窗（创建预览） | 名称校验/预览/按钮状态正常 |
| `12-settings-light.png` | 浅色设置页（主题卡片、实时预览、数据边界） | 与设计稿 07 一致 |
| `13-diff-light-split.png` | **浅色并排 diff**（`nuxt.config.ts`：3 hunk、省略条、删除/新增/上下文、词级新增高亮、长行） | 浅色 gutter/hunk/省略条/增删行全部使用浅色 token；旧/新行号可读，axe 0 违规；重截后两栏 460+460px 均完整在 559–1479 内，长行在各自 pane 内裁剪+边缘渐隐，底部左右双轨（clientWidth 460 / scrollWidth 826）同步滚动 |
| `14-diff-light-unified.png` | **浅色统一视图**（`zhilin-agent/.env.example`，复现老板反馈场景） | 上下文与新增行的旧/新行号列均为浅色 gutter（`rgb(238,242,236)` / 绿 tint）；无暗色行号底残留；axe 0 违规 |
| `15-overview-light.png` | 浅色总览 | 浅色 token 对比度/层级正常 |
| `16-disconnected.png` | 深色断连页（诊断信息、复制、启动 Core 并重试、自动重试说明） | 与设计稿 08 一致；显示 `~/.grazing/service.json`、无 token |
| `17-large-diff.png` | 合成 20 文件 / 6,670 配对行大 diff（详情内改动 Tab，长行） | 重截后两栏 460+460px 均完整在 559–1479 内，右栏不再被挤出；底部左右双轨（clientWidth 460 / scrollWidth 660）同步滚动；文件树 20 文件正常 |

### 3.1 老板反馈修复证据：详情 Tab 栏左对齐

- 定位：`.wd-tabs-wrap` 只有 `margin-top: 11px; border-bottom`，缺少与 `.wd-head`（`padding: 16px 32px 0`）及 `.wd-body`（`padding: 14px 32px`）一致的水平内缩；导致 Tab 与下划线起始于内容区左边界（CSS x=248px），而标题/meta/项目区在 x=280px。
- 修复：`src/renderer/src/styles/extra.css` 将 `.wd-tabs-wrap` 改为 `margin: 11px 32px 0;`（保留 `border-bottom` 与 `gap`），使 Tab、激活下划线与 Tab 栏分隔线均内缩 32px，右侧同样留 32px。
- 修复后 `verification/screenshots/manifest.json` 的页面实测（CSS px）：
  - `titleLeft = 280`，`tabsLeft = 280`，`titleTabsDeltaPx = 0`
  - `tabsRight = 1480`（视口 1512，右内缩 32）
  - `tabsWrapMargin = { margin-left: 32px, margin-right: 32px, margin-top: 11px }`
  - `.wd-head` 内容左边界亦为 280（248 侧栏 + 32）
- 修复前证据：原截图/渲染中 Tab 起点贴侧栏（2x 像素 x=496）；修复后截图 `02-workspace-detail.png`、`04-changes-tab.png` 中 Tab 起点 2x 像素 x=560，与标题/meta/项目区同基线。
- 同时为 Workspace 详情面包屑补上分组段（`总览 > mindengine > 升级云端浏览器功能`），与设计稿 02 对齐。

### 3.2 老板反馈复核：侧栏选中项内缩/圆角/强调条

- 对比设计稿 `design/desktop/screens/02-workspace-detail.png` 与当前 `verification/screenshots/02-workspace-detail.png`（同 3024×1964）选中行背景像素包围盒：两者一致（2x 像素 x=16..477，y=300..411），即 CSS 左/右内缩 8px、圆角与高度一致。
- 计算样式与 `manifest.json` 记录：`.ws-row.active`：`margin-left/right: 8px`、`border-radius: 6px`、`padding-left: 10px`；强调条 `::before`：宽 2px、颜色 `rgb(168, 217, 139)`、`top/bottom: 10px`、`border-radius: 1px`，与设计稿一致。
- 结论：侧栏选中项内缩、圆角与强调条无需修改；已保留自动检查项在 `manifest.json` 中防止回归。

### 3.3 交互调整：改动进入详情 Tab，专注阅读作为二级操作

- `WorkspaceTab` 扩展为 `overview | changes | activity`，持久化 schema 同步；`WorkspaceView` 增加 `changes` Tab 内容并内嵌 `DiffView`（保留侧栏、面包屑、头部、状态行、Tab 栏）。
- 默认进入详情内 `改动` Tab 的入口全部切换为 `openWorkspaceChanges`：详情头部“打开改动”、`改动` Tab、待处理改动文件行/预览“在改动阅读器中打开”、总览检查器文件与入口、移除弹窗“查看这 2 处改动”、设置预览“打开改动”、`⌘D`、菜单“打开改动”、命令面板“打开改动”。
- 全屏 `DiffView`（`openDiff`）保留为二级操作：
  - 详情改动面板右上角“专注阅读”按钮；`⇧⌘D` 快捷键；命令面板“专注阅读改动”。
  - 专注模式隐藏侧栏（可由工具栏显隐切换）、面包屑显示“专注阅读”、提供“退出专注”按钮。
  - 退出方式：`esc` 或“退出专注”按钮；返回详情 `改动` Tab，保留当前模式与所选文件，焦点在重新挂载后回到“专注阅读”按钮（`manifest.json` 的 `focusRestored` 为 `专注阅读`，截图 06 可见焦点环）。
  - 详情内嵌 `改动` Tab 按 `esc` 返回同工作区详情 `概览` Tab（不跳回全局总览）。
- 修复过程中发现并解决：Radix Tabs 默认 `activationMode="automatic"` 会在弹窗关闭归还焦点到旧 Tab 触发器时重新触发 `onValueChange('overview')`，导致命令面板执行“打开改动”后被旧 Tab 抢回；改为 `activationMode="manual"`，并补了回归测试。
- 快捷键帮助/文案/英文文案同步更新（`--changed interactions / shortcuts`）。

### 3.4 老板反馈修复：浅色模式 diff 行号/gutter 残留暗色

- 复现：浅色主题下 `zhilin-agent/.env.example` 统一视图（以及所有 unified 上下文行），旧行号列背景是 `rgb(12, 16, 14)`（`#0c100e` 深色），深色数字压深底几乎不可读；新行号列正常浅色。根因：`.unified-row.side.context .ln.old-ln { background: #0c100e }`（特异性 0,5,0）高于 `.theme-light .unified-row.side .ln`（0,4,0），浅色覆盖未生效；同时 split/unified 的 add/del gutter 与 hunk/omit 背景使用了硬编码 `#f6e9ea/#e7f3eb/#f1f4f0/#f4f6f2`，未统一走浅色 token。
- 修复（`src/renderer/src/styles/tokens.css`、`extra.css`、`diff.css`）：
  - 浅色 unified 旧/新行号：上下文行统一 `background: var(--bg-gutter); color: var(--text-3)`（显式补 `.theme-light .unified-row.side.context .ln.old-ln` 更高特异性规则，并给 add/del 的 `.ln.old-ln` 同等覆盖）；add 行 `var(--diff-add-gutter)` + `var(--diff-add-text)`，del 行 `var(--diff-del-gutter)` + `var(--diff-del-text)`。
  - 浅色 split：上下文 `var(--bg-gutter)`、add `var(--diff-add-gutter)`、del `var(--diff-del-gutter)`、blank `var(--bg-surface-2)`；代码文字 `var(--text)`、注释 `var(--text-3)`。
  - hunk/省略/列头/查找栏：`var(--bg-surface-2)`/`var(--bg-code)`/`var(--border-soft)`；查找高亮新增并改用 `--diff-find-bg/--diff-find-ring/--diff-find-current/--diff-find-current-fg`（深/浅两套 token）；词级高亮底色继续使用 `--diff-add-word`/`--diff-del-word`，描边改为 `--diff-add-gutter`/`--diff-del-gutter`。
  - 对比度：浅色 `--diff-add-text` 从 `#217548` 加深为 `#1b6a40`，`--diff-del-text` 从 `#b4323a` 加深为 `#a32a31`。gutter 上合成背景对比度由 add **4.13** / del **4.35** 提升为 add **4.81** / del **5.13**；词级高亮上 add **5.05** / del **5.44**；行背景上与内容区上均 ≥5.4。
- 验证：
  - `verification/screenshots/manifest.json` 实测：`lightDiffSplit` 中 context `rgb(238,242,236)`、del `rgba(180,50,58,0.12)`、add `rgba(38,132,82,0.14)`、hunk `rgb(240,243,238)`、omit `rgb(244,246,242)`，`darkOpaqueLn: 0`；`lightDiffUnified` 中 `contextOldBg=contextNewBg=rgb(238,242,236)`、`contextOldColor=rgb(85,98,91)`、`addOldBg=addNewBg=rgba(38,132,82,0.14)`、`addColor=rgb(27,106,64)`，`darkOpaqueLn: 0`。脚本对暗色不透明行号底做硬失败断言。
  - 新增 E2E `a11y.spec.ts` 第 4 个测试：浅色下检查 split（nuxt.config.ts 删除/新增/上下文/hunk/省略/词级）与 unified（`.env.example`、模式切到基准、已暂存空态、回未暂存）行号/gutter 计算样式，并用 axe-core 扫描全部状态；结果 0 critical/serious（修复过程中 axe 捕获浅色新增行号对比度 4.13，删除行号按同公式计算为 4.35，均已通过加深 token 修复）。
  - 新增真实渲染截图：`verification/screenshots/13-diff-light-split.png`（浅色并排，含删除/新增/上下文/hunk/省略）与 `14-diff-light-unified.png`（浅色统一视图 `zhilin-agent/.env.example`，旧/新行号均浅色背景）；逐屏检查确认无暗色残留、层级/圆角/对齐正常。

### 3.5 老板反馈修复：并排（split）diff 长行撑开两栏

- 现象：验收 `13-diff-light-split.png`（nuxt.config.ts）与 `17-large-diff.png`（session-manager.ts）时，左侧代码 pane 被长行撑宽，右侧 pane 被推到容器/视口外只露一小条；短行 `04-changes-tab.png` 两栏看似正常。
- 根因：`DiffVirtual` 为横向滚动把 `.diff-canvas` 的内联宽度设为 `maxLineLength * 14.5 + 160`（整块 canvas 横向滚动），`.code-row` 的 `grid-template-columns: 1fr 1fr` 在这块超宽 canvas 上各占一半，左侧 pane 随最长行一起膨胀，右侧 pane 起点被推到可见区域之外；`1fr` 也缺少 `minmax(0,1fr)` 的最小内容保护。
- 修复：
  - 取消 canvas 横向撑宽：`.diff-canvas` 固定 `width:100%`，`.diff-scroll` 仅纵向滚动 (`overflow-y:auto; overflow-x:hidden`)；`.code-row` 与 `.df-cols` 改为 `grid-template-columns: minmax(0,1fr) minmax(0,1fr)`，`.side`/`.unified-row.side`/`.code-text` 全部 `min-width:0`，两栏严格按容器可用宽度等分。
  - 长行只在各自 pane 内横向滚动：`DiffCodeRow` 在 `.code-text` 内增加 `.code-inner` 包裹高亮内容；新增 `src/renderer/src/lib/diff/measureWidth.ts` 对每份 patch 用 canvas `measureText` 测量实际 12px 等宽字体最大行宽（按 CJK/制表符加权预选 24 条最长候选，仅执行一次并缓存于 `useMemo`）。
  - `DiffVirtual` 新增 `.diff-virtual` 包装与底部 `.diff-hscroll`：split 渲染左右两条原生横向滚动轨道（`clientWidth` 各等于 pane 宽度，内部 spacer 宽度 = 文本宽 + 36px 余量 + gutter），仅在确实溢出时出现；共享 `--diff-hscroll` CSS 变量同步平移两栏 `.code-inner`（`translateX(-offset)`），行号 gutter 固定；任一轨道滚动/触控板 `deltaX`/`Shift+滚轮` 都会同步另一条轨道，统一视图使用单条全宽轨道与同一机制；`wrap` 模式隐藏轨道并禁用 transform；切换文件/模式/视图时重置偏移并清除 `data-hscroll`。
  - 边缘渐隐保留右侧 mask 渐变；当 `data-hscroll="true"` 时额外叠加左侧 12px 渐隐，长行不会硬切；`.code-text.wrap .code-inner` 恢复正常换行且无横向位移。
  - 新增中英文 `diff.horizontalScrollLeft/Right/Unified` 无障碍标签（轨道 `tabIndex=0` 可键盘滚动）。
- 验证证据（`verification/screenshots/manifest.json`，均已写入自动硬断言，不满足会直接使 `verify:visual` 失败）：
  - `splitLayoutChangesTab`（04，暗色、短行）：`.diff-scroll` 559–1479（宽 920）= `scrollWidth 920`；两栏 460/460px（559–1019、1019–1479）；页面 `docScrollWidth = docClientWidth = 1512`；无溢出故 `tracks: []`。
  - `splitLayoutFocus`（05，专注模式、隐藏侧栏）：`.diff-scroll` 278–1512（宽 1234）；两栏 617/617px；页面无横向溢出。
  - `splitLayoutLightSplit`（13，浅色、nuxt.config 长行）：两栏 460/460px 完全位于 559–1479 内；`tracks` 2 条，`clientWidth 460 / scrollWidth 826`；`.diff-scroll` 内容宽 920 = 可视宽 920。
  - `splitLayoutLargeDiff`（17，暗色、6,670 配对行长行）：两栏 460/460px 完全位于 559–1479 内；`tracks` 2 条，`clientWidth 460 / scrollWidth 660`；仅 51 个虚拟可见行。
  - `unifiedNoPageOverflow`（14，浅色统一视图）：页面 `docScrollWidth = docClientWidth = 1512`，无溢出。
- 回归测试：`diff.spec.ts` 新增 "keeps split panes equal inside the viewport and syncs per-pane horizontal scrolling"：断言 embedded/focus、侧栏显示/隐藏（`Meta+\`）下两栏等宽且边界在 `.diff-scroll` 内、`scrollWidth <= clientWidth`、页面无横向溢出；断言存在真实长行溢出且 split 双轨 `scrollWidth > clientWidth`；滚动第一轨后断言 `--diff-hscroll = 120px`、第二轨同步 `120`、`.code-inner` `matrix(..., -120, 0)`；横向滚轮增加偏移并保持双轨同步；并临时隐藏 `.file-tree` 验证无文件树时两栏仍等分且不溢出（当前 diff 阅读器默认恒显示文件树，无独立开关）；切到统一视图后无横向溢出。全部 49 个 E2E 测试通过。
- 截图复检：重截并逐张查看 `04-changes-tab.png`、`13-diff-light-split.png`、`17-large-diff.png`：左右两栏均完整在视口内、等宽、长行在各自 pane 内裁剪渐隐，底部双横向滚动条分别在两栏下方对齐；`05-diff-focus.png` 专注模式同样两栏完整。

---

## 4. 真实 Core 只读验证

脚本：`node scripts/verify-real-core.mjs`（`corepack pnpm@10.34.10 verify:real-core`）
结果：`verification/real-core-readonly.json`

- 使用打包后的 `Grazing Desktop.app` 连接真实本机 Core（`~/.grazing/service.json`，Core v0.11.1），隔离 `GRAZING_DESKTOP_USER_DATA` 临时目录。
- 仅发出 GET/SSE：`/api/info`、`/api/snapshot`、`/api/usage`、`/api/settings`、`/api/agent-tools`、`/api/jobs`、`/api/workspaces/:id/status`、`/api/workspaces/:id/diff`、`/api/workspaces/:id/diff/patch`；未触发任何 POST/PUT/shutdown/job。
- 实际观测：总览标题“总览”、3 个工作区、8 个项目行、`Core v0.11.1 已连接`；打开第一个工作区详情显示 3 个项目、3 个 Tab；切换详情内 `改动` Tab 显示嵌入 diff（`changesEmbedded: 1`、侧栏可见、`web-table-ssr / appConfig.ts TypeScript +2 −5`、2 个文件树项）；无 page error。
- 所有创建/添加/移除/附加/设置写入/取消等破坏性流程均只在隔离 mock Core 上验证；真实 Core fixture 录制也只包含 GET 响应（`tests/fixtures/core-real.json`，无 token）。
- 诊断信息排除 token 已由 `lifecycle.spec.ts` 在断连场景断言。

---

## 5. Diff 技术栈 bake-off

脚本：`node scripts/diff-bakeoff.mjs`（`corepack pnpm@10.34.10 bakeoff`）
结果：`benchmarks/diff-bakeoff.json`、报告：`benchmarks/DIFF_BAKEOFF.md`

| 语料 | patch 大小 / 行 | 我们的解析+高亮中位数（Node） | 词级 diff 40 配对行 | CM6 MergeView 创建中位数（jsdom，无布局/绘制） |
| --- | --- | --- | --- | --- |
| 真实 fixture `appConfig.ts` | 480 B / 11 行 | 0.40 ms | 0.001 ms（2 行） | 1.79 ms |
| 真实 fixture `nuxt.config.ts` | 1,532 B / 29 行 | 0.52 ms | 0.001 ms（1 行） | 2.18 ms |
| 合成 `module-01.ts` | 18,118 B / 176 行 | 6.21 ms | 0.010 ms | 3.28 ms |
| 合成 `session-manager.ts` | 1,014,119 B / 6,671 行（6,670 配对） | 181.54 ms（parse 1.83 ms + highlight 182.51 ms） | 0.013 ms | 4.26 ms（jsdom 无真实布局/绘制，仅指示值） |

- 依赖原始磁盘体积：我们的 diff 栈（Lezer 9 语言 + @lezer/highlight + fast-diff + diff + TanStack Virtual）2.53 MiB；CodeMirror 6 merge 栈（merge/state/view/language/lang-javascript 等）2.17 MiB（两者重叠 Lezer 约 1.92 MiB，仅作量级参考）。
- 决策：保留自研只读阅读器（Lezer + fast-diff + diff + TanStack Virtual）。原因：需要文件树、hunk 导航、省略行提示、文件内查找、只对可见配对行做词级高亮、精确设计 token 与虚拟滚动；解析/高亮已移入 Worker，并对大 patch 走“先解析渲染、后台渐进高亮”，首屏 53 ms；CM6 MergeView 在 jsdom 中不执行真实布局/绘制，无法代表浏览器首屏与设计定制成本。
- 局限：CM6 计时为 jsdom 指示值，不是完整浏览器基准；若未来切换栈，应补一轮真实浏览器内 CM6 首屏/滚动/内存对照。

---

## 6. 性能基准

脚本：`node scripts/bench.mjs`（`corepack pnpm@10.34.10 bench`），5 次中位数，真机 M4 Pro / 48 GB / macOS 27.3；结果：`benchmarks/results.json`

| 指标 | 设计门槛 / 目标 | 实测（5 次中位数） | 状态 |
| --- | --- | --- | --- |
| 冷启动到首屏可交互（进程启动 → `list-ready` DOM 提交） | 硬门槛 ≤1.0 s；目标 ≤500 ms | **290.86 ms**（window ready 194.86 ms；spawn→ready 400 ms） | 达标 |
| idle RSS（首屏后静置 ~3.3 s，主进程树 RSS 中位数） | 硬门槛 ≤300 MiB | **465.7 MiB**（主进程 ~170 MiB + renderer ~165 MiB + 两个 helper ~87/44.5 MiB，4 进程） | **未达标** |
| 大 diff 首屏（1,014,119 B，6,670 配对行，点击“打开改动”到首行可见） | ≤200 ms | **55.99 ms**（页面内 DOM 提交 36.3–36.9 ms；parse ~3 ms；后台高亮在首屏后完成） | 达标 |
| 大 diff 5 秒连续滚动 FPS（rAF 统计） | ≥60 fps（120Hz 屏目标 100+） | **119.71 fps**（平均帧 8.35 ms，p95 9.8 ms，p99 10.3 ms，最大 16.6 ms，>25ms 0 帧，长任务 0，最多 51 个可见行/共 6,671 行） | 达标 |
| 大 diff 内存增量（总览 RSS → 打开大 diff 后 RSS） | ≤80 MiB | **+131.2 MiB**（486.0 → 617.5 MiB；滚动 5 s 后 722.7 MiB） | **未达标** |
| `.app` 体积 | 基线 275 MiB | **268.66 MiB**（281,706,496 B） | 优于基线 |
| DMG 体积 | — | **128.23 MiB**（134,461,542 B） | — |
| `app.asar` 体积 | — | **10.78 MB**（11,298,468 B） | — |
| 初始 renderer JS / CSS | — | 1,755,758 B（约 1.67 MiB）/ 153,564 B（约 150 KiB）；Worker 488,397 B；懒加载块见 `results.json` | — |

补充观察：

- 冷启动第 1 次在新签名打包后首次由 LaunchServices 启动时出现 `spawn→ready` 1,967 ms 的一次性系统校验延迟（其 `processStart→ready` 仍为 313.74 ms）；第 2–5 次 spawn→ready 为 363–405 ms，中位数 400 ms。设计口径的进程启动→首屏 5 次中位数 290.86 ms 达标。
- 滚动基准为 5 秒内从大 diff 12% 扫到 72%（约 8.8 万 px）的连续滚动；窗口保持前台/置顶，120Hz 显示器下接近满帧。
- 已实施的内存/启动优化：
  1. 仅主进程实际需要的 `zod`、`electron-updater` 保留在 `dependencies`，其余渲染依赖移至 `devDependencies` 由 Vite 打包；`.app` 从 328.4 MB 降到 268.6 MiB，asar 从 ~55 MiB 降到 10.78 MB。
  2. 次要视图/弹窗（设置、向导、移除、附加、快捷键）按需懒加载；初始 renderer JS 从 2.42 MB 降到 1.75 MB；CommandPalette/DiffView 保持预加载避免首次按键竞争。
  3. Worker 不可用时的 Lezer 回退改为动态 import，把全部 Lezer 解析器移出初始 bundle；`electron-updater` 改为仅显式启用时动态导入。
  4. 大 patch 渐进高亮：主线程先解析（~3 ms）并立即渲染未着色行，Worker 后台完成语法高亮后局部更新；首屏从 ~800 ms 降到 56 ms。
  5. 初始空闲高亮时内存由约 481 MiB 降到 465.7 MiB，大 diff 增量仍为 +131.2 MiB；Electron 45 主进程/多进程基线本身约 421 MiB（同机对 baseline `.app` 直接启动 3.5 s 后 `ps` 树实测：主 168 + helper 77 + 44 + renderer 132 = 421 MiB），因此 300 MiB 硬门槛在 Electron 栈上无法通过，需按设计稿评估 Tauri 2/WKWebView 或更深的内存策略。
  6. 5 MB patch 流式解析/分片与逐视口 token 裁剪尚未实现；当前大 diff 仍会把完整解析结果与 token 保活在查询缓存，滚动期间 V8 堆继续增长（滚动后 722.7 MiB），是后续优化重点。

---

## 7. 打包、签名与发布状态

清单：`verification/packaging.json`；命令：`corepack pnpm@10.34.10 package:mac`

- 产物：`release/mac-arm64/Grazing Desktop.app`（arm64，bundle id `com.grazing.desktop`，版本 1.0.0，最低系统 13.0，图标 `build/icon.icns`）；`release/Grazing-Desktop-1.0.0-arm64.dmg`。
- 校验：
  - `codesign --verify --deep --strict --verbose=2`：通过（valid on disk / satisfies Designated Requirement）。
  - 签名：`Signature=adhoc`、`flags=0x10002(adhoc,runtime)`、hardened runtime 已启用；`TeamIdentifier=not set`。
  - `hdiutil verify`：DMG 校验和 VALID。
  - `spctl -a -vv --type execute`：`rejected`（ad-hoc 且未公证，属预期；非发布包）。
- 图标：`build/icon.png`（1024×1024）与 `build/icon.icns`（由 10 尺寸 iconset 生成）。
- 正式发布脚本：`scripts/release-mac.mjs`（Developer ID + notarize + DMG/ZIP + `codesign --verify` / `stapler validate` / `spctl`）、`scripts/notarize-staple.sh`（非交互提交/装订/验证）、`release:check` 环境检查。
- **发布待办（阻塞正式分发）**：
  1. 配置 `CSC_NAME`（Developer ID Application 证书）与 Apple 公证凭据（`APPLE_ID`+`APPLE_APP_SPECIFIC_PASSWORD`+`APPLE_TEAM_ID` 或 API Key 或 `APPLE_KEYCHAIN_PROFILE`）。
  2. 配置更新 feed `GRAZING_DESKTOP_UPDATE_URL`，决定自动更新启用策略（当前默认关闭，仅 `GRAZING_DESKTOP_AUTO_UPDATE=1` 且打包版检查）。
  3. 运行 `release:mac` 并验证 `spctl`/`stapler`/`codesign`；当前 `release:check` 返回 `ready: false`。

---

## 8. 已知缺口、偏差与后续建议

1. **性能硬门槛未过**：idle RSS（465.7 vs ≤300 MiB）与大 diff 内存增量（+131.2 vs ≤80 MiB）未达标，已在 §6 给出同机基线对照与优化记录；若继续 Electron 栈，需要更深的内存治理（逐视口 token/流式解析/Worker 退出与堆裁剪），或按设计稿评估 Tauri 2 栈。本次未擅自切换技术栈。
2. **真实 Core 写操作未验证**：按要求写/删除/附件/设置 PUT/取消等只在隔离 mock Core 上验证；真实 Core 仅做只读 GET/SSE 验证。
3. **截图限制**：页面截图不含 macOS 原生标题栏红绿灯；视觉验收使用隔离临时 HOME 导致截图显示绝对路径；原生菜单栏截图未包含。
4. **无障碍人工项**：未执行 VoiceOver 实测；自动 axe 扫描（wcag2a/aa/21a/21aa，排除 region）无 critical/serious 违规。
5. **Diff bake-off 局限**：CM6 侧在 jsdom 中测量创建时间，未做真实 Chromium 首屏/滚动/内存对比；自定义阅读器在 6,670 行场景已由应用基准验证（55.99 ms / 119.71 fps）。
6. **正式签名/公证/自动更新**：尚未配置，需按 §7 待办完成；当前仅 ad-hoc 本地包，`spctl` 拒绝属预期。
7. **平台范围**：本轮仅在 macOS arm64 真机验证；Windows/Linux 未验证（`scripts/check-windows.sh` 仅做 Core crate 编译检查通过，未产生桌面端 Windows 包）。
8. **交互细节**：专注模式默认隐藏侧栏，可通过工具栏显隐侧栏；`⌘D` 默认进入详情改动 Tab（不再直接全屏），`⇧⌘D` 进入专注阅读；历史持久化的 `diff` 视图恢复时仍优先恢复专注视图，`esc` 可回到详情改动 Tab。
