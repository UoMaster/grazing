# grazing TUI 规范

本规范是 `crates/grazing-tui` 与 `apps/docs` 中 TUI 模拟的唯一视觉与交互标准。新增界面、浮层、组件或文案前，先对照本文件；`apps/docs/src/tui-demo` 的演示必须与真实 TUI 使用同一套 token、尺寸、纵向节奏和文案。

实现入口：

- 尺寸、宽度档位、纵向节奏与弹窗高度公式：[`crates/grazing-tui/src/ui/design.rs`](crates/grazing-tui/src/ui/design.rs)
- 语义 token 与控件样式：[`crates/grazing-tui/src/theme.rs`](crates/grazing-tui/src/theme.rs)
- 基础 widget：[`crates/grazing-tui/src/ui/widgets.rs`](crates/grazing-tui/src/ui/widgets.rs)
- 弹窗框架、hints 与按钮：[`crates/grazing-tui/src/ui/modal.rs`](crates/grazing-tui/src/ui/modal.rs)
- 整屏快照测试与布局断言：[`crates/grazing-tui/src/ui/tests/snapshots.rs`](crates/grazing-tui/src/ui/tests/snapshots.rs)、[`crates/grazing-tui/src/ui/tests/layout.rs`](crates/grazing-tui/src/ui/tests/layout.rs)
- 人工审阅过的整屏 golden：[`crates/grazing-tui/tests/snapshots/`](crates/grazing-tui/tests/snapshots)
- 审计记录：[`UI_AUDIT.md`](UI_AUDIT.md)

## 1. 设计原则

1. **克制**：像一本排版讲究的技术手册，不像仪表盘。默认只用背景层次、细线、字重和留白组织信息；装饰、强调色和高亮块只在表达焦点、主操作、危险或状态时出现。
2. **一致**：同一语义在所有界面使用同一个 token、同一种间距和同一种文字语气。禁止在页面代码里直接拿 `overlay0`、`surface1` 等原始主题槽位或随手写尺寸数字。
3. **节奏**：所有内容落在可预测的横纵网格上：主视图左右页边距 2 格，侧栏左右内边距 1 格，弹窗边框内横向至少 2 格、纵向 1 格。任何两个层级之间必须有明确留白，禁止内容直接贴住边框、分隔线或 footer。
4. **构图与层级**：一级导航（视图 tabs）必须是轻量文本 + 下划线焦点；二级控件（diff 模式）是安静的分段控件；两者不得使用同一种实心色块上下相贴。每个区域只有一个视觉焦点，主内容、辅助信息、操作按钮的权重依次递减。
5. **响应感**：键盘焦点、hover、toggle、按钮按下、加载与 toast 都要即时可见，且不闪烁、不抖动。hover 永远弱于键盘选中。
6. **信息优先**：颜色不能是唯一信息载体。状态必须同时有符号（`●`/`○`、`✓`/`✕`、`!`）、文字或数值；单色模式下焦点靠下划线、字重、`▸` 与 `●/○` 表达。
7. **一个界面一个主强调色**：主强调色只用于当前 tab、主按钮、焦点边框、当前分组/标题和少量 `AGENTS` 标记；危险操作用危险色替换强调色，警告、成功、信息色只表达对应语义。

## 2. 间距与网格

所有尺寸以字符格为单位，集中定义在 `ui/design.rs`：

| 项 | 值 | 说明 |
| --- | --- | --- |
| 最小终端 | `40 × 8` | 小于此尺寸只显示居中保护提示与当前尺寸 |
| 主视图页边距 `PAGE_PAD` | 2 | overview/changes/activity 与主区域 footer 内容左右各 2 格；tabs 文本与页面内容左边对齐，右侧摘要/按钮右边界对齐 |
| 侧栏内边距 `SIDEBAR_PAD` | 1 | 侧栏标题、筛选、分组、行、底部信息左右各 1 格；顶部品牌与侧栏标题同列 |
| tabs 与内容间距 `CHROME_GAP` | 1 | tabs 行下方固定 1 行空白再进入视图内容 |
| 区块间距 `SECTION_GAP` | 1 | 页面标题/表头区块与分隔线、表格与详情块之间固定 1 行空白 |
| 弹窗外边距 | 左右 4 / 上下 2 | 弹窗宽高上限为 `area - 4` / `area - 2` |
| 弹窗水平内边距 `MODAL_PAD_X` | 2 | 边框内左右各 2 格；标题、正文、footer 起点统一在边框左列 +3 |
| 弹窗纵向内边距 `MODAL_PAD_Y` | 1 | 弹窗顶边/底边与标题栏、正文、footer 之间各留 1 行 |
| 弹窗 footer 间距 `MODAL_FOOTER_GAP` | 1 | 正文与 footer 之间固定 1 行空白（无分隔线） |
| 弹窗固定 chrome `MODAL_CHROME_HEIGHT` | 6 | 2 行边框 + 上下内边距 2 + footer 间距 1 + footer 1 |
| 行内列距 | 1 | 表格列、inline hint 列之间 |
| 内联间距 `INLINE_GAP` | 2 | footer 各 hint 之间、按钮之间、路径分段与说明之间、tabs 标签之间 |
| tab 内边距 `TAB_PAD` | 1 | 文本 tab 的可点击矩形左右各 1 格，选中下划线覆盖标签 |
| 按钮左右内边距 `BUTTON_PAD` | 1 | 文字居中，左右至少各 1 格 |
| 按钮最小宽度 `BUTTON_MIN_WIDTH` | 10 | 宽度 = `max(文字宽度 + 2, 10)` |
| 按钮间距 `BUTTON_GAP` | 2 | 同排按钮固定隔 2 格 |
| 列表/正文行高 | 1 | 终端内不做双行行高；侧栏工作区展开时为 2 行（名称 + 摘要）；确认弹窗长行按内容宽度自动折行 |

### 纵向节奏

