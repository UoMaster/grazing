# grazing TUI 规范

本规范是 `crates/grazing-tui` 与 `apps/docs` 中 TUI 模拟的唯一视觉与交互标准。新增界面、浮层、组件或文案前，先对照本文件；`apps/docs/src/tui-demo` 的演示必须与真实 TUI 使用同一套 token、尺寸和文案。

实现入口：

- 尺寸、宽度档位与动效常量：[`crates/grazing-tui/src/ui/design.rs`](crates/grazing-tui/src/ui/design.rs)
- 语义 token 与强调样式：[`crates/grazing-tui/src/theme.rs`](crates/grazing-tui/src/theme.rs)
- 基础 widget：[`crates/grazing-tui/src/ui/widgets.rs`](crates/grazing-tui/src/ui/widgets.rs)
- 弹窗框架与按钮：[`crates/grazing-tui/src/ui/modal.rs`](crates/grazing-tui/src/ui/modal.rs)
- 渲染快照与规范测试：[`crates/grazing-tui/src/ui/tests.rs`](crates/grazing-tui/src/ui/tests.rs)
- 本次全量审计记录：[`UI_AUDIT.md`](UI_AUDIT.md)

## 1. 设计原则

1. **克制**：像一本排版讲究的技术手册，不像仪表盘。默认只用背景层次、细线、字重和留白组织信息；装饰、强调色和高亮块只在表达焦点、主操作、危险或状态时出现。
2. **一致**：同一语义在所有界面使用同一个 token、同一种间距和同一种文案语气。禁止在页面代码里直接拿 `overlay0`、`surface1` 等原始主题槽位或随手写尺寸数字。
3. **节奏**：所有内容落在可预测的网格上：主视图左右页边距 2 格，侧栏左右内边距 1 格，弹窗边框内再留 1 格；标题、分隔线、内容、footer 的先后顺序固定。
4. **响应感**：键盘焦点、hover、toggle、按钮按下、加载与 toast 都要即时可见，且不闪烁、不抖动。hover 永远弱于键盘选中。
5. **信息优先**：颜色不能是唯一信息载体。状态必须同时有符号（`●`/`○`、`✓`/`✕`、`!`）、文字或数值。
6. **一个界面一个主强调色**：主强调色只用于当前 tab、主按钮、焦点边框、当前分组/标题和少量 `AGENTS` 标记；危险操作用危险色替换强调色，警告、成功、信息色只表达对应语义。

## 2. 间距与网格

所有尺寸以字符格为单位，集中定义在 `ui/design.rs`：

| 项 | 值 | 说明 |
| --- | --- | --- |
| 最小终端 | `40 × 8` | 小于此尺寸只显示居中保护提示与当前尺寸 |
| 主视图页边距 `PAGE_PAD` | 2 | overview/changes/activity/footer 左右各 2 格 |
| 侧栏内边距 `SIDEBAR_PAD` | 1 | 侧栏标题、筛选、分组、行、底部信息左右各 1 格 |
| 弹窗外边距 | 左右 4 / 上下 2 | 弹窗宽高上限为 `area - 4` / `area - 2` |
| 弹窗内边距 `MODAL_PAD_X` | 1 | 边框内左右各 1 格；选中行底色覆盖内容区，不贴边框 |
| 行内列距 `COLUMN_GAP` | 1 | 表格列、inline hint 列之间 |
| 内联间距 `INLINE_GAP` | 2 | footer 各 hint 之间、按钮之间、路径分段与说明之间 |
| 按钮左右内边距 `BUTTON_PAD` | 1 | 文字居中，左右至少各 1 格 |
| 按钮最小宽度 `BUTTON_MIN_WIDTH` | 10 | 宽度 = `max(文字宽度 + 2, 10)` |
| 按钮间距 `BUTTON_GAP` | 2 | 同排按钮固定隔 2 格 |
| 列表/正文行高 | 1 | 终端内不做双行行高；侧栏工作区展开时为 2 行（名称 + 摘要） |

### 弹窗宽度档位

| 档位 | `ModalWidth` | 最大宽度 | 使用场景 |
| --- | --- | --- | --- |
| 窄 | `Narrow` | 60 | Settings、Theme、Input |
| 普通 | `Regular` | 72 | Confirm、Help、Picker |
| 宽 | `Wide` | 88 | Palette、Agent tools、Build 向导 |
| 全屏 | `Full` | `area.width - 4` | 保留给全宽浮层；任何档位都先受 `area.width - 4` 约束 |

