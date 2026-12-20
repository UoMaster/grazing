# 设计稿载体说明（非产品代码）

`design/desktop/mockups/` 只用于产出 `design/desktop/screens/*.png` 高保真视觉稿，不是生产实现，不依赖 Electron、React 或任何 npm 包，不需要 `npm install`，也没有 `node_modules`。

## 目录

- `screens/*.html`：8 个静态页面，固定 1512×982 视口，全部使用系统字体（SF Pro / PingFang SC / SF Mono），图标为内联 SVG，无外部资源。
- `css/tokens.css`：语义颜色与字体 token（暗色默认 + `.theme-light`）。
- `css/base.css`、`overlay.css` 与各屏 CSS：窗口外壳、侧栏、工具栏、按钮、浮层与逐屏样式。
- `scripts/render.mjs`：用本机 Chrome（headless，CDP）+ Node 内置 WebSocket 截图，输出 2× PNG（3024×1964）到 `../screens/`，并输出视口溢出/意外裁切诊断。

## 重新渲染

要求：macOS，本机安装 Google Chrome，Node ≥ 24（用于内置 WebSocket/fetch）；不需要任何 npm 依赖。

```sh
node design/desktop/mockups/scripts/render.mjs
node design/desktop/mockups/scripts/render.mjs 03-diff
CHROME_PATH="/path/to/chrome" node design/desktop/mockups/scripts/render.mjs
```

直接双击 `screens/*.html` 也可以离线浏览（04/05/06 通过相对 iframe 复用 01/02 作为背景）。

## 数据与真实性

- 01 / 02 / 03 / 06：来自 2026-12-20 只读访问本机 Core v0.11.1 的真实快照、状态、补丁与删除计划；03 的 `nuxt.config.ts` 补丁与 02 的 `appConfig.ts` 预览为真实 patch 文本（02 仅显示部分片段）。
- 04：项目、基准分支、源目录与 AGENTS.md 情况来自真实数据；待创建的工作区名称 `feat-browser-sdk-origin` 与意图为示例。
- 07：Orca 可用、界面语言 zh-CN、用量/版本来自真实数据；外观/动态效果/窗口偏好为桌面端本机偏好设计。
- 08：断连状态为设计示意（错误码 `core_unavailable` 为客户端侧分类，接口错误遵循 Core 的 `{ error: { code, message } }` 结构）。
- 所有截图为干净主稿，不含标注、水印或浏览器控件；时间统一以 2026-12-20 11:19 左右的静态快照呈现。

正式方案见 `../PRODUCT_AND_DESIGN.md`；总览页见 `../index.html`。
