# TUI 全量审计记录

本记录对应 2026-12 的 UI 规范化整改。范围为 `crates/grazing-tui/src` 的全部渲染代码、主题配置与 `apps/docs` 的 TUI 模拟。整改后的权威规范见 [UI.md](UI.md)。

| 模块 / 文件 | 审计发现 | 整改 |
| --- | --- | --- |
| `theme.rs`、`theme/config.rs`、`theme/palette*` | 页面直接取 `overlay0/overlay1/surface0/surface1/active_row_bg/text/subtext0/red/green/yellow/blue/mauve`；hover 提亮 22% 反而盖过选中底色；亮色底选中行对比度不足；无 `NO_COLOR` 兜底 | 增加语义方法（`page/panel/sidebar/control/control_active/divider/text_*/accent_color/danger/warning/success/info/special/selection/selection_fg/on_color`）与统一按钮/分段样式；选中底色混入 22% 强调色并按对比度自动选前景；hover 降为 10%；`NO_COLOR`/`TERM=dumb` 启用 monochrome 主题并保留下划线/反显/符号；配置加载与主题预览继续沿用原始槽位 |
| `ui/design.rs`、`ui/modal.rs`、`ui/widgets.rs` | 弹窗宽度散落为 68/76/66/92/64/84/88；内边距、页边距、按钮宽度与间距、toast 尺寸、spinner 节奏均为局部数字；hover/selection/button 逻辑散落 | 新增 `design.rs` 常量与 `ModalWidth` 档位（60/72/88/全宽 `area-4`）；弹窗统一由 `Modal::render` 绘制边框、标题、内容区与固定 footer；按钮统一 `ButtonKind`/`button_width`/`draw_button`/`button_row`（最小宽度 10、间隔 2、内边距 1）；toast 18..56 宽、3 行高、3200ms；spinner 75ms；新增 `elide_start` 保留路径尾部 |
| `ui/mod.rs`、`ui/logo.rs`、`ui/update.rs`、`ui/footer.rs` | 小终端保护、tabs/摘要、toast、logo/update 提示直接使用原始颜色；toast 无图标/尺寸无上限；footer 间距/全局键位与小终端表现不统一 | 全部改为语义色；toast 统一图标（`ℹ/✓/✕`）、宽度边界与位置；tabs/分段统一主按钮样式；footer 间距固定 2 格，键帽强调色、标签弱化，保留全局 `? ^p t s q` 键位并补齐中文 |
| `ui/sidebar.rs`、`app/display.rs` | 侧栏宽度 magic number（64/90/22/34/14/44）；选中行无焦点标记、hover 过亮；标题/版本/筛选与行内缩进不齐；窄宽度标题被截断；footer 资源标签大小写不一致；空状态无声 | 宽度阈值和尺寸移入 `design.rs`；行结构增加焦点列 `▸`、状态点、右对齐徽标与副标题；聚焦侧栏用 `selection()`、未聚焦降级为 `active_row_bg`；hover 统一 10%；筛选输入与占位对齐；标题在放不下时退化为 `Workspaces`；`Mem/Disk` 文案统一；空列表显示 `No projects`/`No matches` |
| `ui/overview.rs`、`ui/overview/table.rs` | 文本/表格/详情使用原始槽位；页边距与列间距不统一；选中行无 gutter 标记、hover 过亮；详情标题用强调色；空态固定高度在窄终端可能溢出；行内列数/状态文案混用大小写 | 全部语义化；统一 `PAGE_PAD=2` 与分隔线；表格保留 project/changes/ahead/sync/pull/push，空间足够再显示 conflict/last；选中行增加 `▸` 焦点列、聚焦/未聚焦区分；详情改为 primary 标题 + secondary 状态 + muted 最近提交；空态卡片按可用高度自适应；日期与状态全部走词表/大小写规范 |
| `ui/changes.rs`、`ui/changes/patch.rs` | 模式切换与统计/更新时间格式不统一；选中行底色/字重/焦点不清晰；文件树缩进和路径截断不一致；patch 聚焦只变色、无标记；hunk/增删/行号使用原始槽位；warning 提示无统一前缀；compact 统计显示 `2f` | 模式分段统一按钮样式与文案 `Working/Staged/Base`；头部按宽度降级为完整/精简统计；未跟踪提示加 `!` 与警告色；列表增加焦点列与 `▸`、未聚焦面板降级、目录/文件保留尾部省略；patch 聚焦标题加 `▸` + 强调色粗体、未聚焦弱化；patch 行号/hunk/增删/空态/滚动条统一语义色；compact 改为 `N files +A −D`；分栏高度/宽度下限保留并接受窄终端回退 |
| `ui/activity.rs` | 页边距与页头对齐随意；日志/空态/计数/滚动偏移使用原始槽位；空态文案大小写与键位格式不一致；滚动条与内容列重叠 | 统一 `PAGE_PAD`、页头标题 + 右侧计数/运行态、分隔线与滚动条位置；日志类型全部语义色；空态用居中两行 `Operations appear here` / `x Run command · n New workspace`；滚动区留出滚动条列 |
| `ui/build.rs`、`ui/build/name.rs`、`ui/build/preview.rs` | 弹窗宽度/高度硬编码；步骤条、字段、列表、按钮位置和样式各自实现；footer 按钮宽度固定导致中文截断；预览/冲突/加载样式不统一；滚动计算在 actions 中重复一份 magic number；`1 projects` 单复数错误 | 迁移到 `Modal` 88 宽、14..30 高；步骤条 + 分隔线 + 内容区 + 固定 footer；字段、标签、提示、错误、列表选中行统一样式与焦点标记；主操作靠右、返回/All 靠左；预览改为三列表格与冲突区块；`actions/build.rs` 改用 `design::build_height/build_body_height`；修正单项目计数；所有步骤和中英文贴图测试覆盖 |
| `ui/overlay.rs`（Help/Palette/Context） | Help 把关闭按钮放顶栏、正文/滚动条/宽度不统一；Palette 宽度 88 但选中用强调色反显，与列表行规则不一致；Context 宽度可能失控、选中反显；footer 提示大小写/图标不齐 | 三者迁移 `Modal`/自定义菜单框架：Help 72 宽 24 高、关闭按钮移入 footer + 右侧滚动提示；Palette 88 宽、搜索行 `/` + 计数 + 分隔线 + 列表 + 滚动条，选中统一 `selection()` + `▸`；Context 自适应宽度上限 56、标题/项/键提示统一，不越界锚点 |
| `ui/overlay/dialog.rs`（Input/Picker） | Input 固定 68 宽且布局散落；Picker 72 宽但列表选中用强调色反显；搜索行、占位、计数、空态与 footer 提示不统一 | Input 60 宽、高度按 detail 行数计算、字段/提示/错误/按钮统一；Picker 72 宽、搜索行 `/` + 计数 + 分隔线 + 列表（`▸` 焦点、`●` 当前）+ 滚动条，空态 `No matches`，footer 统一提示 |
| `ui/overlay/confirm.rs`、`actions/confirm.rs` | 危险/普通确认边框与标题色不统一；固定 72 宽/高度计算与滚动逻辑重复；toggle 标签过长、没有禁用态；确认/取消按钮顺序与宽度手算；滚动高度在 actions 中复制一份公式 | 迁移 `Modal` 72 宽、Tone::Danger 边框与标题、固定 footer 的 `↵ Confirm`（危险按钮）优先 + `esc Cancel`；toggle 改为 `b/f/x` + `●/○` + 短标签，`x` 在保留分支时禁用；`actions/confirm.rs` 复用 `design::confirm_height/confirm_body_height`；计划行、警告、错误使用语义色 |
| `ui/overlay/settings.rs`、`ui/overlay/theme.rs`、`ui/overlay/agents.rs` | Settings/Theme 宽度 64、Agents 宽度 84；Settings 顶栏重复 section 标题、Theme 顶部 hint 与 footer 重复、Agents 文案/选中/按钮不统一；Theme 行在窄终端会溢出；Agents 描述过长会覆盖标签 | 全部迁移 `Modal`：Settings 60 宽/10 高、分组标题 + 选中行 + 说明 + footer 提示；Theme 60 宽/12..26 高、`▸` 焦点 + `●` 当前 + 名称 + swatches + `Current`（窄宽自动隐藏 swatches/Current）；Agents 88 宽、工具列表（`Nothing` + 工具 + 状态/错误）与命名步骤（定义行 + 输入 + 预览 + footer 按钮）统一；长描述按最小标签宽度截断 |
| `ui/mod.rs`（Toast/小终端/拖选）、`app.rs` | Toast 无图标/无最大宽度/停留 3600ms；小终端提示无背景色语义；拖选颜色与 hover 混用原始槽位；`NO_COLOR` 无效 | Toast 居中右下、图标 + 文本、宽度 18..56、TTL 3200ms、超长省略；小终端保护用 `danger/text_muted` 语义色；拖选 `selection()` 在单色模式改反显；渲染层统一应用 monochrome 主题 |
| `i18n.rs`、`i18n/zh.rs`、各类文案 | 英文大小写/语气混杂（`workspaces` / `Remove workspace` / `Nothing` / `f exit` / `...`）；中文术语混用（`worktree` / 工作树、`working` 与“工作区”、`base`/基准）；存在重复/无用的旧 key；部分动态文案未翻译 | 全量统一 Sentence case、键帽小写 + 动作标签大写、` · ` 分隔符与 `…`；统一术语表（工作区/项目/基准/工作树/改动/未暂存等）；清理未使用 key；补齐新文案中英文翻译；单文件保持 ≤500 行（`zh.rs` 484 行） |
| `apps/docs/src/tui-demo/*`、`styles/tui-*.css` | 演示的英文仍是旧的小写/长文案，大量文案未随语言切换；弹窗宽度与选中反显、hover、按钮、toast、Build/Agents 结构与真实 TUI 漂移；`data.ts` 的 Overview 详情仍显示旧文件列表而非最近提交；TUI 页脚缺少全局主题键位；spinner/toast 节奏为 90ms/2800ms | 新增 `tui-demo/copy.ts`（由真实 `zh.rs` 词表生成 + 补充演示词条）并接入全部视图、overlay、菜单、确认/构建/Agent 流程；CSS token 对齐 grazing 最新色值、selection/hover、focus 降级、弹窗宽度档位、列表/按钮/表单/toast/构建步骤/预览表/Agent 行；Overview 详情改为最近提交；页脚补齐 `t Theme`；节奏改为 75ms/3200ms；`npm run build` 通过 |
| 测试与检查 | 缺少渲染/快照层面的 UI 规范测试，视觉回退难发现；既有测试受文案调整影响 | 新增 `ui/tests.rs`、`tests/views.rs`、`tests/overlays.rs`、`tests/resilience.rs`，覆盖中英文主视图、宽度档位、按钮/footer、危险确认/toggle、hit 对齐、Build/Agents、toast 边界/TTL、长文本、40x8 窄终端、全 overlay 渲染、monochrome 选中/hover；更新既有断言；`fmt/clippy/test/core-boundary/line-limit/windows/docs build` 全部通过 |

