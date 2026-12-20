# Diff Bake-off 报告

数据来源：`node scripts/diff-bakeoff.mjs` → [`benchmarks/diff-bakeoff.json`](diff-bakeoff.json)

结论：**保留自研只读 diff 阅读器**（Lezer 解析/高亮 + fast-diff 词级 + `diff` 行对齐 + TanStack Virtual 虚拟滚动 + 自定义文件树/hunk/省略条/查找/设计 token），CodeMirror 6 `@codemirror/merge` 作为对照基线继续保留在 `devDependencies`，不进入运行时 bundle。

## 计时

| 语料 | patch 大小 / 行数 | 解析+高亮（5 次中位数，Node SSR） | 词级 diff 抽样 | CM6 MergeView 创建（jsdom，3 次中位数） |
| --- | --- | --- | --- | --- |
| 真实 fixture `appConfig.ts` | 480 B / 11 行 | 0.40 ms | 2 配对行 0.001 ms | 1.79 ms |
| 真实 fixture `nuxt.config.ts` | 1,532 B / 29 行 | 0.52 ms | 1 配对行 0.001 ms | 2.18 ms |
| 合成 `module-01.ts` | 18,118 B / 176 行 | 6.21 ms | 175 配对行（抽 40 行 0.010 ms） | 3.28 ms |
| 合成 `session-manager.ts` | 1,014,119 B / 6,671 行（6,670 配对） | 181.54 ms（parse 1.83 ms + highlight 182.51 ms） | 6,670 配对行（抽 40 行 0.013 ms） | 4.26 ms（jsdom 无布局/绘制，指示值） |

说明：
- 生产路径中解析/高亮在 Worker 内执行；大 patch（>2,000 侧行）采用渐进流程：先同步解析（~3 ms）渲染首行，Worker 后台高亮（~145 ms）后应用 token。应用实测大 diff 首屏 53.25 ms、滚动 119.97 fps。
- CM6 MergeView 在 jsdom 中创建，不包含真实布局、绘制、滚动或编辑器扩展完整成本，仅用于技术选型量级对照，不是公平的浏览器性能结论。

## 依赖体积（node_modules 原始磁盘）

- 我们的 diff 栈（`@lezer/common`、`@lezer/highlight`、`@lezer/javascript`、`@lezer/json`、`@lezer/css`、`@lezer/python`、`@lezer/rust`、`@lezer/html`、`@lezer/markdown`、`@lezer/xml`、`@lezer/yaml`、`fast-diff`、`diff`、`@tanstack/react-virtual`、`@tanstack/virtual-core`）：2.53 MiB
- CM6 merge 栈（`@codemirror/merge`、`@codemirror/state`、`@codemirror/view`、`@codemirror/language`、`@codemirror/lang-javascript`、`@codemirror/search`、`@codemirror/commands`）：2.17 MiB
- 两者重合的 Lezer 包约 1.92 MiB；实际渲染包中我们的初始 bundle 为 1.70 MiB JS（gzip 前）且全部 Lezer 只在 Worker/懒加载回退块中。

## 取舍理由

1. 需求是只读检视：需要文件树、hunk 导航、省略行提示、文件内查找、只对可见配对行做词级高亮、精确设计 token 与布局；CM6 merge 是编辑器式视图，关闭编辑、重做 gutter/底色/省略条/词级 diff 与可访问性语义仍需大量工作。
2. 自研管线把解析/高亮放到 Worker 并实现渐进高亮，避免大 patch 首次渲染等待全部语法高亮；1.01 MB / 6,670 配对行应用首屏 53 ms、5 秒滚动 119.97 fps。
3. 代价：需要维护文件树/行模型/虚拟化与查找的代码；若未来要做批注、编辑或合并操作，应重新评估 CM6 并在真实浏览器内用相同语料复测首屏、滚动与内存。