标准档位只有两档：**1 行**（小间距：同组元素、footer 前留白、标题与分隔线之间）和 **0 行**（同组紧密行）。任何 ≥2 行的连续空白（除按内容居中所需的对称留白外）都是缺陷，固定高度弹窗里的无意义空白同样禁止；跨组用 1 行空白或 1 行空白 + 细线分隔，不堆叠多行空行。

- **全局 chrome**：第 0 行顶部栏（品牌左对齐、更新提示右对齐）→ 第 1 行 tabs + 侧栏标题/筛选 → `CHROME_GAP` 1 行空白 → 主内容 `area.height - 4` 行 → 最后 1 行 footer。侧栏独立占满第 1 行到末行，底部资源信息与主 footer 同行。
- **全屏 Changes**：主内容从第 1 行起（顶部留 1 行空白），第 1 行放模式行，最后 1 行 footer；无 tabs/顶部栏/侧栏。
- **Overview 页头**：最多 4 行（reference/branch/AGENTS、intent、path/source、ahead/behind 说明），随后 1 行空白 + 1 行分隔线。高度 ≥24 用 4 行 + 空白 + 线（6 行），≥12 用 3 行 + 空白 + 线（5 行），≥7 用 2 行 + 线（3 行），≥4 用 1 行 + 线（2 行）。表格头紧随分隔线，表格行紧随表头；首页无工作区时显示居中卡片（内部 blank、标题、副标题、blank、主操作、blank、`? Keys`）。
- **Overview 详情块**：固定 5 行（分隔线 + 项目名/路径 + 分支/基准/改动摘要 + 冲突/领先/落后/推送 + 最近提交）。项目行较少时紧跟表格下方，表格与详情之间留 `SECTION_GAP` 1 行空白；项目行多到放不下时详情固定在底部，表格区滚动。无项目时在剩余内容区居中两行空态（`No projects in this workspace · press a to add one` + `a Add project`），不画空详情分隔线。
- **Changes 页头**：模式行（1 行）→ 可选 `!` untracked 提示行（1 行）→ 1 行空白 → 分隔线（1 行）→ 内容区。内容区每个面板各自是「面板标题行 → 分隔线 → 内容」，列表 `Files` 与补丁标题（`▸ project/…/file` + 右侧 `+N −M`）在同一基线。无改动时整个内容区居中两行空态：`No changes · working tree clean` + 键帽分色的 `w/S/b Mode`。
- **Activity**：标题行（左标题、右计数/运行任务）→ 1 行空白 → 分隔线 → 日志或居中两行空态；日志区不贴 footer。
- **弹窗**：正常高度（≥7 行）固定 anatomy = 顶边（边框 + 压在边框上的标题）→ 1 行空白 → 正文 → 1 行空白 → footer → 1 行空白 → 底边框。标题、正文、footer 起点都在边框左列 +3。弹窗高度必须由内容计算：`height = body_rows + 6`，再受档位上限与 `area.height - 2` 约束；放不下时正文滚动，footer 固定。禁止固定大高度造成大片空白。
- **高度不足（<7 行）**：弹窗退化为紧凑图案：去掉纵向内边距与 footer 空白，只保留边框 + 正文 + footer，保证 40×8 下仍可渲染不 panic。

### 弹窗宽度与内容高度档位

| 档位 | `ModalWidth` | 最大宽度 | 使用场景 |
| --- | --- | --- | --- |
| 窄 | `Narrow` | 60 | Settings、Theme、Input |
| 普通 | `Regular` | 72 | Confirm、Help、Picker |
| 宽 | `Wide` | 88 | Palette、Agent tools、Build 向导 |
| 全屏 | `Full` | `area.width - 4` | 保留给全宽浮层；任何档位都先受 `area.width - 4` 约束 |

| 浮层 | 宽度 | 高度公式（`body_rows + 6`，受 `area.height - 2` 约束） | 上限 |
| --- | --- | --- | --- |
| 普通确认/停止/退出 | 72 | `max(lines, 1) + (toggles ? 4 : 0)` 行；长行自动折行 | 28 |
| 危险确认（删除工作区/项目） | 72 | 同上；计划行、警告、blockers 同样折行 | 28 |
| 表单/输入（Run 命令） | 60 | `5 + detail 行数`（label → field → blank → detail → blank → hint/error） | `area - 2` |
| 设置 | 60 | `5` 行（`General` → blank → 语言行 → blank → 说明）；有保存/错误状态时 `7` 行 | `area - 2` |
| 主题 | 60 | `themes` 行 | 30 |
| 帮助 | 72 | `help_lines` 行 | 28 |
| 命令面板 | 88 | `3 + visible items`（搜索行 + blank + 分隔线 + 列表），至少 10 | 30 |
| Picker | 72 | 同上（按传入 items 数计算，不随过滤抖动） | 30 |
| 右键/上下文菜单 | 内容宽 `24..56` | `items + 4`（边框 + 上下各 1 行空白，无 footer） | `area - 2` |
| Build/Add 向导 | 88 | `content_rows + 3（步骤条 + blank + 分隔线）+ 6`；Projects = `5 + max(visible,1)`，Intent = 5，Name 按 loading/manual/suggestions 计算，Bases = `2 + max(projects,1) + 错误区`，Preview = 预览行数 | 30 |
| Agent tools | 88 | Tools：`2 + rows + (message ? 2 : 0)`（说明 → blank → 列表 → 可选 blank+状态）；Name：10 行 → 高度 16 | `area - 2` |

### 顶部 chrome 信息架构