上下文菜单不按档位定宽，宽度贴合内容并限制在 `24..56` 格内。弹窗垂直高度受 `area.height - 2` 约束，常见高度上限：Confirm 24、列表类 26、Build 30、Help 24。超过上限时内容区滚动，footer 与按钮固定不动。

### 布局规则

- 全局 chrome：顶部 logo 行（1 行）、tabs 行（1 行）、内容区、底部 footer（1 行）。变更全屏时只保留内容区与 footer。
- 主视图：标题/元信息区 → 1 行细分隔线 → 内容区。内容区左右保持 `PAGE_PAD`。
- 弹窗：边框 + 标题（压在顶边左侧，距左下 2 格）→ 内容区 → 底部固定 footer。footer 左侧放操作按钮或按键提示，右侧放计数、状态或错误；按钮与右侧文字不得重叠，空间不足时先省略右侧说明，再省略次要按钮。
- 列表滚动条固定在内容区右侧边缘的 1 列，不覆盖文字；固定 footer 不随内容滚动。
- 侧栏自动显示阈值 90 列；显式开关阈值 64 列；宽度按最长工作区名 + 14 计算并限制在 `22..34`，且给主区域至少保留 44 列。

## 3. 语义化视觉 token

主题结构仍保留可配置的原始槽位（`[theme.custom]` 字段不变），但 UI 代码只能调用 `Theme` 的语义方法：

| 语义角色 | 方法 | 映射 / 规则 |
| --- | --- | --- |
| 页面背景 | `page()` | `bg` |
| 面板背景 | `panel()` | `panel_bg`（弹窗、logo、tabs、footer） |
| 侧栏背景 | `sidebar()` | `sidebar_bg`，为 `Reset` 时退回 `panel_bg` |
| 控件底色 | `control()` / `control_active()` | 非焦点控件 / 焦点输入框，映射 `surface0` / `surface1` |
| 分隔线 / 边框 | `divider()` | `surface1`；分栏拖拽和弹窗焦点边框用 `accent_color()` |
| 主文字 | `text_primary()` | `text` |
| 次要文字 | `text_secondary()` | `subtext0` |
| 弱文字 | `text_muted()` | `overlay1` |
| 最弱文字 / 占位 | `text_faint()` | `overlay0` |
| 主强调 | `accent_color()` | `accent`；其上的文字用 `accent_foreground()` |
| 危险 | `danger()` | `red`；其上的文字用 `on_color(danger())` |
| 警告 | `warning()` | `yellow` |
| 成功 | `success()` | `green` |
| 信息 | `info()` | `blue` |
| 特殊语法 | `special()` | `mauve`（diff hunk 等少量语法高亮） |
| 键盘选中行 | `selection()` / `selection_fg()` | `selection_bg` 与 `active_row_bg` 相同时把 `active_row_bg` 向强调色混入 22%；前景按对比度自动选 `text` 或 `bg` |
| 未聚焦面板的选中行 | `active_row_bg` + `text_primary()` | 只保留弱底色与加粗，把强选中留给当前焦点面板 |
| 文本拖选 | `selection()` | 拖拽复制高亮；单色模式下改用 `REVERSED` |
| Hover | `hover_bg(bg)` | 背景向主文字混入 10%；单色模式下改为下划线 |

规则：

- 页面代码禁止直接取 `overlay0/overlay1/surface0/surface1/active_row_bg/subtext0/red/green/...` 原始字段；只允许 `theme.rs`、`theme/palette*`、`theme/config.rs` 与主题预览读取原始槽位。
- 自定义主题、`auto_switch`、主题弹窗预览和 `~/.grazing/config.toml` 加载沿用同一份映射：预览 swatches 使用主题的 `accent_color()`、`success()`、`special()`。
- 危险确认使用 `Tone::Danger`（边框与标题为危险色，主按钮为危险按钮）；普通确认/输入使用 `Tone::Normal`。
- 对比度：强调色、危险色、选中行上的文字统一走 `accent_foreground()` / `on_color()`；选中行前景在深色底自动用浅色、亮色底自动用深色。
- 单色兜底：`NO_COLOR` 非空或 `TERM=dumb` 时渲染层临时使用 `Theme::monochrome()`，所有颜色降为 `Color::Reset`；信息改由字重、`▸` 选中标记、`●/○`、`✓/✕`、`!`、反转视频（文本拖选）和下划线（hover）承载。主题名、持久化与预览逻辑不变。
- 状态色不得单独使用：`●/○` 旁必须有变更数/状态列，危险确认有明确动词，hunk/增删有 `+/-` 前缀和行号 `+/-` 着色双重提示。

