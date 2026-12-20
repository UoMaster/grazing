# Grazing Desktop 验证报告（摘要）

完整报告见 [`verification/VERIFICATION.md`](verification/VERIFICATION.md)。

- 自动化：Vitest 3 文件 / 18 测试通过；Playwright Electron 10 spec / 47 测试通过（含 `changes-flow.spec.ts` 新交互回归）；axe-core WCAG 2.1 A/AA 自动扫描 0 critical/serious。
- 真实渲染截图：`verification/screenshots/` 共 15 张（3024×1964，1512×982@2x），含详情 Tab 内改动（`04-changes-tab.png`）、专注阅读（`05-diff-focus.png`）、退出返回与焦点恢复（`06-changes-tab-returned.png`）；检查数据在 `verification/screenshots/manifest.json`。
- 老板反馈修复：
  - 详情 Tab 栏 `.wd-tabs-wrap` 补齐与 header/body 一致的 32px 水平内缩；实测 `titleLeft=280`、`tabsLeft=280`、`delta=0`、`tabsRight=1480`（视口 1512），修复前 Tab 贴内容左边界 248px。
  - 侧栏选中项内缩/圆角/强调条与设计稿 02 像素包围盒及计算样式一致（8px 内缩、6px 圆角、2px 强调条），无需改动，检查值写入 manifest。
  - 交互调整：改动默认在工作区详情 `改动` Tab 内打开（保留侧栏/面包屑/头部/Tab）；全屏“专注阅读”为二级操作（按钮、`⇧⌘D`、命令面板“专注阅读改动”），`esc`/“退出专注”返回详情改动 Tab 并还原焦点与所选文件；命令面板/快捷键/总览检查器/移除弹窗/设置预览默认均进入详情改动 Tab。
- 真实 Core 只读验证：打包 app 连接 Core v0.11.1，仅 GET/SSE，观测 3 工作区 / 8 项目、详情 3 项目、嵌入改动与文件树；结果 `verification/real-core-readonly.json`。
- 性能基准（M4 Pro / 48 GB / macOS 27.3，5 次中位数，`benchmarks/results.json`）：
  - 冷启动到首屏：**297.25 ms**（spawn→ready 407 ms）— 达标；首次新签名启动 spawn 有一次性 LaunchServices 校验 3.77 s。
  - 大 diff 首屏（6,670 配对行 / 1.01 MB）：**53.25 ms** — 达标（≤200 ms）。
  - 5 秒连续滚动：**119.97 fps**，p95 8.9 ms，长任务 0，掉帧 0 — 达标。
  - idle RSS：**469.7 MiB**（硬门槛 ≤300 MiB，未达标；Electron 栈，同机 baseline 约 421 MiB）。
  - 大 diff 内存增量：**+128.1 MiB**（目标 ≤80 MiB，未达标；滚动后 729.2 MiB）。
  - 打包：`.app` 268.63 MiB、DMG 128.22 MiB、asar 10.78 MB；ad-hoc + hardened runtime 校验通过，DMG CRC 有效。
- 发布待办：未配置 Developer ID / 公证凭据 / 更新 feed；`release:check` 返回未就绪，`spctl` 拒绝 ad-hoc 包属预期；配置后运行 `release:mac` 并补公证/装订验证。
- 已知限制：所有写/破坏性流程仅在隔离 mock Core 验证；截图不含原生红绿灯（页面内容区截图）；视觉夹具使用临时 HOME 显示绝对路径；VoiceOver 人工走查未执行。