- **品牌与侧栏标题**：第 0 行左侧品牌 `grazing` 与侧栏标题同列（侧栏可见时第 1 列；隐藏时对齐主内容左边距 `PAGE_PAD`）。侧栏标题固定 `Workspaces`，不再附加时间；侧栏工作时间由 Sidebar 自己维护，不再与快照混用。
- **顶部全局运行指示**：第 0 行品牌右侧隔 `INLINE_GAP` 持续显示当前运行状态，不依赖选中工作区、当前视图或侧栏可见性：`● Running <reference>`（成功色粗体）、`! Degraded <reference>`（警告）、`● Switching to <reference>` / `● Stopping <reference>`（强调色）、`✕ Failed <reference>`（危险色）；无活跃目标时显示选中工作区的 `○ Stopped` / `○ Not configured` / `! Invalid runtime config`（弱化/警告/危险色）。多个项目同时活跃时用 ` · ` 连接，放不下时保留首个状态与引用（引用头部省略保留工作区名尾部）并追加 ` +N`；更新提示在右侧，空间不足时让位给运行指示，二者不得重叠。
- **一级导航 tabs**：`1 Overview` / `2 Changes` / `3 Activity` 采用纯文本样式，背景为顶部栏面板底色；当前 tab 用强调色 + `BOLD` + 下划线（单色下仍可辨），其他 tab 用 `text_muted()`，无实心色块；标签之间视觉间隔 2 格。当前 tab 始终优先保留，其余 tab 放不下时依次省略。
- **二级控件 diff 模式**：`Working` / `Staged` / `Base` 是安静分段控件：选中段用 `control_active` 底色 + `text_primary()` + `BOLD`，未选中段透明页面底 + `text_muted()`；绝不使用强调色实心底。与 tabs 行之间始终隔 1 行空白 + 视图标题区。
- **右侧摘要**：tabs 行右侧只显示工作区状态：`● <状态摘要>`；宽度足够时（完整形式放得下）追加 ` · Status just now`（中文 ` · 状态 刚刚`）。`Status {age}` 是状态快照时间，只在 tabs 摘要出现一次；放不下先去掉时间，再去掉整段摘要；摘要永远不能压缩 tabs。
- **Changes 页头右侧**：固定顺序为「diff 信息」在左、「2 格空白」、「`f Full` / `f Exit full` 文本操作」在最右，整体右边界与 `PAGE_PAD` 对齐。diff 信息带独立标签 `Diff just now`（中文 `diff 刚刚`），与 tabs 的 `Status` 时间语义区分；随后是统一的 `{files} files +{add} −{del} · {scope}`（单文件用 `1 file +A −D`，分隔符统一 ` · `）。溢出优先级固定：full 文案 → 去掉 scope → 去掉 `Diff age` 只留统计 → 隐藏信息；`f Full` 按钮只要模式行后仍有空间就保留（footer 始终有 `f Full` 兜底）。溢出从不截断模式分段。
- **剩余宽度规则**：宽度 ≥90 自动显示侧栏；80 列时 tabs 行保留 `▥ <workspace>` 文本 chip + tabs + 无时间摘要；60 列时保留 chip + tabs、不显示摘要；任何宽度下 tabs 左起点与页面内容左边距一致，右侧摘要/`f Full`/footer 全局 hints 右边界都与右页边距一致。

## 3. 语义化视觉 token

主题结构仍保留可配置的原始槽位（`[theme.custom]` 字段不变），但 UI 代码只能调用 `Theme` 的语义方法：

| 语义角色 | 方法 | 映射 / 规则 |
| --- | --- | --- |
| 页面背景 | `page()` | `bg` |
| 面板背景 | `panel()` | `panel_bg`（弹窗、顶部栏、tabs 行、footer、toast） |
| 侧栏背景 | `sidebar()` | `sidebar_bg`，为 `Reset` 时退回 `panel_bg` |
| 控件底色 | `control()` / `control_active()` | 非焦点控件 / 焦点输入框、选中分段 |
| 分隔线 / 边框 | `divider()` | `surface1`；分栏拖拽和弹窗焦点边框用 `accent_color()` |
| 主文字 | `text_primary()` | `text` |
| 次要文字 | `text_secondary()` | `subtext0` |
| 弱文字 | `text_muted()` | `overlay1` |
| 最弱文字 / 占位 | `text_faint()` | `overlay0` |
| 主强调 | `accent_color()` | `accent`；其上的文字用 `accent_foreground()` |
| 危险 / 警告 / 成功 / 信息 | `danger()` / `warning()` / `success()` / `info()` | `red` / `yellow` / `green` / `blue`；其上的文字用 `on_color()` |
| 特殊语法 | `special()` | `mauve`（diff hunk 等少量语法高亮） |
| 一级 tab | `tab_active()` / `tab_idle()` | 选中：`accent` fg + `panel_bg` + `BOLD` + `UNDERLINED`；未选：`text_muted()` fg + `panel_bg` |
| 二级模式段 | `mode_active()` / `mode_idle()` | 选中：`text_primary()` + `control_active()` + `BOLD`；未选：`text_muted()` + `page()` |
| 键盘选中行 | `selection()` / `selection_fg()` | `selection_bg` 与 `active_row_bg` 相同时把 `active_row_bg` 向强调色混入 22%；前景按对比度自动选 `text` 或 `bg` |
| 未聚焦面板的选中行 | `active_row_bg` + `text_primary()` | 只保留弱底色与加粗，把强选中留给当前焦点面板 |
| 文本拖选 | `selection()` | 拖拽复制高亮；单色模式下改用 `REVERSED` |
| Hover | `hover_bg(bg)` | 背景向主文字混入 10%；单色模式下改为下划线 |

规则：

- 页面代码禁止直接取 `overlay0/overlay1/surface0/surface1/active_row_bg/subtext0/red/green/...` 原始字段；只允许 `theme.rs`、`theme/palette*`、`theme/config.rs` 与主题预览读取原始槽位。
- 自定义主题、`auto_switch`、主题弹窗预览和 `~/.grazing/config.toml` 加载沿用同一份映射：预览 swatches 使用主题的 `accent_color()`、`success()`、`special()`。
- 危险确认使用 `Tone::Danger`（边框与标题为危险色，主按钮为危险按钮）；普通确认/输入使用 `Tone::Normal`。
- 对比度：强调色、危险色、选中行上的文字统一走 `accent_foreground()` / `on_color()`；选中行前景在深色底自动用浅色、亮色底自动用深色。
- 单色兜底：`NO_COLOR` 非空或 `TERM=dumb` 时渲染层临时使用 `Theme::monochrome()`，所有颜色降为 `Color::Reset`；信息改由字重、下划线（当前 tab/hover）、`▸` 选中标记、`●/○`、`✓/✕`、`!`、反转视频（文本拖选）承载。主题名、持久化与预览逻辑不变。
- 状态色不得单独使用：`●/○` 旁必须有变更数/状态列，危险确认有明确动词，hunk/增删有 `+/-` 前缀和行号 `+/-` 着色双重提示。