## 4. 字重与排版

- **英文语气**：简洁的祈使句或名词短语，句首大写、其余小写（Sentence case）。标题、按钮、菜单项、列表标签、列头、空态、帮助分组和说明句统一遵守。
  - 例：`Workspaces`、`Project`、`Remove workspace`、`New workspace`、`No commits`、`Fetch remotes`、`Clean`、`Nothing`。
  - 品牌与缩写在句首也保持原写法：`grazing`、`AGENTS.md`、`Git`、`Core`、`Orca`。
  - 键帽保持小写原样：`esc`、`tab`、`enter`、`j/k`、`↑↓`、`↵`、`^p`；键帽后的动作标签首字母大写：`esc Close`、`↵ Confirm`、`↑↓ Move`。提示串（hint）以键帽开头时可保持小写起始，例如 `enter Generate · tab Type a name · esc Back`。
  - 元信息分段用单个 ` · ` 分隔（前后各 1 空格），表格列之间用 1 空格对齐，统计数字内部可用双空格对齐正负号。禁止混用 `  ·  `、`->`、`...`；省略号统一 `…`。
- **字重**：
  - 标题、弹窗标题、分组标签、选中行主标签、命令日志行：`BOLD`。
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
| conflict | 冲突 | |
| clean | 干净 | |
| detached | 已分离 | |

- **截断与省略**：
  - 单行文本超宽统一尾部省略 `…`（`input::fit` / `widgets::put`）。
  - 文件树目录名/文件名、路径列等需要保留末尾定位信息的地方用头部省略 `…tail`（`widgets::elide_start`）。
  - 输入框不显示省略号，按光标位置水平滚动窗口（`TextInput::view`）。
  - 禁止文字溢出到边框、相邻列或 footer；优先缩短右侧说明，再缩短左侧标签，不换行撑破布局。
- 中英文混排：中文与英文/数字之间不强制加空格（由 i18n 字符串决定），但整体一条文案风格一致；中文标点用全角 `：（）·` 与英文 ` · ` 分隔符统一按现有 key 结构。

## 5. 组件规范

### 列表行

Anatomy：`[焦点标记 1 格][可选状态点/勾选 1-2 格][主标签，弹性宽度][右侧次要信息/计数，右对齐]`，整行 1 行高。侧栏工作区行可占 2 行：第一行 dot + 名称 + 徽标，第二行摘要。

- 选中行：`selection()` 底色 + `selection_fg()` 前景 + `BOLD` + 左侧 `▸`；未聚焦面板中的选中行只用 `active_row_bg` + `text_primary()` + `BOLD`，让当前焦点面板清晰可辨。
- 普通行：透明/页面底色，主标签 `text_secondary()` 或 `text_primary()`（菜单/命令面板项）；行尾提示 `text_muted()`。
- hover：只叠加 10% 背景提亮（单色为下划线），不改变字重、标记或前景色；hover 绝不能比选中行更醒目。
- 侧栏工作区徽标：红/黄/蓝分别对应危险/警告/信息，但必须带文字（如 `2 changes`、`1 conflict`、`push 2`、`sync`、`missing`）。
- 文件树：每层缩进 2 格；目录前 `▾`/`▸`；右侧 `+N −M` 或 `binary`；选中标记在行首 gutter，不挤占树箭头。
- Picker/Palette/Theme/Settings/Agents/Build 列表：选中行同一规则；`●` 只表示“当前值/已选/已勾选”，`○` 表示未选，`·` 表示已存在，`▸` 只表示键盘焦点。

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

### 分段标签 / 切页