---

# 二轮 UI 重修审计（纵向节奏、构图、层级与整屏验证）

本轮根因：`UI.md` 只约束了横向尺寸、色 token 与「包含某段文字」测试，没有定义纵向节奏、页面/弹窗构图与信息层级；渲染代码里累计了固定弹窗高度（Settings 10 行、Help 24、Theme 23、Palette/Picker 固定列表高度、Build 固定 30 行）、顶部重复时间、两层同重量实心块 tabs/mode、以及仅 `contains` 的断言，导致旧布局即使不合格也能通过测试。本轮逐屏渲染真实网格后重做间距、构图和层级，并用 35 份整屏 golden + 布局不变量测试锁住。

## 老板截图三处问题的 before / after

### 1. 顶部两层标签贴在一起、没有层级（120 列）

Before（两层都是实心块，active 都是亮蓝底，行间无空白）：

```text
  Workspaces          │  1 Overview   2 Changes   3 Activity                                     ● 1 conflict · 5 changes
  / Filter            │   Working     Staged      Base           Just now · 2 files  +13  −3 · All projects    f Full
  ▸ ●demo  1 conflict │  ! 2 untracked files not included in this diff · press b for the base diff including new files
─────────────────────│  ──────────────────────────────────────────────────────────────────────────────────────────────
```