## 4. 字重与排版

- **英文语气**：简洁的祈使句或名词短语，句首大写、其余小写（Sentence case）。标题、按钮、菜单项、列表标签、列头、空态、帮助分组和说明句统一遵守。
  - 例：`Workspaces`、`Project`、`Remove workspace`、`New workspace`、`No commits`、`Fetch remotes`、`Clean`、`Nothing`。
  - 品牌与缩写在句首也保持原写法：`grazing`、`AGENTS.md`、`Git`、`Core`、`Orca`。
  - 键帽保持小写原样：`esc`、`tab`、`enter`、`j/k`、`↑↓`、`↵`、`^p`；键帽后的动作标签首字母大写：`esc Close`、`↵ Confirm`、`↑↓ Move`。提示串统一用「键帽 + 1 空格 + 动作」组件渲染，hint 之间 2 格间距，不再写成一整条同色文本。
  - 元信息分段统一用单个 ` · ` 分隔（前后各 1 空格），表格列之间按列对齐；统计与摘要内部统一单空格：`{files} files +{add} −{del} · {scope}`、`1 file +1 −0`、`1 conflict · 5 changes · Status just now`、`Diff just now · 2 files +13 −3 · All projects`。禁止 `  ·  `、`->`、`...`；省略号统一 `…`。
  - 时间语义必须标签化且各出现一次：`Status {age}`（状态快照）只在 tabs 摘要；`Diff {age}`（diff 获取时间）只在 Changes 页头；英文 age 首字母小写（`Status just now`、`Diff 30s ago`）。侧栏标题不再显示时间。
- **字重**：
  - 标题、弹窗标题、分组标签、选中行主标签、命令日志行、当前 tab/mode：`BOLD`。
  - 正文、列头、按钮、说明文字：常规字重；次要说明只用颜色层级区分，不加粗。
  - 强调不使用斜体（终端兼容差）；全大写只用于缩写（`AGENTS`），不用于普通列头。
- **中文用词表**（`i18n/zh.rs` 与 docs 模拟共用）：

| 英文 | 中文 | 备注 |
| --- | --- | --- |
| workspace | 工作区 | 不使用“项目空间” |
| project | 项目 | |
| base | 基准 | 分支语境可用“基准分支” |
| worktree | 工作树 | 不使用英文 worktree 混排 |
| changes | 改动 | 不使用“变更” |
| diff | diff | 技术名词保留英文 |
| patch | 补丁 | |
| stage / staged | 暂存 / 已暂存 | |
| unstaged | 未暂存 | working diff 模式也用“未暂存”，避免与“工作区”冲突 |
| untracked | 未跟踪 | |
| intent | 意图 | |
| directory | 目录 | |
| scope | 范围 | |
| source | 来源 | |
| status | 状态 | 时间标签 `Status {age}` 译为 `状态 {age}` |
| search | 搜索 | 面板 footer `type Search` 译为 `type 搜索` |
| conflict | 冲突 | |
| clean | 干净 | |
| detached | 已分离 | |

- **截断与省略**：
  - 单行文本超宽统一尾部省略 `…`（`input::fit` / `widgets::put`）。
  - 文件树目录名/文件名、路径列、补丁标题等需要保留末尾定位信息的地方用头部省略 `…tail`（`widgets::elide_start`）；补丁标题中等宽度优先保留 `project/…/filename`。
  - 确认弹窗的计划/警告长行按弹窗内容宽度自动换行（按显示列宽折行，保留缩进），不截断信息。
  - 输入框不显示省略号，按光标位置水平滚动窗口（`TextInput::view`）。
  - 禁止文字溢出到边框、相邻列或 footer；优先缩短右侧说明，再缩短左侧标签，不换行撑破布局。
  - `changes` untracked 提示使用短句 `{count} untracked files not shown · b Base diff includes new files`，保证 100 列下不截断；中文 `有 {count} 个未跟踪文件未显示 · 按 b 查看包含新文件的基准 diff`。
- 中英文混排：中文与英文/数字之间不强制加空格（由 i18n 字符串决定），但整体一条文案风格一致；中文标点用全角 `：（）·` 与英文 ` · ` 分隔符统一按现有 key 结构。

## 5. 组件规范

### 列表行

Anatomy：`[焦点标记 1 格][可选状态点/勾选 1-2 格][主标签，弹性宽度][右侧次要信息/计数，右对齐]`，整行 1 行高。侧栏工作区行可占 2 行：第一行 dot + 名称 + 运行徽标/变更徽标，第二行摘要。运行徽标始终在第一行右侧并预留宽度，窄侧栏优先截断名称与摘要，绝不截断徽标。

- 选中行：`selection()` 底色 + `selection_fg()` 前景 + `BOLD` + 左侧 `▸`；未聚焦面板中的选中行只用 `active_row_bg` + `text_primary()` + `BOLD`，让当前焦点面板清晰可辨。
- 普通行：透明/页面底色，主标签 `text_secondary()` 或 `text_primary()`（菜单/命令面板项）；行尾提示 `text_muted()`。
- hover：只叠加 10% 背景提亮（单色为下划线），不改变字重、标记或前景色；hover 绝不能比选中行更醒目。
- 侧栏工作区徽标：红/黄/蓝分别对应危险/警告/信息，但必须带文字（如 `2 changes`、`1 conflict`、`push 2`、`sync`、`missing`）。工作区处于运行状态时第一行右侧改为语义状态药丸（语义色实心底 + `on_color()` 前景 + `BOLD`）：`● Running` / `● 运行中`（成功）、`! Degraded` / `! 降级`（警告）、`● Switching` / `● 切换中`、`● Stopping` / `● 停止中`（强调色）、`✕ Failed` / `✕ 失败`（危险）；与选中态叠加时药丸底色仍保持语义色。原变更徽标在有第二行且摘要保留至少 `SIDEBAR_SUBTITLE_MIN_WIDTH` 时移到第二行右侧，否则省略；不得挤压或遮挡名称与状态徽标。
- 文件树：每层缩进 2 格；目录前 `▾`/`▸`；右侧 `+N −M` 或 `Binary`；选中标记在行首 gutter，不挤占树箭头。
- Picker/Palette/Theme/Settings/Agents/Build 列表：选中行同一规则；`●` 只表示“当前值/已选/已勾选”，`○` 表示未选，`·` 表示已存在，`▸` 只表示键盘焦点。
- Overview 表格：行底色与 `▸ ●` 都内缩在 `PAGE_PAD` 内，不贴侧栏边框；数字列（Changes/Ahead/Sync/Pull/Push/Conflict）右对齐，Project/Last 左对齐；选中行 `▸` 与状态点之间有 1 格间距，表头与 Project 列左对齐。