- 视图 tabs（`1 Overview` / `2 Changes` / `3 Activity`）：当前 tab 用主按钮样式（accent 底 + 粗体 + `accent_foreground`），其他用 `control()` 底 + `text_muted()`；右侧摘要显示状态点 + 摘要 + 可选更新时间。
- Changes 模式切换（Working / Staged / Base）：同一套 active/idle 样式；每个分段左右各 1 格内边距，段间 1 格间隔。
- 侧栏隐藏时出现 `▥ <workspace>` switcher chip，样式等同次按钮。

### 弹窗

所有弹窗走 `ui/modal.rs` 的 `Modal::render`：居中、边框 + 压在顶边的标题、内容区左右留 1 格、底部固定 footer。标题样式为强调色（危险态用危险色）+ `BOLD`，标题两侧各 1 空格。

| 浮层 | 宽度 | 高度 | 内容结构 | Footer |
| --- | --- | --- | --- | --- |
| 普通确认/停止/退出 | 72 | `clamp(lines + toggles + 6, 9..24)` | 可滚动确认行（Text/Muted/Warning/Error）+ 可选 3 行 toggle | `↵ Confirm` + `esc Cancel`；危险操作用 Danger 按钮 |
| 危险确认（删除工作区/项目） | 72 | 同上 | 实时计划行、警告与 blockers 用 `!` + 警告/危险色；toggle：`b` 保留分支、`f` 强制脏工作树、`x` 强制删分支 | 同上 |
| 表单/输入（Run 命令） | 60 | `7 + detail 行数` | 标签 → 输入框 → 空行 → 细节行 → 提示/错误 | `↵ Run` + `esc Cancel` |
| 设置 | 60 | 10 | `General` 分组 → 语言行 → 说明 → 保存/错误状态 | 按键提示；底部整行可点关闭 |
| 主题 | 60 | `clamp(themes + 4, 12..26)` | 主题列表：焦点标记、当前 `●`、名称、三色 swatches、`Current` | `↵ Apply` + `esc Cancel` + 右侧内置数量/错误 |
| 帮助 | 72 | 24 | 分组标题（强调色粗体）+ 两列按键/说明；长表格滚动 | `esc Close` 幽灵按钮 + 右侧 `j/k Scroll` |
| 命令面板 | 88 | `clamp(items + 6, 14..26)` | `/` + 搜索框 + 数量 → 分隔线 → 结果列表 + 滚动条 | `enter Run · esc Close · type Search` |
| Picker | 72 | `clamp(items + 6, 14..26)` | `/` + 搜索框 + 数量 → 分隔线 → 分支列表（`▸` 焦点、`●` 当前项） | 上下文提示 |
| 右键/上下文菜单 | 内容宽 `24..56` | items + 2 | 标题压在顶边，menu 项 + 右侧键帽；锚点不超出屏幕 | 无 footer，依赖屏幕底部 hints |
| Build/Add 向导 | 88 | `clamp(area.height - 4, 14..30)` | 顶部步骤条 + 分隔线 + 步骤内容（滚动条）→ 1 行留白 → footer | 左 `esc Back`、选项 `a All`；右主按钮 `↵ Next`/`c Preview`/`↵ Confirm` |
| Agent tools | 88 | Tools：`rows + 6`；Name：14 | Tools：说明 + 列表（`Nothing` 默认 + 工具）+ 加载/错误；Name：路径/工具/项目名输入/预览/错误 | Tools：按键提示；Name：`↵ Attach` + `esc Back` |

弹窗细则：

- 列表类弹窗顶部搜索行：`/` 提示符号占 1 格，搜索框底色 `control_active()`，占位文字 `text_faint()`，右侧计数 `text_faint()`；下方 1 行分隔线。
- 无结果/加载/错误都在内容区居中显示；有 spinner 时格式固定 `⠋ Text…`，错误固定 `! message`，成功固定 `✓ message`，失败固定 `✕ message`。
- 危险确认标题使用 `Remove workspace` / `Remove <project>` / `Stop job` / `Quit grazing`；toggle 用 `●`/`○` + 键帽 + 标签，禁用状态降为 `text_faint()` 并保持 `○`。
- Modal footer 按钮与底部状态文字共用一行；右侧错误/说明空间不足时省略，不与按钮重叠。

### Toast