After（tabs 纯文本 + 下划线焦点；Changes 模式为安静分段控件；tabs 与 mode 行之间 1 行空白 + 页面留白；模式行前于分隔线再留 1 行空白）：

```text
 Workspaces          │  1 Overview  2 Changes  3 Activity                   ● 1 conflict · 5 changes · Status just now
 / Filter            │
─────────────────────│
                     │   Working  Staged  Base                   Diff just now · 2 files +13 −3 · All projects  f Full
                     │  ! 2 untracked files not shown · b Base diff includes new files
                     │
                     │  ──────────────────────────────────────────────────────────────────────────────────────────────
```

实现：视图 tabs 改用 `Theme::tab_active()`（accent + bold + underline + panel 底）与 `Theme::tab_idle()`（muted + panel 底），无实心块；Changes 模式改用 `Theme::mode_active()`（text_primary + control_active + bold）与 `Theme::mode_idle()`（muted + 透明），宽度只按文字 + 左右 padding；tabs 行下新增 `CHROME_GAP=1` 空白行，全屏 Changes 顶部也保留 1 行留白。

### 2. 右上信息重复、拥挤，较早时间语义不明

Before（tabs 摘要是裸 `Just now`/`15秒前`，Changes 页头又出现一条裸 `Just now`，`f Full` 与统计挤在同一行右端；主区宽 ≥100 时 tabs 重复时间）：