### 按钮

| 类型 | `ButtonKind` | 样式 | 用法 |
| --- | --- | --- | --- |
| 主按钮 | `Primary` | 强调色底 + `accent_foreground()` + 粗体 | 每个弹窗/表单最多一个，放在 footer 最左或右侧确认位 |
| 危险按钮 | `Danger` | 危险色底 + `on_color(danger)` + 粗体 | 危险确认弹窗的确认按钮 |
| 次按钮 | `Secondary` | `text` on `control()` | 取消、返回、普通可选操作 |
| 幽灵按钮 | `Ghost` | `text_muted()` on `panel()`，无底色块 | Help 关闭等极次要操作 |

- 标签格式：`键帽 动作`，例如 `↵ Confirm`、`esc Cancel`、`c Preview`、`a All`；无快捷键的按钮直接写动词短语。
- 宽度 = `max(文字宽度 + 2, 10)`，文字居中；同排按钮间距 2 格并靠左排（Build 的主操作靠右，返回/All 靠左）。
- 禁用/不可用：`text_faint()`，去掉粗体与强调底色，保留文字解释不可用原因（如 agent tool 的 reason），不要只变灰。
- 鼠标命中区域必须与按钮绘制矩形完全一致；hover 叠加统一 hover 效果。
- 文本型操作（`f Full`、`esc Close` ghost、workspace chip）不使用实心块：键帽强调色 + 动作弱色，hover 只提亮背景。

### 分段标签 / 切页

- **一级视图 tabs**（`1 Overview` / `2 Changes` / `3 Activity`）：纯文本 tab，位于顶部面板底色行，不使用实心按钮底。Active 用 `accent` 前景 + `BOLD` + `UNDERLINED`；idle 用 `text_muted()`；可点击矩形含左右各 1 格 padding，标签之间视觉间隔 2 格。
- **二级 Changes 模式**（Working / Staged / Base）：安静分段控件，位于页面底色上；选中段 `control_active()` 底 + `text_primary()` + `BOLD`；未选中透明 + `text_muted()`；每段左右各 1 格 padding，段与段之间不留额外缝隙（可见文字间隔 2 格）；不得使用强调色实心块。
- **视觉层级**：tabs 与 mode 行之间必须有 1 行空白（`CHROME_GAP`）及视图标题/mode 行所在层级；两者不得同重量上下相贴。
- 侧栏隐藏时 tabs 行左侧出现 `▥ <workspace>` 文本 switcher，图标强调色 + 名称次要色，可点击 hover，与 tabs 间隔 2 格。

### 弹窗

所有带 footer 的弹窗走 `ui/modal.rs` 的 `Modal::render`：居中外框、压在顶边左侧的标题（标题字形起点 = 边框左列 +3，与正文对齐）、`MODAL_PAD_X=2`、`MODAL_PAD_Y=1`、`MODAL_FOOTER_GAP=1`、底部固定 footer。标题样式为强调色（危险态用危险色）+ `BOLD`。

| 浮层 | 宽度档位 | 高度（内容驱动，见第 2 节公式） | 内容结构 | Footer |
| --- | --- | --- | --- | --- |
| 普通确认/停止/退出 | Regular | `lines + (toggles ? 4 : 0) + 6`，上限 28 | 可滚动确认行（Text/Muted/Warning/Error，长行折行）+ 1 行空白 + 可选 3 行 toggle | `↵ Confirm` + `esc Cancel`；危险操作用 Danger 按钮 |
| 危险确认（删除工作区/项目） | Regular | 同上 | 实时计划行、警告与 blockers 用 `!` + 警告/危险色；toggle：`b` 保留分支、`f` 强制脏工作树、`x` 强制删分支 | 同上 |
| 表单/输入（Run 命令） | Narrow | `5 + detail + 6`（2 条 detail 时为 13） | 标签 → 输入框 → 空白 → 细节行 → 空白 → 提示/错误（错误带 `!`） | `↵ Run` + `esc Cancel` |
| 设置 | Narrow | 5 行正文 → 11；带保存/错误状态 7 行 → 13 | `General` → 空白 → `▸ Language ... English` → 空白 → 说明 → 可选空白+状态 | 键帽分色 hints；整行可点关闭 |
| 主题 | Narrow | `themes + 6`（19 个主题 = 25） | 主题列表：焦点标记、当前 `●`、名称、三色 swatches、`Current` | `↵ Apply` + `esc Cancel` + 右侧内置数量/错误 |
| 帮助 | Regular | `lines + 6`，上限 28 | 1 行顶部空白 + 分组标题（强调色粗体）+ 两列按键/说明；长表格滚动 | `esc Close` 幽灵按钮 + 右侧 `j/k Scroll`（键帽分色） |
| 命令面板 | Wide | `3 + items + 6`，min 10、max 30（20 项 = 29） | 空白 → `/` + 搜索框 + 数量 → 空白 → 分隔线 → 结果列表 + 滚动条 | 键帽分色 hints：`enter Run` / `esc Close` / `type Search` |
| Picker | Regular | 同命令面板公式（按 items 数） | 同搜索结构 → 分支列表（`▸` 焦点、`●` 当前项） | 键帽分色 hints：`type Filter` / `↵ Choose` / `esc Back` |
| 右键/上下文菜单 | 内容宽 `24..56` | `items + 4` | 上下各 1 行空白，标题压在顶边，menu 项 + 右侧键帽；锚点不超出屏幕 | 无 footer，依赖屏幕底部 hints（该浮层不 dim 背景） |
| Build/Add 向导 | Wide | `3 + content_rows + 6`，min 3、max 30 | 步骤条 → 空白 → 分隔线 → 步骤内容（滚动条） | 左 `esc Close/Back`、选项 `a All`；右主按钮 `↵ Next`/`c Preview`/`↵ Confirm` |
| Agent tools | Wide | Tools：`2 + rows + message?2 + 6`；Name：10 行 → 16 | Tools：说明 → 空白 → 列表（`Nothing` + 工具）→ 可选空白+状态；Name：路径/工具 → 空白 → 项目名标签 → 输入框 → 空白 → 预览 → 说明 → 空白 → 状态 | Tools：键帽分色 hints；Name：`↵ Attach` + `esc Back` |

