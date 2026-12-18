pub fn lookup(en: &str) -> Option<&'static str> {
    match en {
        "  {action} · changes {changes} · unpushed {unpushed} · unmerged {unmerged} (base {base})" => {
            Some(
                "  {action} · 改动 {changes} · 未推送 {unpushed} · 未合并 {unmerged}（base {base}）",
            )
        }
        "1 change" => Some("1 个改动"),
        "1 conflict" => Some("1 个冲突"),
        "1 project" => Some("1 个项目"),
        "1 untracked file not included in this diff · press b for the base diff including new files" => {
            Some("有 1 个未跟踪文件未包含在此 diff 中 · 按 b 查看包含新文件的 base diff")
        }
        "3 names" => Some("3 个名称"),
        "?   keys" => Some("?   按键"),
        "AGENTS.md copied from {path}" => Some("从 {path} 复制 AGENTS.md"),
        "BASE" => Some("基准"),
        "Nothing" => Some("无"),
        "PROJECT" => Some("项目"),
        "WORKTREE" => Some("工作树"),
        "a job is already running" => Some("已有任务正在运行"),
        "activity" => Some("活动"),
        "add 1 project to {workspace}" => Some("向 {workspace} 添加 1 个项目"),
        "add project" => Some("添加项目"),
        "add projects" => Some("添加项目"),
        "add {count} projects to {workspace}" => Some("向 {workspace} 添加 {count} 个项目"),
        "agent tools · {workspace}" => Some("代理工具 · {workspace}"),
        "ahead" => Some("领先"),
        "ahead {count}" => Some("领先 {count}"),
        "ahead/behind use local refs and do not fetch; press F to fetch" => {
            Some("领先/落后基于本地引用且不会自动 fetch；按 F 获取最新")
        }
        "ahead/behind vs local base ref (not fetched) · F fetch" => {
            Some("领先/落后相对本地 base 引用（未 fetch）· F 获取最新")
        }
        "all" => Some("全部"),
        "all projects" => Some("全部项目"),
        "apply" => Some("应用"),
        "asking the model for three branch names…" => Some("正在向模型请求三个分支名称…"),
        "attach" => Some("附加"),
        "attach failed: {error}" => Some("附加失败：{error}"),
        "attach this workspace to an agent tool" => Some("将此工作区附加到代理工具"),
        "attach to agent tool" => Some("附加到代理工具"),
        "attaching…" => Some("正在附加…"),
        "back" => Some("返回"),
        "base" => Some("基准"),
        "base branches" => Some("基准分支"),
        "base · {project}" => Some("基准 · {project}"),
        "binary" => Some("二进制"),
        "blocked: {reason}" => Some("已拦截：{reason}"),
        "branch is checked out in {path}" => Some("分支已在 {path} 检出"),
        "branch name" => Some("分支名称"),
        "branch name is missing" => Some("缺少分支名称"),
        "branch {branch}" => Some("分支 {branch}"),
        "branch {branch} already exists in {project}" => Some("{project} 中已存在分支 {branch}"),
        "branch {branch} is checked out in {path}; remove that worktree first" => {
            Some("分支 {branch} 已在 {path} 检出；请先移除那个 worktree")
        }
        "branches" => Some("分支"),
        "branches are kept in their source projects" => Some("分支将保留在源项目中"),
        "branches are still loading" => Some("分支仍在加载"),
        "branches will be deleted from their source projects" => Some("将从源项目删除分支"),
        "cancel" => Some("取消"),
        "cannot check existing Orca projects: {error}" => Some("无法检查已有 Orca 项目：{error}"),
        "cannot delete branch {branch} in {project}: project directory {source} is missing; keep branches" => {
            Some("无法在 {project} 删除分支 {branch}：项目目录 {source} 缺失；请保留分支")
        }
        "cannot determine the workspace group" => Some("无法确定工作区分组"),
        "cannot load removal plan: {error}" => Some("无法加载删除计划：{error}"),
        "cannot open {label}: {error}" => Some("无法打开{label}：{error}"),
        "cannot remove the last project; remove the workspace instead" => {
            Some("不能移除最后一个项目；请改为删除整个工作区")
        }
        "cannot save settings: {error}" => Some("无法保存设置：{error}"),
        "cannot use {path} as the workspace group because it is an existing workspace" => {
            Some("不能将 {path} 用作工作区分组，因为它已是一个工作区")
        }
        "change" => Some("修改"),
        "changes" => Some("改动"),
        "changes apply immediately and are saved globally" => Some("修改立即生效并全局保存"),
        "changes · all / project" => Some("改动 · 全部 / 单项目"),
        "checking existing Orca projects…" => Some("正在检查已有 Orca 项目…"),
        "checking for updates" => Some("正在检查更新"),
        "choose" => Some("选择"),
        "choose a base branch for {project}" => Some("为 {project} 选择基准分支"),
        "clean" => Some("干净"),
        "clear" => Some("清除"),
        "click" => Some("点击"),
        "clipboard unavailable" => Some("剪贴板不可用"),
        "close" => Some("关闭"),
        "command" => Some("命令"),
        "command palette" => Some("命令面板"),
        "commits behind the local base ref" => Some("落后本地 base 引用的提交数"),
        "commits not pushed to the remote" => Some("未推送到远端的提交数"),
        "commits on top of the local base ref" => Some("位于本地 base 引用之上的提交数"),
        "confirm" => Some("确认"),
        "confirming attaches the workspace folder and opens or switches to Orca" => {
            Some("确认后将附加工作区文件夹并打开或切换到 Orca")
        }
        "conflict" => Some("冲突"),
        "context menu" => Some("上下文菜单"),
        "copied {label}" => Some("已复制{label}"),
        "copy / open path" => Some("复制 / 打开路径"),
        "copy path" => Some("复制路径"),
        "copy project path" => Some("复制项目路径"),
        "copy workspace path" => Some("复制工作区路径"),
        "core disconnected" => Some("Core 已断开连接"),
        "create an Orca project for this workspace" => Some("为当前工作区创建 Orca 项目"),
        "create {reference}" => Some("创建 {reference}"),
        "current" => Some("当前"),
        "delete branches" => Some("删除分支"),
        "delete {branch}" => Some("删除 {branch}"),
        "deletes the entire workspace directory, including non-Git files (AGENTS.md, ignored files)" => {
            Some("将删除整个工作区目录，包括非 Git 文件（AGENTS.md、被忽略的文件等）")
        }
        "describe the change in any language · the model returns three branch names" => {
            Some("用任意语言描述改动 · 模型会返回三个分支名称")
        }
        "detached" => Some("detached"),
        "diff this project" => Some("查看此项目的 diff"),
        "directory" => Some("目录"),
        "disk {value}" => Some("磁盘 {value}"),
        "download from GitHub Releases and verify the checksum" => {
            Some("从 GitHub Releases 下载并校验校验和")
        }
        "drag" => Some("拖动"),
        "ends" => Some("两端"),
        "enter a command" => Some("输入命令"),
        "enter change · c preview" => Some("回车修改 · c 预览"),
        "enter choose · type to filter · esc back" => Some("回车选择 · 输入以筛选 · esc 返回"),
        "enter generate · tab type a name yourself · esc back" => {
            Some("回车生成 · tab 自己输入名称 · esc 返回")
        }
        "enter run · esc close · type to search" => Some("回车运行 · esc 关闭 · 输入以搜索"),
        "enter scan · tab projects" => Some("回车扫描 · tab 项目列表"),
        "enter use · r regenerate · tab type a name · esc back" => {
            Some("回车使用 · r 重新生成 · tab 输入名称 · esc 返回")
        }
        "error" => Some("错误"),
        "esc {action}" => Some("esc {action}"),
        "everywhere" => Some("通用"),
        "exec {command}" => Some("执行 {command}"),
        "exit full" => Some("退出全屏"),
        "f exit" => Some("f 退出"),
        "f full" => Some("f 全屏"),
        "fetch" => Some("获取"),
        "fetch remotes" => Some("获取远端更新"),
        "fetch remotes and refresh status" => Some("获取远端更新并刷新状态"),
        "fetch remotes for {reference} and refresh status" => {
            Some("为 {reference} 获取远端更新并刷新状态")
        }
        "fetch {reference}" => Some("获取 {reference}"),
        "fetching agent tools…" => Some("正在获取代理工具…"),
        "files" => Some("文件"),
        "files modified in the project" => Some("项目中已修改的文件数"),
        "files with merge conflicts" => Some("存在合并冲突的文件数"),
        "filter" => Some("筛选"),
        "filter workspaces" => Some("筛选工作区"),
        "first / last" => Some("第一个 / 最后一个"),
        "fold" => Some("折叠"),
        "fold tree / pan focused patch" => Some("折叠文件树 / 平移聚焦的补丁"),
        "force" => Some("强制"),
        "force branch" => Some("强制分支"),
        "force branch delete" => Some("强制删除分支"),
        "force dirty worktrees" => Some("强制移除有改动的 worktree"),
        "force removal of dirty worktrees" => Some("强制移除有未提交改动的 worktree"),
        "force-delete branches with unpushed or unmerged commits" => {
            Some("强制删除存在未推送或未合并提交的分支")
        }
        "full" => Some("全屏"),
        "fullscreen changes" => Some("全屏查看改动"),
        "general" => Some("通用"),
        "git status" => Some("Git 状态"),
        "grazing is up to date" => Some("grazing 已是最新版本"),
        "grazing v{latest} is up to date" => Some("grazing v{latest} 已是最新版本"),
        "history" => Some("历史"),
        "in workspace" => Some("已在工作区"),
        "inspecting" => Some("检查中"),
        "inspecting workspace…" => Some("正在检查工作区…"),
        "inspecting…" => Some("检查中…"),
        "intent" => Some("意图"),
        "intent {intent}" => Some("意图 {intent}"),
        "invalid workspace name {name}: not a valid Git branch name" => {
            Some("无效的工作区名称 {name}：不是有效的 Git 分支名")
        }
        "j/k move · enter or space change · esc close" => {
            Some("j/k 移动 · 回车或空格切换 · esc 关闭")
        }
        "j/k preview · ↵ apply · esc cancel" => Some("j/k 预览 · ↵ 应用 · esc 取消"),
        "j/k scroll · esc close" => Some("j/k 滚动 · esc 关闭"),
        "job is still starting" => Some("任务仍在启动"),
        "just now" => Some("刚刚"),
        "keep" => Some("保留"),
        "keep branches" => Some("保留分支"),
        "keep branches in the source project" => Some("在源项目中保留分支"),
        "keys" => Some("按键"),
        "language" => Some("语言"),
        "language · {language}" => Some("语言 · {language}"),
        "last" => Some("最新提交"),
        "last {hash} {subject} · {when}" => Some("最新 {hash} {subject} · {when}"),
        "loading" => Some("加载中"),
        "loading branches…" => Some("正在加载分支…"),
        "loading patch…" => Some("正在加载补丁…"),
        "loading preview…" => Some("正在加载预览…"),
        "loading removal plan…" => Some("正在加载删除计划…"),
        "loading…" => Some("加载中…"),
        "local refs" => Some("本地引用"),
        "lowercase letters, digits, and single hyphens · this is also the directory name" => {
            Some("小写字母、数字和单个连字符 · 同时作为目录名")
        }
        "main" => Some("主区域"),
        "mem {value}" => Some("内存 {value}"),
        "menu" => Some("菜单"),
        "missing" => Some("缺失"),
        "mode" => Some("模式"),
        "mouse" => Some("鼠标"),
        "move" => Some("移动"),
        "move selection" => Some("移动选择"),
        "multi-project git worktrees" => Some("多项目 Git worktree 工作区"),
        "n   create your first workspace" => Some("n   创建第一个工作区"),
        "name" => Some("名称"),
        "navigation" => Some("导航"),
        "new" => Some("新建"),
        "new workspace" => Some("新建工作区"),
        "next" => Some("下一步"),
        "next view" => Some("下一个视图"),
        "no AGENTS.md copied" => Some("不复制 AGENTS.md"),
        "no branches found in {project}" => Some("{project} 中没有分支"),
        "no changes" => Some("没有改动"),
        "no changes · working tree clean" => Some("没有改动 · 工作区干净"),
        "no commits" => Some("没有提交"),
        "no diff loaded" => Some("尚未加载 diff"),
        "no matches" => Some("没有匹配项"),
        "no projects" => Some("没有项目"),
        "no projects in this workspace · press a to add one" => {
            Some("此工作区没有项目 · 按 a 添加")
        }
        "no projects · change the directory" => Some("没有项目 · 请修改目录"),
        "not available" => Some("不可用"),
        "nowrap" => Some("不换行"),
        "open" => Some("打开"),
        "open directory or focus patch" => Some("展开目录或聚焦补丁"),
        "open overview" => Some("打开概览"),
        "open path" => Some("打开路径"),
        "open project path" => Some("打开项目路径"),
        "open workspace path" => Some("打开工作区路径"),
        "open, focus, or run" => Some("打开、聚焦或运行"),
        "open, menu, or patch" => Some("打开、菜单或补丁"),
        "opened in a new window" => Some("已在新窗口打开"),
        "opened {label}" => Some("已打开{label}"),
        "operations appear here" => Some("操作记录会显示在这里"),
        "overview" => Some("概览"),
        "overview / changes / activity" => Some("概览 / 改动 / 活动"),
        "pan" => Some("平移"),
        "patch" => Some("补丁"),
        "path: {path}" => Some("路径：{path}"),
        "preview" => Some("预览"),
        "preview is not ready" => Some("预览尚未就绪"),
        "previous / next workspace" => Some("上一个 / 下一个工作区"),
        "project" => Some("项目"),
        "project  {project} · {workspace}" => Some("项目  {project} · {workspace}"),
        "project name" => Some("项目名称"),
        "project path" => Some("项目路径"),
        "project {project} is missing" => Some("项目 {project} 缺失"),
        "projects" => Some("项目"),
        "pull" => Some("落后"),
        "pull {count}" => Some("落后 {count}"),
        "push" => Some("推送"),
        "push {count}" => Some("推送 {count}"),
        "quit" => Some("退出"),
        "quit grazing" => Some("退出 grazing"),
        "reading diff…" => Some("正在读取 diff…"),
        "refresh" => Some("刷新"),
        "refreshing" => Some("刷新中"),
        "regenerate" => Some("重新生成"),
        "removal plan is not ready" => Some("删除计划尚未就绪"),
        "remove project" => Some("移除项目"),
        "remove workspace" => Some("删除工作区"),
        "remove workspace from its menu" => Some("从其菜单中删除工作区"),
        "remove {project}" => Some("移除 {project}"),
        "remove {project} from {reference}" => Some("从 {reference} 移除 {project}"),
        "remove {reference}" => Some("删除 {reference}"),
        "removes the project worktree, including non-Git files in it" => {
            Some("将移除项目 worktree，包括其中的非 Git 文件")
        }
        "reset the patch pan" => Some("重置补丁水平位置"),
        "resolve conflicts before continuing" => Some("请先解决冲突再继续"),
        "restart grazing to use v{version}" => Some("重启 grazing 以使用 v{version}"),
        "row" => Some("行"),
        "run" => Some("运行"),
        "run command" => Some("运行命令"),
        "run command in every project" => Some("在每个项目中运行命令"),
        "run in all projects" => Some("在全部项目中运行"),
        "run in this project" => Some("在此项目中运行"),
        "run in {project}" => Some("在 {project} 中运行"),
        "running core jobs must finish before upgrading" => {
            Some("升级前必须等待运行中的 Core 任务完成")
        }
        "runs in all projects" => Some("将在全部项目中运行"),
        "runs in all {count} projects: {projects}" => {
            Some("将在全部 {count} 个项目中运行：{projects}")
        }
        "runs in project: {project}" => Some("将在项目 {project} 中运行"),
        "runs through cmd /C · enter run · esc cancel" => {
            Some("通过 cmd /C 运行 · 回车运行 · esc 取消")
        }
        "runs through sh -c · enter run · esc cancel" => {
            Some("通过 sh -c 运行 · 回车运行 · esc 取消")
        }
        "saving…" => Some("保存中…"),
        "scan" => Some("扫描"),
        "scan the directory first" => Some("请先扫描目录"),
        "scan the source directory first" => Some("请先扫描源目录"),
        "scanning directory…" => Some("正在扫描目录…"),
        "scanning…" => Some("扫描中…"),
        "scope" => Some("范围"),
        "scroll" => Some("滚动"),
        "select" => Some("选择"),
        "select a file" => Some("选择一个文件"),
        "select a file to view patch" => Some("选择文件以查看补丁"),
        "select a workspace first" => Some("请先选择工作区"),
        "select and copy text" => Some("选择并复制文本"),
        "select at least one project" => Some("至少选择一个项目"),
        "settings" => Some("设置"),
        "show or hide the sidebar" => Some("显示或隐藏侧边栏"),
        "sidebar / main" => Some("侧边栏 / 主区域"),
        "skip" => Some("跳过"),
        "source" => Some("来源"),
        "source project directory is missing" => Some("源项目目录缺失"),
        "source {source}" => Some("来源 {source}"),
        "space  {reference}" => Some("工作区  {reference}"),
        "staged" => Some("已暂存"),
        "state changed while this dialog was open; review the updated plan and confirm again" => {
            Some("对话框打开期间状态已变化；请查看更新后的计划并再次确认")
        }
        "stop" => Some("停止"),
        "stop job" => Some("停止任务"),
        "stop this job and every process it started" => Some("停止此任务及其启动的所有进程"),
        "stopped" => Some("已停止"),
        "stopping job" => Some("正在停止任务"),
        "suggestions" => Some("建议"),
        "switched to it" => Some("已切换过去"),
        "sync" => Some("同步"),
        "tab type a name · esc back" => Some("tab 输入名称 · esc 返回"),
        "terminal too narrow for the sidebar" => Some("终端太窄，无法显示侧边栏"),
        "terminal too small" => Some("终端太小"),
        "the job will continue in the background after grazing exits" => {
            Some("退出 grazing 后任务会继续在后台运行")
        }
        "the workspace path is added as a folder project" => Some("工作区路径将作为文件夹项目添加"),
        "theme" => Some("主题"),
        "theme · {name}" => Some("主题 · {name}"),
        "this help" => Some("此帮助"),
        "this workspace has no projects" => Some("此工作区没有项目"),
        "toggle all projects or one" => Some("切换全部项目或单个项目"),
        "tool" => Some("工具"),
        "type a branch name" => Some("输入分支名称"),
        "type a name" => Some("输入名称"),
        "type a project name" => Some("输入项目名称"),
        "type to filter" => Some("输入以筛选"),
        "type to filter commands and workspaces" => Some("输入以筛选命令和工作区"),
        "update check failed: {error}" => Some("检查更新失败：{error}"),
        "update v{latest} available · press u" => Some("有可用更新 v{latest} · 按 u 升级"),
        "updated to v{version} · restart grazing" => Some("已更新到 v{version} · 请重启 grazing"),
        "upgrade" => Some("升级"),
        "upgrade grazing" => Some("升级 grazing"),
        "upgrade grazing to v{version}" => Some("将 grazing 升级到 v{version}"),
        "upgrade or check for updates" => Some("升级或检查更新"),
        "use" => Some("使用"),
        "what are you working on?" => Some("你在做什么？"),
        "will check existing Orca projects before attaching" => Some("附加前将检查已有 Orca 项目"),
        "will create a new Orca project named “{name}”" => Some("将创建新的 Orca 项目“{name}”"),
        "will reuse existing Orca project “{existing}”" => {
            Some("将复用已有 Orca 项目“{existing}”")
        }
        "will reuse existing Orca project “{existing}” and rename it to “{name}”" => {
            Some("将复用已有 Orca 项目“{existing}”并重命名为“{name}”")
        }
        "working" => Some("工作区"),
        "working / staged / base" => Some("工作区 / 已暂存 / 基准"),
        "workspace" => Some("工作区"),
        "workspace directory already exists: {path}" => Some("工作区目录已存在：{path}"),
        "workspace id already exists; choose another workspace name" => {
            Some("工作区 id 已存在；请换一个工作区名称")
        }
        "workspace is missing" => Some("缺少工作区"),
        "workspace name cannot be empty" => Some("工作区名称不能为空"),
        "workspace name cannot be {name}" => Some("工作区名称不能为 {name}"),
        "workspace name cannot contain '@{'" => Some("工作区名称不能包含 '@{'"),
        "workspace name cannot contain control characters" => Some("工作区名称不能包含控制字符"),
        "workspace name cannot contain path separators" => Some("工作区名称不能包含路径分隔符"),
        "workspace name cannot end with '.'" => Some("工作区名称不能以 '.' 结尾"),
        "workspace name cannot end with '.lock'" => Some("工作区名称不能以 '.lock' 结尾"),
        "workspace name cannot start or end with whitespace" => Some("工作区名称首尾不能有空白"),
        "workspace name cannot start with '-'" => Some("工作区名称不能以 '-' 开头"),
        "workspace path" => Some("工作区路径"),
        "workspace {reference} · branch {branch} · projects {projects} · bases {bases}" => {
            Some("工作区 {reference} · 分支 {branch} · 项目 {projects} · 基准 {bases}")
        }
        "workspace {reference} · projects {projects} · {branches}" => {
            Some("工作区 {reference} · 项目 {projects} · {branches}")
        }
        "workspace {workspace}" => Some("工作区 {workspace}"),
        "workspace {workspace} · branch {branch} · projects {projects} · bases {bases}" => {
            Some("工作区 {workspace} · 分支 {branch} · 项目 {projects} · 基准 {bases}")
        }
        "workspace: {reference}" => Some("工作区：{reference}"),
        "workspaces" => Some("工作区"),
        "workspaces · {age}" => Some("工作区 · {age}"),
        "worktree is missing" => Some("worktree 缺失"),
        "wrap" => Some("换行"),
        "wrap or unwrap long lines" => Some("切换长行换行"),
        "x run command · n new workspace" => Some("x 运行命令 · n 新建工作区"),
        "yes" => Some("是"),
        "yes when the local base ref has commits to bring in" => {
            Some("当本地 base 引用有新提交可合入时显示“是”")
        }
        "{branch} · base {base} · {changes} changes" => {
            Some("{branch} · 基准 {base} · {changes} 个改动")
        }
        "{branch} · base {base} · {status}" => Some("{branch} · 基准 {base} · {status}"),
        "{changes} changes (staged {staged} · unstaged {unstaged} · untracked {untracked})" => {
            Some("{changes} 个改动（已暂存 {staged} · 未暂存 {unstaged} · 未跟踪 {untracked}）")
        }
        "{count} built-in themes" => Some("{count} 个内置主题"),
        "{count} changes" => Some("{count} 个改动"),
        "{count} chars" => Some("{count} 个字符"),
        "{count} conflict(s) must be resolved before continuing" => {
            Some("有 {count} 个冲突，解决后才能继续")
        }
        "{count} conflicts" => Some("{count} 个冲突"),
        "{count} lines" => Some("{count} 行"),
        "{count} missing" => Some("{count} 个缺失"),
        "{count} projects" => Some("{count} 个项目"),
        "{count} projects · {selected} selected" => Some("{count} 个项目 · 已选 {selected} 个"),
        "{count} untracked files not included in this diff · press b for the base diff including new files" => {
            Some("有 {count} 个未跟踪文件未包含在此 diff 中 · 按 b 查看包含新文件的 base diff")
        }
        "{count}d ago" => Some("{count}天前"),
        "{count}h ago" => Some("{count}小时前"),
        "{count}m ago" => Some("{count}分钟前"),
        "{count}mo ago" => Some("{count}个月前"),
        "{count}w ago" => Some("{count}周前"),
        "{count}y ago" => Some("{count}年前"),
        "{files} files  +{additions}  −{deletions}" => {
            Some("{files} 个文件  +{additions}  −{deletions}")
        }
        "{files} files  +{additions}  −{deletions}  ·  {scope}" => {
            Some("{files} 个文件  +{additions}  −{deletions}  ·  {scope}")
        }
        "{files}f +{additions} −{deletions}" => Some("{files} 个文件 +{additions} −{deletions}"),
        "{hash} {subject} · {when}" => Some("{hash} {subject} · {when}"),
        "{label} path is missing" => Some("{label}路径缺失"),
        "{label} · {name} · attached" => Some("{label} · {name} · 已附加"),
        "{label} · {name} · open failed: {error}" => Some("{label} · {name} · 打开失败：{error}"),
        "{label} · {name} · {detail}" => Some("{label} · {name} · {detail}"),
        "{minutes}m ago" => Some("{minutes}分钟前"),
        "{project} has commits on branch {branch} that cannot be compared with a base branch; keep branches or turn on x" => {
            Some("{project} 的分支 {branch} 有无法与基准分支比较的提交；请保留分支或开启 x")
        }
        "{project} has no commits; make an initial commit first" => {
            Some("{project} 没有提交；请先创建初始提交")
        }
        "{project} has {count} commit(s) not merged into base {base}; keep branches or turn on x" => {
            Some("{project} 有 {count} 个未合并到基准 {base} 的提交；请保留分支或开启 x")
        }
        "{project} has {count} uncommitted change(s); turn on f to force removal" => {
            Some("{project} 有 {count} 个未提交改动；开启 f 以强制移除")
        }
        "{project} has {count} unpushed commit(s) on branch {branch}; keep branches or turn on x" => {
            Some("{project} 的分支 {branch} 有 {count} 个未推送提交；请保留分支或开启 x")
        }
        "{project} is already in the workspace" => Some("{project} 已在工作区中"),
        "{project} is not a Git project in this directory" => {
            Some("{project} 不是此目录中的 Git 项目")
        }
        "{project} · branch {branch}" => Some("{project} · 分支 {branch}"),
        "{project}: base branch {branch} not found" => Some("{project}：找不到基准分支 {branch}"),
        "{project}: branch {branch} already exists" => Some("{project}：分支 {branch} 已存在"),
        "{project}: target directory already exists: {path}" => {
            Some("{project}：目标目录已存在：{path}")
        }
        "{seconds}s ago" => Some("{seconds}秒前"),
        "{title} · done" => Some("{title} · 完成"),
        "{title} · failed" => Some("{title} · 失败"),
        "{width}x{height} · resize to at least 40x8" => {
            Some("{width}x{height} · 请调整到至少 40x8")
        }
        "↑ v{version} available · u upgrade" => Some("↑ v{version} 可用 · 按 u 升级"),
        "↑↓ move · enter choose · esc skip" => Some("↑↓ 移动 · 回车选择 · esc 跳过"),
        "↵ {action}" => Some("↵ {action}"),
        "✓ updated to v{version} · restart grazing" => {
            Some("✓ 已更新到 v{version} · 请重启 grazing")
        }
        "✓ {title} · {elapsed}" => Some("✓ {title} · {elapsed}"),
        "✕ {title} · {code} · {elapsed}" => Some("✕ {title} · {code} · {elapsed}"),
        _ => None,
    }
}