```text
  Workspaces          │  1 Overview   2 Changes   3 Activity                                     ● 1 conflict · 5 changes · Just now
  / Filter            │   Working     Staged      Base           Just now · 2 files  +13  −3 · All projects    f Full
```

After（时间标签化且各出现一次；右边界统一到 `PAGE_PAD=2`；溢出优先级固定）：

```text
 Workspaces          │  1 Overview  2 Changes  3 Activity                   ● 1 conflict · 5 changes · Status just now
 / Filter            │
─────────────────────│  apps/demo  Branch demo                                                                  AGENTS
```

```text
                     │   Working  Staged  Base                   Diff just now · 2 files +13 −3 · All projects  f Full
```

- 状态快照时间只在 tabs 摘要以 `Status just now` 出现一次；diff 时间只在 Changes 页头以 `Diff just now` 出现一次；侧栏标题固定 `Workspaces`，去掉第三个时间。
- `f Full` 改为文本型操作（`f` 强调色 + 动作弱色），固定在右端；diff 信息固定在它左侧 2 格，顺序 `Diff age · stats · scope`。
- 溢出顺序固定：full 文案 → 去 scope → 去 age 只留统计 → 隐藏信息；模式行永远完整；`f Full` 只要能与模式行共存就保留（footer 始终有 `f Full`）。tabs 摘要先丢 `Status age`，再丢整段摘要，最后才影响 tabs。120 列显示全量，100 列保留 `Status` 之外的短摘要 + 带标签 `Diff just now · stats`，80 列隐藏 `Status age` 并保留短摘要。

### 3. 设置弹窗头重脚轻、对齐/留白错误（120×36）

Before（固定 10 行、标题比正文右 1 格、正文贴顶边、标题/分组/语言行/说明全挤在一起、下方 3 行死空白、footer 孤立且 hint 全部同色弱字）：

```text
                     │        ┌─ Settings ───────────────────────────────────────────────┐
                     │        │ General                                                  │
                     │        │ ▸ Language                                      English  │
                     │        │                                                          │
                     │        │   Changes apply immediately and are saved globally       │
                     │        │                                                          │
                     │        │                                                          │
                     │        │                                                          │
                     │        │ j/k Move · ↵ Change · esc Close                          │
                     │        └──────────────────────────────────────────────────────────┘
```