弹窗细则：

- 列表类弹窗顶部结构固定为：顶部空白行 → 搜索行（`/` 提示符号 1 格、搜索框底色 `control_active()`、占位 `text_faint()`、右侧计数）→ 1 行空白 → 1 行分隔线 → 列表。
- 无结果/加载/错误都在内容区居中显示；有 spinner 时格式固定 `⠋ Text…`，错误固定 `! message`，成功固定 `✓ message`，失败固定 `✕ message`。
- 危险确认标题使用 `Remove workspace` / `Remove <project>` / `Stop job` / `Quit grazing`；toggle 用 `●`/`○` + 键帽 + 标签，键帽强调色、禁用状态降为 `text_faint()` 并保持 `○`。正文与 toggle 区之间固定 1 行空白，不使用分隔线。
- 弹窗 footer 的纯文本 hints 统一由 `modal::hints` / `hint_right` 绘制：键帽 `accent` + `BOLD`，动作 `text_muted()`，同排 hints 间隔 2 格；按钮类 footer 使用 `button_row`。footer 左侧放操作，右侧放计数/状态/错误，空间不足先省略右侧说明且不与按钮重叠。
- 模态浮层打开时主界面底部 footer 清空（Context 例外，保留屏幕 hints），不得在弹窗 footer 之外重复一份按键提示。Palette 现在 dim 背景；仅 Context 不 dim 背景。

### Toast

- 位于主区域右下角，距右边 2 格、距 footer 上方 1 行空白；3 行高（边框 + 内容 + 边框），宽度 `clamp(文字宽度 + 4, 18..56)` 且不超过主区域宽度减 4。
- 类型：Info `ℹ` + 强调色边框；Success `✓` + 成功色；Error `✕` + 危险色；正文 `text_primary()`。
- 停留时间统一 3200ms；同屏只有一个 toast，新 toast 立即替换旧 toast；超长文本尾部省略。
- 不改变主布局、不推动内容；鼠标点击该 toast 不穿透。

### Badge / Marker / 字符图标

- 状态 dot：`●` 已加载/在线/当前、`○` 未加载/未选、`·` 已存在、`▸` 焦点/展开、`▾` 可折叠、`↳` 意图摘要、`›` 步骤/折叠路径、`⚠` 不在工作区分支（配 `branch · last` 文本）、`↔` patch 水平溢出。
- 图标前缀：`!` 错误/警告，`✓` 成功/完成，`✕` 失败，`ℹ` 信息，`↑` 更新提示或距底部偏移。
- 图标必须与文本一起出现，不单独用颜色或符号表达关键状态。

### 运行状态

- 顶部全局运行指示始终可见（见「顶部 chrome 信息架构」）；状态映射固定为：`running` 且活跃工作区为当前行 → `● Running`；`degraded` 且活跃 → `! Degraded`；`switching` 的待切换目标 → `● Switching`；`stopping` 的活跃目标 → `● Stopping`；`failed` 且保留活跃目标 → `✕ Failed`；`stopped` / 未配置 / 配置非法不显示工作区行徽标，不保留过期的运行标记。
- Overview 在主视图页头分隔线下方增加 1 行运行状态条（仅当选中工作区所属项目存在运行数据时显示）：`● Running <reference> · N/M services healthy`、`! Degraded <reference> · ...`、`● Switching to <reference>`、`● Stopping <reference>`、`○ Stopped`（无活跃目标）/ `○ Stopped <reference>`、`✕ Failed <reference> · ...` / `✕ Failed · ...` 或 `○ Not configured · add .grazing/runtime.toml` / `! Invalid runtime config · <error>`；无运行时数据不占位，布局与既有 golden 保持一致。侧栏活跃工作区不再在副标题前置 `● Running ·`，副标题保留原意图/项目摘要。
- 参数弹窗走 `Modal::render`（Narrow=60），工作区 reference 放在标题 `Switch runtime here · <reference>`；字段按契约/上次记住的值预填；footer 为 `↵ Switch` 主按钮 + `esc Cancel` 次按钮；无参数时不弹窗直接切换。
- Runtime 状态/日志浮层（`v`）使用 Wide=88，内容驱动高度 `lines + 6` 上限 30；日志在正文滚动区，内嵌日志行尾部省略不折行；未配置契约显示 `! Not configured · add .grazing/runtime.toml to <source>` 并禁用切换入口。

### 空态 / 加载态 / 错误态