- 位于主区域右下角，距右边 2 格、距 footer 上方 1 行；3 行高（边框 + 内容 + 边框），宽度 `clamp(文字宽度 + 4, 18..56)` 且不超过主区域宽度减 4。
- 类型：Info `ℹ` + 强调色边框；Success `✓` + 成功色；Error `✕` + 危险色；正文 `text_primary()`。
- 停留时间统一 3200ms；同屏只有一个 toast，新 toast 立即替换旧 toast；超长文本尾部省略。
- 不改变主布局、不推动内容；鼠标点击该 toast 不穿透。

### Badge / Marker / 字符图标

- 状态 dot：`●` 已加载/在线、`○` 未加载/未选、`·` 已存在、`▸` 焦点/展开、`▾` 可折叠、`↳` 意图摘要、`›` 步骤/折叠路径、`⚠` 不在工作区分支（配 `branch · last` 文本）、`↔` patch 水平溢出。
- 图标前缀：`!` 错误/警告，`✓` 成功/完成，`✕` 失败，`ℹ` 信息，`↑` 更新提示或距底部偏移。
- 图标必须与文本一起出现，不单独用颜色或符号表达关键状态。

### 空态 / 加载态 / 错误态

- 空态：居中两行——主句 `text_muted()`，次句 `text_faint()`；主视图空态可加细边框卡片（如 overview 首次启动），面板内空态不画边框。
- 加载态：`spinner + 动词…`，spinner 用强调色，文字 `text_muted()`；加载前后占位行高不变，不出现内容跳动或闪烁。
- 错误态：`! <message>` 用危险色；确认弹窗内 blocker 用 `!` 前缀，可能混排警告/危险色但都带文本说明。
- 侧栏空/筛选无结果：`No projects` / `No matches · esc Clear` 放在列表区域顶部/居中，不改变侧栏宽度。
- Changes patch 空态：`Select a file to view patch` / `No changes · working tree clean` / `Select a file` 居中显示。

### 滚动条

- 统一使用右侧 1 列 `▐`：轨道 `text_faint()`，滑块 `text_muted()`，背景保持所在面板底色；只在内容超出时显示，不占文字列。
- 滚动条长度与位置按视口比例计算；列表/确认/Patch/Activity/Help/Build 预览都复用 `widgets::scrollbar`。

### 分隔线

- 统一 1 行 `─`，颜色 `divider()`，不贴页面左右边缘（主视图保留 `PAGE_PAD`）。弹窗内分隔线随内容区宽度；侧栏用分隔线区隔标题/筛选、列表与底部资源信息。

### 键盘提示（Hints / Footer）

- 底部 footer 固定 1 行、面板底色；左侧上下文 hints，右侧全局 hints：`? Keys`、`^p Command`、`t Theme`、`s Settings`、`q Quit`（中文对应：`? 按键`、`^p 命令`、`t 主题`、`s 设置`、`q 退出`）。
- 每个 hint 格式：键帽用强调色，标签用 `text_muted()`，中间 1 格空格；hint 之间 2 格间距；可点击 hint 必须注册命中矩形并响应 hover。
- 弹窗底部按钮本身已包含键帽，不再重复该动作的 hint；只有无按钮的弹窗在 footer 放提示文本。

## 6. 交互状态

| 状态 | 列表行 | 按钮 / 分段 | 输入框 | 说明 |
| --- | --- | --- | --- | --- |
| normal | 透明/面板底，`text_secondary()` | Secondary 用 `control()` 底；分段 idle 用 `control()` 底 | `control()` 底 | 默认 |
| selected（键盘焦点） | `selection()` 底 + `selection_fg()` + `BOLD` + `▸` | 当前 tab/主按钮用强调色；焦点弹窗边框用强调色 | `control_active()` 底 + 光标用强调色块反显 | 唯一强焦点；未聚焦面板降级为 `active_row_bg` + 粗体 |
| hover（鼠标） | 背景提亮 10%（单色下划线） | 同样提亮/下划线 | 不改变输入框状态 | 永远弱于 selected |
| active（按下/拖拽） | 保留 selected 样式 | 拖拽分栏线变强调色；点击在鼠标释放时触发，与按下命中的 hit 相同才生效 | — | 不给按下状态加额外闪烁 |
| disabled | 文字 `text_faint()`，保留原因/说明 | 无底色块，`text_faint()`，无粗体 | 不允许输入 | 不可用项仍可见可读 |
| loading | 在该位置显示 `⠋ …` 行或按钮上方状态行 | 主按钮在请求中保持可读；不允许重复提交 | 输入框在 attaching/saving 时不可编辑 | 不改变整体布局高度 |