After（高度按内容 = 5 正文行 + 6 chrome = 11；带保存/错误状态 = 13；横向内边距 2 使标题与正文同列；顶部/底部各 1 行、分组/行/说明/正文与 footer 各 1 行空白；键帽强调色 + 动作弱色；主界面 footer 清空不再重复 hints）：

```text
                     │        ┌─ Settings ───────────────────────────────────────────────┐
                     │        │                                                          │
                     │        │  General                                                 │
                     │        │                                                          │
                     │        │  ▸ Language                                     English  │
                     │        │                                                          │
                     │        │  Changes apply immediately and are saved globally        │
                     │        │                                                          │
                     │        │  j/k Move  ↵ Change  esc Close                           │
                     │        │                                                          │
                     │        └──────────────────────────────────────────────────────────┘
```

## 逐屏审查发现与修复

| 屏幕 / 浮层 | 审查发现 | 修复 |
| --- | --- | --- |
| 顶部栏 / tabs / 侧栏 | 品牌居中横跨全宽，与侧栏标题/主内容无对齐关系；tabs 与摘要左/右页边距不一致（左 1/2 混用、右贴边）；侧栏标题带时间造成第三个时间 | 品牌/侧栏标题左对齐（侧栏可见第 1 列，隐藏时对齐 `PAGE_PAD`）；tabs 文本起点对齐主内容左边距，摘要/`f Full`/footer hints 右边界统一缩进 2 格；侧栏标题固定 `Workspaces`；`▥ <workspace>` chip 改为安静文本型 |
| Overview | 4 行页头与分隔线/表头无留白；选中行 `▸` 贴在侧栏边框、选中底色横跨整页，表格数字列左对齐且右列可能吃掉右页边距；详情块固定在底部，与两行表格之间出现 14 行空白，详情状态长行在 100 列被截断；无项目时只剩空表格加空详情线；首次启动卡片垂直节奏散 | 页头 4/3/2/1 行按高度降级并固定 1 行空白 + 分隔线；表格选中行与内容内缩 `PAGE_PAD`，数字列右对齐、Last 左对齐；详情固定 5 行（分隔线 + 项目/路径 + 分支/基准/改动 + 冲突/领先/落后/推送 + 最近提交），行数少时紧跟表格下方留 1 行空白，多时贴底滚动；无项目居中两行空态 + `a Add project`；首次卡片按 blank/标题/副标题/blank/操作/blank/Keys 排列 |
| Changes（含全屏/堆叠/空态） | 模式行/提示/分隔线/内容四行紧贴；untracked 提示在 100 列被截断 `press b for the base diff…`；堆叠布局固定占 42% 留下空列表死区；文件列表无滚动条；补丁标题头部省略把项目名截成 `…e/…`；空改动仍显示左右空壳 `No changes` + `No changes · working tree clean`；目录统计 `+13 −3` 与单文件 `1 files` 不统一；全屏模式行贴屏幕第 0 行 | 页头 = 模式行 + 可选提示 + 1 行空白 + 分隔线；短句 untracked 提示中英文均不截断；列表/补丁各加 `. Files / 标题` 标题行 + 分隔线对齐；堆叠列表高度随行数在 4..42% 间自适应；列表补滚动条；补丁标题中等宽度显示 `project/…/filename`；空改动整块居中两行空态（主句 + 键帽分色 `w/S/b Mode`）；统计统一单空格与 `1 file` 单数；全屏顶部留 1 行；分栏标题统一 `elide_start` 保留尾部 |
| Activity | 标题直接贴 tabs 与分隔线，日志贴分隔线；滚动偏移与行数计数共用右侧位置时互相覆盖 | 标题 + 1 行空白 + 分隔线；右侧状态优先显示 `↑ offset`，否则显示行数；日志区与滚动条分列 |
| Settings | 固定 10 行、标题偏移 1 格、内边距 1、无顶部留白、3 行死空白、hint 同色、屏幕 footer 重复 | 动态 11/13 行、pad X2/Y1、标题与正文同列（左列 +3）、固定空白节奏、键帽分色 hints、底部槽位可点关闭、主 footer 清空 |
| Help | 固定 24 行、顶部/底部贴边、标题偏移、滚动条紧贴边框、屏幕 footer 重复 `esc Close / j/k Scroll` | 动态 `lines + 6` 上限 28；pad 2 后滚动条与边框之间保留 1 格；顶部/底部 1 行空白；footer 按钮 + 右侧键帽 hint；主 footer 清空 |
| Palette / Picker | 固定高度导致 3 项 Picker 有 8 行空白；搜索行/分隔线/列表无空行；hint 为单色整串；Palette 不 dim 背景；Picker 中文 hint 顺序错乱；全局 footer 重复 hints | 高度 = `3 + items + 6`（20 项 Palette 29、3 项 Picker 12、1 项 Picker 10）封顶 30；结构改为搜索行 → blank → 分隔线 → 列表；hint 拆成键帽/动作组件（`Search` 中文补译）；Palette 进入 dim 浮层；移除 Picker 预翻译 hint 字段；主 footer 清空；列表滚动条在 pad 区内不与正文相贴 |
| Input（Run） | 固定 7+detail 高度但内容实际分散；body 内 hint 重复 `enter Run · esc Cancel` 与 footer 按钮/屏幕 footer 三重重复；错误行无 `!` | 高度 `5 + detail + 6`（2 条 detail = 13）；label → field → blank → detail → blank → hint/error；hint 只保留 `Runs through sh -c`；错误统一 `! message`；主 footer 清空 |
| Confirm（普通/危险/toggle） | toggle 被推到底部导致正文与 toggle 间 3 行空白；危险提示长行在 66 列被截断；toggle 前无留白但紧挨 footer；长计划无折行 | 高度随折行后的实际行数计算 + 4 行 toggle 区 + 6，上限 28；长行按内容宽度折行（中文按字符宽）保留全部信息；正文与 toggle 固定 1 行空白；toggle 键帽强调色；危险确认 120 列仍完整显示 `AGENTS.md, ignored files`；普通确认最小高度 8 且无死空白 |
| Agents（Tools / Name） | tools 高度偏紧但 footer 重复；name 固定 14 行却内容拉长到 10 行状态，预览长句在 100/80 被截断，hint 重复屏幕 footer，字段/输入/预览缺少分组空白 | Tools 高度 `2 + rows + message?2 + 6`（2 工具=11），说明 → blank → 列表 → 可选 blank+状态；Name 结构化为 10 行=16：路径/工具 → blank → 项目名标签/输入 → blank → 预览 → 说明 → blank → 状态；预览文案压缩为 `Create Orca project “…”` / `Reuse …` 在 100/80 完整；主 footer 清空 |
| Theme | 固定 23 行且 swatches/Current 位置按旧内容宽手写，102/100 可能漂移；标题偏移、footer 数量与按钮拥挤、屏幕 footer 重复 | 动态 `themes + 6`（19 主题=25）；按新内容宽 54 重排 marker/dot/name(20)/swatches(26)/Current(36)；标题/正文对齐；主 footer 清空 |
| Build/Add 向导 | 固定 30 行：3 个项目的 Projects 步骤底部空 17 行、Preview 空 14 行、Bases 空 20 行；步骤条/分隔线/内容贴在一起；预览表用字符数 `{:<16}` 填充导致中文表头与数据错位；分支+意图同一行在 80 列被截断；正文 hint 与 footer 重复 | 每步计算 `content_rows`：Projects=5+N（3 项=17）、Intent=5（14）、Name 15/16、Bases=13、Preview=18；结构=步骤条 → blank → 分隔线 → 内容 → blank → footer；预览表按显示宽度计算列宽，中英文列对齐；Branch/Intent 拆行；Preview/Name/Bases 语义化 hint；主 footer 清空；`actions/build.rs` 滚动步长复用同一 `build_body_height` 公式 |
| Context 菜单 | 高度 items+2、内容贴边框、宽度估算加 8 不准确、中文条目宽窄变化溢出风险 | 高度 `items + 4`（上下 1 行空白），宽度按 `2 + label + 2 + hint + 2*pad + 2 边框` 精确计算后 clamp 24..56；标题与内容同列；不 dim 背景并保留屏幕底部 context hints |
| Toast / Update / 小终端 | Toast 紧贴 footer 无空行；更新提示居中锚点可能压住品牌；小终端保护保持 | Toast 距右 2 格、距 footer 1 行空白；更新提示右对齐到右 `PAGE_PAD` 且与品牌保持 ≥2 格；小终端保护文案不变并继续有测试 |
| 测试与规范 | 只有 `contains` 断言，无纵向/对齐/快照验证；旧测试接受固定高度 10/24 等坏布局 | `UI.md` 增补纵向节奏、顶部 chrome 信息架构、弹窗 anatomy/动态高度公式、文案格式与逐屏验收清单；新增 35 份整屏 golden 与布局不变量测试（见下） |