- 空态：居中两行——主句 `text_muted()`，次句 `text_faint()` 或键帽分色 hint；Overview 首次启动用居中细边框卡片（内部 1 行空白、标题、副标题、空白、主操作、空白、键帽提示）；面板内空态不画边框。
- 无项目工作区：Overview 在标题/分隔线下居中两行 `No projects in this workspace · press a to add one` + `a Add project`（键帽强调色）。
- Changes 全空：内容区居中两行 `No changes · working tree clean` + `w/S/b Mode`（键帽分色），不显示左右分栏空壳。
- 加载态：`spinner + 动词…`，spinner 用强调色，文字 `text_muted()`；加载前后占位行高不变，不出现内容跳动或闪烁。
- 错误态：`! <message>` 用危险色；确认弹窗内 blocker 用 `!` 前缀，可能混排警告/危险色但都带文本说明。
- 侧栏空/筛选无结果：`No projects` / `No matches · esc Clear` 放在列表区域顶部/居中，不改变侧栏宽度。
- Changes patch 空态：`Select a file to view patch` / `Select a file` 居中显示（无改动文件时由全局 Changes 空态接管）。

### 滚动条

- 统一使用右侧 1 列 `▐`：轨道 `text_faint()`，滑块 `text_muted()`，背景保持所在面板底色；只在内容超出时显示，不占文字列。
- 滚动条长度与位置按视口比例计算；侧栏、Overview、Changes 文件列表、Patch、Activity、Help、Palette/Picker/Theme、确认、Build 预览都复用 `widgets::scrollbar`。

### 分隔线

- 统一 1 行 `─`，颜色 `divider()`，不贴页面左右边缘（主视图保留 `PAGE_PAD`）。页面页头与分隔线之间固定留 1 行空白；弹窗内分隔线随内容区宽度；侧栏用分隔线区隔标题/筛选、列表与底部资源信息。

### 键盘提示（Hints / Footer）

- 底部 footer 固定 1 行、面板底色；内容左起 `PAGE_PAD`、右侧全局 hints 结束于右 `PAGE_PAD`。左侧上下文 hints，右侧全局 hints：`? Keys`、`^p Command`、`t Theme`、`s Settings`、`q Quit`（中文对应：`? 按键`、`^p 命令`、`t 主题`、`s 设置`、`q 退出`）。
- 每个 hint 格式：键帽用强调色（hint 可加粗），标签用 `text_muted()`，中间 1 格空格；hint 之间 2 格间距；可点击 hint 必须注册命中矩形并响应 hover。
- 弹窗 footer 的 hints 与按钮使用同一套键帽/动作分色；弹窗底部按钮本身已包含键帽，不再在屏幕 footer 重复该动作的 hint。

## 6. 交互状态

| 状态 | 列表行 | 按钮 / 分段 | 输入框 | 说明 |
| --- | --- | --- | --- | --- |
| normal | 透明/面板底，`text_secondary()` | Secondary 用 `control()` 底；mode idle 透明 + `text_muted()`；tabs idle 文本 `text_muted()` | `control()` 底 | 默认 |
| selected（键盘焦点） | `selection()` 底 + `selection_fg()` + `BOLD` + `▸` | 当前 tab 强调色 + 下划线；当前 mode `control_active()` + 粗体；主按钮强调色；焦点弹窗边框强调色 | `control_active()` 底 + 光标强调色块反显 | 唯一强焦点；未聚焦面板降级为 `active_row_bg` + 粗体 |
| hover（鼠标） | 背景提亮 10%（单色下划线） | 同样提亮/下划线 | 不改变输入框状态 | 永远弱于 selected |
| active（按下/拖拽） | 保留 selected 样式 | 拖拽分栏线变强调色；点击在鼠标释放时触发，与按下命中的 hit 相同才生效 | — | 不给按下状态加额外闪烁 |
| disabled | 文字 `text_faint()`，保留原因/说明 | 无底色块，`text_faint()`，无粗体 | 不允许输入 | 不可用项仍可见可读 |
| loading | 在该位置显示 `⠋ …` 行或按钮上方状态行 | 主按钮在请求中保持可读；不允许重复提交 | 输入框在 attaching/saving 时不可编辑 | 不改变整体布局高度 |

- 焦点可见性：当前焦点面板的选中行强调色最亮；切换焦点（Sidebar ↔ Main、文件列表 ↔ Patch）时，旧面板选中行立即降级为弱底色。
- hit box 规则：每个可点击区域的 `Hit.rect` 必须与绘制矩形完全一致（行、按钮、输入框、分栏线、toast、hint）；列表滚动区覆盖整个列表内容区但不能抢走行点击优先级（行 hit 后注册，`hit::at` 反向查找）。鼠标按下与释放必须在同一 hit 上才触发。
- toggle 规则：`●`/`○` + 键帽 + 文本；开关切换立即重绘；禁用时 `○` + `text_faint()`；不依赖颜色单独表达开/关。
- 按钮/列表交互必须与键盘等价：Enter/Space/对应快捷键均可完成同样操作；鼠标点击后焦点落在对应面板/弹窗。
- 选中行切换后必须自动滚入可视区（侧栏、overview、changes、picker/palette、confirm、build）。

## 7. 动效

终端里保持克制：

- Spinner 统一字符集 `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`，节奏 `75ms`/帧（`SPINNER_INTERVAL_MS`），只在 `activity.running()`、scan/patch/preview/agents/settings 保存等真实等待时转动；空闲不转。
- Loading 文本格式统一：`{spinner} {Verb}…`；同一行宽度变化时用 `fit` 尾部省略，不折行。
- Toast 位置/宽度/图标/3200ms 停留固定；新 toast 直接替换，不做进出场动画。
- 状态变化（选中、toggle、模式切换、弹窗开关、主题预览）立即重绘；不闪烁、不做延迟淡入淡出。
- 加载完成后内容在同一坐标系出现，保持页头、footer 与滚动条位置稳定，不出现 1 行跳动。
- 鼠标 hover/拖拽与键盘操作都不触发全屏闪烁或布局回流。

## 8. 适配与兜底

