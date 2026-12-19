# AGENTS.md

1. 代码中不能出现任何注释。
2. 性能是考虑最多的因素：开发每一项功能时，优先选择性能更优的设计与实现。
3. 每个命令都必须支持纯参数的非交互调用，供程序和批处理使用；
4. 单文件代码不得超过 500 行

## Core 架构

1. `grazing-domain` 拥有 registry、Git/worktree、status、diff、usage 领域行为；`grazing-core` 拥有 job 执行、事件和 CLI bridge；`grazing-server` 只做 HTTP/SSE/鉴权/服务生命周期。现有 CLI 命令通过 `grazing api` 把领域行为暴露给 Core；客户端不得依赖 domain/core/server。Web、Desktop、TUI 都是客户端。
2. 所有客户端不可引用 Core、Server 或 Domain 的代码。客户端不得依赖 `grazing-core`、`grazing-server`、`grazing-domain`，不得直接读写 registry、Git、workspace 文件，也不得直接执行 `grazing` 业务子命令；只能通过 HTTP/SSE 使用 Core。客户端只允许通过 `grazing-client` 的 service ensure 启动 `grazing serve --service`。
3. 依赖方向固定为 `grazing-schema → grazing-protocol → grazing-core → grazing-server` 和 `grazing-schema → grazing-domain`；`grazing-client` 只依赖 schema/protocol，`grazing-tui` 只依赖 client/schema，`crates/grazing` 是唯一组装入口。
4. `crates/grazing-tui` 和 `crates/grazing-client` 不得出现 `grazing_core`、`grazing_server`、`grazing_domain` 或 domain 模块引用；`grazing-domain` 不得依赖上层；`grazing-core` 不得依赖 transport；`grazing-server` 不得依赖 client/tui。该约束由 `scripts/check-core-boundary.sh` 在 CI 中检查。
5. Server 层只负责 HTTP、鉴权、SSE 和服务生命周期，不写业务逻辑；job 执行在 core，现有领域命令通过 CLI bridge 执行。
6. UI 触发的 registry 写入只经过 Core。CLI 一次性命令可以直接写 registry，但必须持有 `~/.grazing/registry.lock`；Core 不缓存 registry，外部写入后下一次请求会重新加载。
7. job 的准入和执行必须分离：`POST /api/jobs` 只负责准入并立即返回 job id；执行、输出、取消和完成由 Core 负责。job 必须带 `client_id`；同一 workspace 串行（并发请求返回 409），不同 workspace 可以并行。
8. job 输出必须有界；客户端断线不能影响 job 执行。当前 Core 的 job 状态保存在内存中；Core 重启后，客户端必须把之前 running 的 job 视为 interrupted，不能假装成功。
9. 事件流只负责实时；客户端重连后必须重新拉取 snapshot，并以 Core 的 job 日志为准补显示。事件必须一次编码，每个连接使用独立有界队列，慢客户端不能拖住其他客户端。
10. Core 懒启动、启动后常驻、不自动休眠；关闭 TUI/Web/Desktop 不停止 Core。只有显式 `grazing service stop`、版本升级或用户明确选择“退出并停止”才停止。升级时必须先处理正在运行的 job。
11. 新增 Core 能力必须先定义 `grazing-schema` 中的数据类型和 `grazing-protocol` 中的路径/事件/请求响应，再实现 Core 和客户端；客户端不得解析 CLI 文本输出代替 API。
12. API 错误统一为 `{ "error": { "code": "...", "message": "..." } }`；客户端按 code 分支，不匹配 message。
13. Core 默认只监听 `127.0.0.1`，使用 `~/.grazing/service.json` 中的随机 token；必须校验 Origin，拒绝跨站请求。远程访问默认关闭。
14. 交互式流程（创建向导、确认弹窗、登录输入）留在客户端；Core 只提供原子查询和命令，不保存客户端向导状态。
15. 修改 API 或事件时，必须同时更新 schema、protocol、domain、core、server、client、tui 和对应测试；客户端不得复制一套不一致的类型。

## 文档
1. 新增功能后要更新 Web 文档
2. 更新或者新增 tui 相关的功能要在 web 文档 tui 处做模拟交互
3. TUI 视觉、组件、文案与交互规范见 `UI.md`；所有 TUI 与 `apps/docs` 的 TUI 模拟改动必须遵守。
