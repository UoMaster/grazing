# Grazing Desktop 验证报告（摘要）

完整报告见 [`verification/VERIFICATION.md`](verification/VERIFICATION.md)。

- 自动化：Vitest 3 文件 / 18 测试通过；Playwright Electron 10 spec / 48 测试通过（含 `changes-flow.spec.ts` 新交互回归与浅色 diff gutter 专项）；axe-core WCAG 2.1 A/AA 自动扫描 0 critical/serious。
- 真实渲染截图：`verification/screenshots/` 共 17 张（3024×1964，1512×982@2x），含详情 Tab 内改动（`04-changes-tab.png`）、专注阅读（`05-diff-focus.png`）、退出返回与焦点恢复（`06-changes-tab-returned.png`）、浅色 diff split/unified（`13-diff-light-split.png`、`14-diff-light-unified.png`）；检查数据在 `verification/screenshots/manifest.json`。
- 老板反馈修复：
  - 详情 Tab 栏 `.wd-tabs-wrap` 补齐与 header/body 一致的 32px 水平内缩；实测 `titleLeft=280`、`tabsLeft=280`、`delta=0`、`tabsRight=1480`（视口 1512），修复前 Tab 贴内容左边界 248px。
  - 侧栏选中项内缩/圆角/强调条与设计稿 02 像素包围盒及计算样式一致（8px 内缩、6px 圆角、2px 强调条），无需改动，检查值写入 manifest。
  - 交互调整：改动默认在工作区详情 `改动` Tab 内打开（保留侧栏/面包屑/头部/Tab）；全屏“专注阅读”为二级操作（按钮、`⇧⌘D`、命令面板“专注阅读改动”），`esc`/“退出专注”返回详情改动 Tab 并还原焦点与所选文件；命令面板/快捷键/总览检查器/移除弹窗/设置预览默认均进入详情改动 Tab。
- 浅色 diff 修复（老板反馈）：统一视图/并排视图中旧/新行号、gutter、hunk、省略条、增删行、词级与查找高亮全部改用浅色 token；修复 `.unified-row.side.context .ln.old-ln` 优先级覆盖导致的暗色旧行号底（#0c100e）；浅色 `--diff-add-text`/`--diff-del-text` 调整为 `#1b6a40`/`#a32a31`，gutter 合成背景对比度由 4.13/4.35 提升到 ≥4.81/5.13。新增 E2E 扫描 light split/unified/working/staged/base 均 0 axe 违规；截图 `13-diff-light-split.png`、`14-diff-light-unified.png` 可见 zhilin-agent/.env.example 旧行号列为浅色 gutter。
- 真实 Core 只读验证：打包 app 连接 Core v0.11.1，仅 GET/SSE，观测 3 工作区 / 8 项目、详情 3 项目、嵌入改动与文件树；结果 `verification/real-core-readonly.json`。
- 性能基准（M4 Pro / 48 GB / macOS 27.3，5 次中位数，`benchmarks/results.json`）：
  - 冷启动到首屏：**301.76 ms**（spawn→ready 412 ms）— 达标；首次新签名启动 spawn 有一次性 LaunchServices 校验 1.97 s。
  - 大 diff 首屏（6,670 配对行 / 1.01 MB）：**51.20 ms** — 达标（≤200 ms；内部 DOM 提交 30.7–33.1 ms）。
  - 5 秒连续滚动：**119.96 fps**，p95 9.5 ms，长任务 0，掉帧 0 — 达标。
  - idle RSS：**467.0 MiB**（硬门槛 ≤300 MiB，未达标；Electron 栈，同机 baseline 约 421 MiB）。
  - 大 diff 内存增量：**+128.8 MiB**（目标 ≤80 MiB，未达标；滚动后 725.3 MiB）。
  - 打包：`.app` 268.66 MiB、DMG 128.65 MiB、asar 10.78 MB；ad-hoc + hardened runtime 校验通过，DMG CRC 有效。
- 发布待办：未配置 Developer ID / 公证凭据 / 更新 feed；`release:check` 返回未就绪，`spctl` 拒绝 ad-hoc 包属预期；配置后运行 `release:mac` 并补公证/装订验证。
- 已知限制：所有写/破坏性流程仅在隔离 mock Core 验证；截图不含原生红绿灯（页面内容区截图）；视觉夹具使用临时 HOME 显示绝对路径；VoiceOver 人工走查未执行。