- 最小终端 `40 × 8`：尺寸不足时只画居中保护提示 `Terminal too small` + `{width}x{height} · resize to at least 40x8`（中文对应翻译），不渲染主界面或浮层。
- 窄/中/宽布局：
  - 宽度 ≥ 90 自动显示侧栏；64–89 默认隐藏，可用 `z` 显式打开；< 64 不允许打开侧栏并 toast 提示。
  - 顶部 tabs 行溢出优先级固定：当前 view tab 始终保留；其他 tab 放不下先省略；摘要先去掉 `Status age`，再去掉整段摘要；chip 在极窄时可省略。Changes 页头先降级 diff 信息（scope → age → 隐藏），`f Full` 仅在模式行与按钮本身放不下时省略，footer 仍提供 `f Full` hint。
  - Overview 表格：始终保留 project/changes/ahead/sync/pull/push；空间足够时增加 conflict 和 last；last 列优先增长；高度不足时逐级收起 header 附加行与详情块。
  - 顶部运行指示窄终端下先省略引用头部（保留工作区名尾部）再以 `…` 截断；侧栏运行徽标任何宽度下都完整保留，名称/摘要先截断；80 列隐藏侧栏时仍能从顶部栏看到运行目标。
  - Changes：宽度 ≥ 84 且高度 ≥ 8 使用左右分栏，否则上下分栏（列表高度随行数自适应，最多占 42%）；全屏模式保留顶部 1 行留白与 footer。
- 浮层适配：所有弹窗宽高受 `area.width - 4` / `area.height - 2` 约束；高度由内容计算，超上限时正文滚动或 footer 固定，绝不溢出边框或遮挡 footer 按钮；40×8 下所有浮层仍能渲染且不 panic。内容宽度不足时标题/正文尾部省略，中文不按字节截断。
- 颜色能力兜底：`NO_COLOR` 非空或 `TERM=dumb` 时使用单色主题，所有颜色变回终端默认；选中用 `▸` + 粗体，当前 tab 用下划线 + 粗体，当前 mode 用粗体，hover 用下划线，文本拖选用反显，状态用符号和文字。主题名/配置不变，主题弹窗预览同样去色。
- 超长文本：工作区名、项目名、路径、intent、分支名、提交标题、确认计划行、patch 行都不得越界；列表尾部省略，文件路径保留尾部，确认弹窗长行折行，输入框水平滚动。
- 不依赖单一颜色：任何状态都能在单色模式下通过符号/文字/字重/下划线复现。

## 9. 可验证清单

审计或提交 TUI 改动时逐项检查（测试见 `crates/grazing-tui/src/ui/tests/`）：

- [ ] 页面代码没有直接使用原始主题槽位（`overlay0/overlay1/surface0/surface1/active_row_bg/subtext0/red/...`），只调用 `Theme` 语义方法。
- [ ] 没有新增散落的弹窗宽度/间距/按钮宽度魔法数字；使用 `design.rs` 常量和 `ModalWidth`。
- [ ] 弹窗都使用 `Modal::render`；标题、正文、footer 起点同为边框左列 +3；顶部/底部各 1 行空白、正文与 footer 之间 1 行空白。
- [ ] 弹窗高度由内容计算（禁止固定高度造成大片死空间）；带错误/状态行时高度按公式增长；小终端自动滚动或紧凑退化。
- [ ] 一级 tabs 纯文本 + active 强调色/粗体/下划线；二级 mode 安静分段（active `control_active` + 粗体，无强调色实心底）；两者之间有空白层级。
- [ ] tabs 行右侧只出现 `Status {age}`（时间标签化，宽度足够时），Changes 页头只出现 `Diff {age}`；没有重复裸时间；右侧摘要与 `f Full` 右边界统一对齐 `PAGE_PAD`。
- [ ] 列表选中行有 `selection()` 底 + `selection_fg()` + `BOLD` + `▸`；未聚焦面板降级为 `active_row_bg`。
- [ ] hover 只使用统一 hover 效果（10% 提亮 / 单色下划线），不改变字重和标记，视觉上弱于选中。
- [ ] 所有按钮/分段/输入框有 normal / hover / active / disabled 规则；主按钮使用 `Primary`，危险确认使用 `Danger`。
- [ ] 无 emoji、无全角/半角混用、无 `...`；省略号统一 `…`，分隔符统一 ` · `；单文件统计为 `1 file +A −D`。
- [ ] 英文句首大写、品牌/缩写例外、键帽小写、动作标签大写；中文术语符合第 4 节词表。
- [ ] 中英文均无截断溢出、无空翻译 key；新增 key 在 `i18n/zh.rs` 与 docs `copy.ts` 有自然翻译。
- [ ] 空态、加载态、错误态、滚动条、分隔线、badge/marker 使用统一组件与语义色。
- [ ] Spinner 节奏、Toast 宽高/位置/图标/停留时间与规范一致；加载前后不跳动。
- [ ] 40×8、44×12、64×16、120×40 下所有视图与浮层可渲染；小终端保护正确显示。
- [ ] `NO_COLOR=1` / 单色模式下选中、hover、状态仍可辨认；主题预览仍可用。
- [ ] 主题配置 `[theme]`/`[theme.custom]`、`auto_switch` 与主题弹窗预览仍工作。
- [ ] 长文本/长路径在窄终端下尾部省略或保留文件名，不溢出边框；确认弹窗长行折行不丢字。
- [ ] 整屏 golden 覆盖中英文、120×36 与 100×30：Overview、Changes（含全屏/空态/untracked/分栏堆叠）、Activity、Settings、Help、Palette、Picker、Input、Confirm（普通/危险）、Agents（tools/name）、Theme、Build 全步骤、Context、Toast、Update、首次启动，以及 Runtime（多工作区选中非运行/选中运行、窄侧栏、隐藏侧栏、Changes、切换中、降级、失败、停止、未配置、参数弹窗与日志浮层）；每份快照人工审阅过构图与留白。
- [ ] 布局断言测试验证关键行/列位置、页边距、弹窗内边距/标题对齐/footer 空白、时间标签唯一性、动态高度、单色与无重复 footer hints。
- [ ] `apps/docs/src/tui-demo` 的 tabs/mode/顶部摘要/Changes 页头/弹窗间距/动态高度/文案与真实 TUI 一致，`npm run build` 通过。
- [ ] `cargo fmt --all --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked --all-targets`、`scripts/check-core-boundary.sh`、`scripts/check-line-limit.sh`、`scripts/check-windows.sh` 全部通过。