- 焦点可见性：当前焦点面板的选中行动画色最亮；切换焦点（Sidebar ↔ Main、文件列表 ↔ Patch）时，旧面板选中行立即降级为弱底色。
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
  - 宽度 ≥ 100 时 tabs 行显示更新时间；≥ 72 显示摘要；更窄时优先保留 tabs，摘要隐藏。
  - Overview 表格：始终保留 project/changes/ahead/sync/pull/push；空间足够时增加 conflict 和 last；last 列优先增长。窗口高度不足时 header/detail 自动收起。
  - Changes：宽度 ≥ 84 且高度 ≥ 8 使用左右分栏，否则上下分栏；全屏模式保留 footer。
- 浮层适配：所有弹窗宽高受 `area.width - 4` / `area.height - 2` 约束；内容放不下时滚动或省略说明，绝不溢出边框或遮挡 footer 按钮；小终端下 40×8 所有浮层仍能渲染且不 panic。
- 颜色能力兜底：`NO_COLOR` 非空或 `TERM=dumb` 时使用单色主题，所有颜色变回终端默认；选中用 `▸` + 粗体，hover 用下划线，文本拖选用反显，状态用符号和文字。主题名/配置不变，主题弹窗预览同样去色。
- 超长文本：工作区名、项目名、路径、intent、分支名、提交标题、确认计划行、patch 行都不得越界；列表尾部省略，文件路径保留尾部，输入框水平滚动。
- 不依赖单一颜色：任何状态都能在单色模式下通过符号/文字/字重复原。

## 9. 可验证清单

审计或提交 TUI 改动时逐项检查（对应测试见 `crates/grazing-tui/src/ui/tests.rs`）：

- [ ] 页面代码没有直接使用原始主题槽位（`overlay0/overlay1/surface0/surface1/active_row_bg/subtext0/red/...`），只调用 `Theme` 语义方法。
- [ ] 没有新增散落的弹窗宽度/间距/按钮宽度魔法数字；使用 `design.rs` 常量和 `ModalWidth`。
- [ ] 弹窗都使用 `Modal::render`，标题、边框、内边距、footer 位置和按钮样式一致。
- [ ] 列表选中行有 `selection()` 底 + `selection_fg()` + `BOLD` + `▸`；未聚焦面板降级为 `active_row_bg`。
- [ ] hover 只使用统一 hover 效果（10% 提亮 / 单色下划线），不改变字重和标记，视觉上弱于选中。
- [ ] 所有按钮/分段/输入框有 normal / hover / active / disabled 规则；主按钮使用 `Primary`，危险确认使用 `Danger`。
- [ ] 无 emoji、无全角/半角混用、无 `...`；省略号统一 `…`，分隔符统一 ` · `。
- [ ] 英文句首大写、品牌/缩写例外、键帽小写、动作标签大写；中文术语符合第 4 节词表。
- [ ] 中英文均无截断溢出、无空翻译 key；新增 key 在 `i18n/zh.rs` 有自然翻译。
- [ ] 空态、加载态、错误态、滚动条、分隔线、badge/marker 使用统一组件与语义色。
- [ ] Spinner 节奏、Toast 宽高/位置/图标/停留时间与规范一致；加载前后不跳动。
- [ ] 40×8、44×12、64×16、120×40 下所有视图与浮层可渲染；小终端保护正确显示。
- [ ] `NO_COLOR=1` / 单色模式下选中、hover、状态仍可辨认；主题预览仍可用。
- [ ] 主题配置 `[theme]`/`[theme.custom]`、`auto_switch` 与主题弹窗预览仍工作。
- [ ] 长文本/长路径在窄终端下尾部省略或保留文件名，不溢出边框。
- [ ] `apps/docs/src/tui-demo` 的宽度档位、token 颜色、文案与真实 TUI 一致，`npm run build` 通过。
- [ ] `cargo fmt --all --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked --all-targets`、`scripts/check-core-boundary.sh`、`scripts/check-line-limit.sh`、`scripts/check-windows.sh` 全部通过。