## 新增/更新的规范与快照测试

- 规范：`UI.md` 新增/重写第 1、2、4、5、8、9 节，明确 1 行间距档位、`CHROME_GAP`/`SECTION_GAP`、`MODAL_PAD_X=2`/`MODAL_PAD_Y=1`/`MODAL_FOOTER_GAP=1`/`MODAL_CHROME_HEIGHT=6`、tabs 与 mode 两套视觉语言、`Status`/`Diff` 时间标签、右侧摘要与全屏按钮顺序及溢出优先级、各弹窗高度公式、确认折行与双语文案格式。
- 整屏 golden：`crates/grazing-tui/tests/snapshots/` 共 35 份人工审阅快照，覆盖中英文与 120×36、100×30、80×24：Overview（英/中）、Changes（英/中、全屏、空态、100/80 堆叠）、Activity（英/中）、Settings（英/中）、Help、Palette、Context、Picker、Input、Confirm（普通/危险、中英）、Agents tools/name、Theme、Build Projects/Intent/Name/Bases/Preview（英/中）、首次启动空态、Update notice、Toast。
- 布局不变量：`ui/tests/layout.rs` 断言 tabs 行/摘要/模式行的精确列位置、左右 2 格页边距、tabs 与 mode 的样式（active tab 无 accent 底 + 下划线；active mode 用 `control_active` 不抢焦点）、`Status just now`/`Diff just now` 各只出现一次且宽度收缩顺序正确、弹窗标题/正文/footer 起点对齐、顶部/底部/footer 前空白行、footer hints 键帽与动作分色、提示不重复、全部弹窗的高度随内容变化（Settings 11/13、Theme 25、Picker 12/10、Palette 29、Build 15/17/14/18、Agents 11/16、Input 13、Confirm 8）、所有 golden 行宽保持终端宽度、中文预览表列对齐、确认长行折行不丢内容。
- 既有测试同步更新：`views`/`overlays`/`settings`/`preview` 等测试改用新文案与动态高度断言；`NO_COLOR`/monochrome、窄终端 40×8、主题配置、点击命中与滚动测试继续通过。
- Web 演示：`apps/docs/src/tui-demo` 同步新 tabs/mode 视觉、`Status`/`Diff` 标签、短句 untracked 提示、单文件统计、`Files` 列表头、Changes 空态、Overview 详情拆行与表格右对齐、弹窗内边距/footer 键帽 hints/动态高度、Build 步骤间距与 Branch/Intent 拆行、移除重复的 context foot；新增中文词条并同步 `tui-*.css`；`npm run build` 通过。
- 本地完整检查结果见 PR 描述。

## 本地检查结果

- `cargo fmt --all --check`：通过。
- `cargo clippy --locked --all-targets -- -D warnings`：通过。
- `cargo test --locked --all-targets`：全部通过（`grazing-tui` 109 项，含 35 份整屏 golden 与布局不变量/适配/主题/命中测试；其余 crate 测试全通过）。
- `scripts/check-core-boundary.sh`：通过。
- `scripts/check-line-limit.sh`：通过（290 files checked, limit 500）。
- `scripts/check-windows.sh`：通过（Windows target clippy）。
- `cd apps/docs && npm run build`：通过（`tsc --noEmit && vite build`）。
