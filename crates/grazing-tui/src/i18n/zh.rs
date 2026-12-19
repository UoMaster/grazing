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
        "?   Keys" => Some("?   按键"),
        "AGENTS.md copied from {path}" => Some("从 {path} 复制 AGENTS.md"),
        "Base" => Some("基准"),
        "Nothing" => Some("无"),
        "Project" => Some("项目"),
        "Worktree" => Some("工作树"),
        "A job is already running" => Some("已有任务正在运行"),
        "Activity" => Some("活动"),
        "Add 1 project to {workspace}" => Some("向 {workspace} 添加 1 个项目"),
        "Add project" => Some("添加项目"),
        "Add projects" => Some("添加项目"),
        "Add {count} projects to {workspace}" => Some("向 {workspace} 添加 {count} 个项目"),
        "Agent tools · {workspace}" => Some("代理工具 · {workspace}"),
        "Ahead" => Some("领先"),
        "Ahead {count}" => Some("领先 {count}"),
        "Ahead/behind use local refs and do not fetch; press F to fetch" => {
            Some("领先/落后基于本地引用且不会自动 fetch；按 F 获取最新")
        }
        "Ahead/behind vs local base ref (not fetched) · F fetch" => {
            Some("领先/落后相对本地 base 引用（未 fetch）· F 获取最新")
        }
        "All" => Some("全部"),
        "All projects" => Some("全部项目"),
        "Apply" => Some("应用"),
        "Asking the model for three branch names…" => Some("正在向模型请求三个分支名称…"),
        "Attach" => Some("附加"),
        "Attach failed: {error}" => Some("附加失败：{error}"),
        "Attach this workspace to an agent tool" => Some("将此工作区附加到代理工具"),
        "Attach to agent tool" => Some("附加到代理工具"),
        "Attaching…" => Some("正在附加…"),
        "Back" => Some("返回"),
        "Base branches" => Some("基准分支"),
        "Base · {project}" => Some("基准 · {project}"),
        "Binary" => Some("二进制"),
        "Blocked: {reason}" => Some("已拦截：{reason}"),
        "Branch is checked out in {path}" => Some("分支已在 {path} 检出"),
        "Branch name" => Some("分支名称"),
        "Branch name is missing" => Some("缺少分支名称"),
        "Branch {branch}" => Some("分支 {branch}"),
        "Branch {branch} already exists in {project}" => Some("{project} 中已存在分支 {branch}"),
        "Branch {branch} is checked out in {path}; remove that worktree first" => {
            Some("分支 {branch} 已在 {path} 检出；请先移除那个工作树")
        }
        "Branches" => Some("分支"),
        "Branches are kept in their source projects" => Some("分支将保留在源项目中"),
        "Branches are still loading" => Some("分支仍在加载"),
        "Branches will be deleted from their source projects" => Some("将从源项目删除分支"),
        "Cancel" => Some("取消"),
        "Cannot check existing Orca projects: {error}" => Some("无法检查已有 Orca 项目：{error}"),
        "Cannot delete branch {branch} in {project}: project directory {source} is missing; keep branches" => {
            Some("无法在 {project} 删除分支 {branch}：项目目录 {source} 缺失；请保留分支")
        }
        "Cannot determine the workspace group" => Some("无法确定工作区分组"),
        "Cannot load removal plan: {error}" => Some("无法加载删除计划：{error}"),
        "Cannot open {label}: {error}" => Some("无法打开{label}：{error}"),
        "Cannot remove the last project; remove the workspace instead" => {
            Some("不能移除最后一个项目；请改为删除整个工作区")
        }
        "Cannot save settings: {error}" => Some("无法保存设置：{error}"),
        "Cannot use {path} as the workspace group because it is an existing workspace" => {
            Some("不能将 {path} 用作工作区分组，因为它已是一个工作区")
        }
        "Change" => Some("修改"),
        "Changes" => Some("改动"),
        "Changes apply immediately and are saved globally" => Some("修改立即生效并全局保存"),
        "Changes · all / project" => Some("改动 · 全部 / 单项目"),
        "Checking existing Orca projects…" => Some("正在检查已有 Orca 项目…"),
        "Checking for updates" => Some("正在检查更新"),
        "Choose" => Some("选择"),
        "Choose a base branch for {project}" => Some("为 {project} 选择基准分支"),
        "Clean" => Some("干净"),
        "Clear" => Some("清除"),
        "Click" => Some("点击"),
        "Clipboard unavailable" => Some("剪贴板不可用"),
        "Close" => Some("关闭"),
        "Command" => Some("命令"),
        "Command palette" => Some("命令面板"),
        "Commits behind the local base ref" => Some("落后本地 base 引用的提交数"),
        "Commits not pushed to the remote" => Some("未推送到远端的提交数"),
        "Commits on top of the local base ref" => Some("位于本地 base 引用之上的提交数"),
        "Confirm" => Some("确认"),
        "Confirming attaches the workspace folder and opens or switches to Orca" => {
            Some("确认后将附加工作区文件夹并打开或切换到 Orca")
        }
        "Conflict" => Some("冲突"),
        "Context menu" => Some("上下文菜单"),
        "Copied {label}" => Some("已复制{label}"),
        "Copy / open path" => Some("复制 / 打开路径"),
        "Copy path" => Some("复制路径"),
        "Copy project path" => Some("复制项目路径"),
        "Copy workspace path" => Some("复制工作区路径"),
        "Core disconnected" => Some("Core 已断开连接"),
        "Create an Orca project for this workspace" => Some("为当前工作区创建 Orca 项目"),
        "Create {reference}" => Some("创建 {reference}"),
        "Current" => Some("当前"),
        "Delete branches" => Some("删除分支"),
        "Delete {branch}" => Some("删除 {branch}"),
        "Deletes the entire workspace directory, including non-Git files (AGENTS.md, ignored files)" => {
            Some("将删除整个工作区目录，包括非 Git 文件（AGENTS.md、被忽略的文件等）")
        }
        "Describe the change in any language · the model returns three branch names" => {
            Some("用任意语言描述改动 · 模型会返回三个分支名称")
        }
        "Detached" => Some("已分离"),
        "Diff this project" => Some("查看此项目的 diff"),
        "Directory" => Some("目录"),
        "Disk {value}" => Some("磁盘 {value}"),
        "Download from GitHub Releases and verify the checksum" => {
            Some("从 GitHub Releases 下载并校验校验和")
        }
        "Drag" => Some("拖动"),
        "Ends" => Some("两端"),
        "Enter a command" => Some("输入命令"),
        "enter Change · c Preview" => Some("回车修改 · c 预览"),
        "type Filter · ↵ Choose · esc Back" => Some("回车选择 · 输入以筛选 · esc 返回"),
        "enter Generate · tab Type a name yourself · esc Back" => {
            Some("回车生成 · tab 自己输入名称 · esc 返回")
        }
        "enter Run · esc Close · type Search" => Some("回车运行 · esc 关闭 · 输入以搜索"),
        "enter Scan · tab Projects" => Some("回车扫描 · tab 项目列表"),
        "enter Use · r Regenerate · tab Type a name · esc Back" => {
            Some("回车使用 · r 重新生成 · tab 输入名称 · esc 返回")
        }
        "Error" => Some("错误"),
        "esc {action}" => Some("esc {action}"),
        "Everywhere" => Some("通用"),
        "Exec {command}" => Some("执行 {command}"),
        "Exit full" => Some("退出全屏"),
        "Fetch" => Some("获取"),
        "Fetch remotes" => Some("获取远端更新"),
        "Fetch remotes and refresh status" => Some("获取远端更新并刷新状态"),
        "Fetch remotes for {reference} and refresh status" => {
            Some("为 {reference} 获取远端更新并刷新状态")
        }
        "Fetch {reference}" => Some("获取 {reference}"),
        "Fetching agent tools…" => Some("正在获取代理工具…"),
        "Files" => Some("文件"),
        "Files modified in the project" => Some("项目中已修改的文件数"),
        "Files with merge conflicts" => Some("存在合并冲突的文件数"),
        "Filter" => Some("筛选"),
        "Filter workspaces" => Some("筛选工作区"),
        "First / last" => Some("第一个 / 最后一个"),
        "Fold" => Some("折叠"),
        "Fold tree / pan focused patch" => Some("折叠文件树 / 平移聚焦的补丁"),
        "Force" => Some("强制"),
        "Force branch" => Some("强制分支"),
        "Force branch delete" => Some("强制删除分支"),
        "Force dirty worktrees" => Some("强制移除有改动的工作树"),
        "Full" => Some("全屏"),
        "Fullscreen changes" => Some("全屏查看改动"),
        "General" => Some("通用"),
        "Git status" => Some("Git 状态"),
        "grazing is up to date" => Some("grazing 已是最新版本"),
        "grazing v{latest} is up to date" => Some("grazing v{latest} 已是最新版本"),
        "History" => Some("历史"),
        "In workspace" => Some("已在工作区"),
        "Inspecting" => Some("检查中"),
        "Inspecting workspace…" => Some("正在检查工作区…"),
        "Inspecting…" => Some("检查中…"),
        "Intent" => Some("意图"),
        "Intent {intent}" => Some("意图 {intent}"),
        "Invalid workspace name {name}: not a valid Git branch name" => {
            Some("无效的工作区名称 {name}：不是有效的 Git 分支名")
        }
        "Job is still starting" => Some("任务仍在启动"),
        "Just now" => Some("刚刚"),
        "Keep" => Some("保留"),
        "Keep branches" => Some("保留分支"),
        "Keys" => Some("按键"),
        "Language" => Some("语言"),
        "Language · {language}" => Some("语言 · {language}"),
        "Last" => Some("最新提交"),
        "Last {hash} {subject} · {when}" => Some("最新 {hash} {subject} · {when}"),
        "Loading" => Some("加载中"),
        "Loading branches…" => Some("正在加载分支…"),
        "Loading patch…" => Some("正在加载补丁…"),
        "Loading preview…" => Some("正在加载预览…"),
        "Loading removal plan…" => Some("正在加载删除计划…"),
        "Loading…" => Some("加载中…"),
        "Local refs" => Some("本地引用"),
        "Lowercase letters, digits, and single hyphens · this is also the directory name" => {
            Some("小写字母、数字和单个连字符 · 同时作为目录名")
        }
        "Main" => Some("主区域"),
        "Mem {value}" => Some("内存 {value}"),
        "Menu" => Some("菜单"),
        "Missing" => Some("缺失"),
        "Mode" => Some("模式"),
        "Mouse" => Some("鼠标"),
        "Move" => Some("移动"),
        "Move selection" => Some("移动选择"),
        "Multi-project Git worktrees" => Some("多项目 Git 工作树 工作区"),
        "n   Create your first workspace" => Some("n   创建第一个工作区"),
        "Name" => Some("名称"),
        "Navigation" => Some("导航"),
        "New" => Some("新建"),
        "New workspace" => Some("新建工作区"),
        "Next" => Some("下一步"),
        "Next view" => Some("下一个视图"),
        "No AGENTS.md copied" => Some("不复制 AGENTS.md"),
        "No branches found in {project}" => Some("{project} 中没有分支"),
        "No changes" => Some("没有改动"),
        "No changes · working tree clean" => Some("没有改动 · 工作树干净"),
        "No commits" => Some("没有提交"),
        "No diff loaded" => Some("尚未加载 diff"),
        "No matches" => Some("没有匹配项"),
        "No projects" => Some("没有项目"),
        "No projects in this workspace · press a to add one" => {
            Some("此工作区没有项目 · 按 a 添加")
        }
        "No projects · change the directory" => Some("没有项目 · 请修改目录"),
        "Not available" => Some("不可用"),
        "No wrap" => Some("不换行"),
        "Open" => Some("打开"),
        "Open directory or focus patch" => Some("展开目录或聚焦补丁"),
        "Open overview" => Some("打开概览"),
        "Open path" => Some("打开路径"),
        "Open project path" => Some("打开项目路径"),
        "Open workspace path" => Some("打开工作区路径"),
        "Open, focus, or run" => Some("打开、聚焦或运行"),
        "Open, menu, or patch" => Some("打开、菜单或补丁"),
        "Opened in a new window" => Some("已在新窗口打开"),
        "Opened {label}" => Some("已打开{label}"),
        "Operations appear here" => Some("操作记录会显示在这里"),
        "Overview" => Some("概览"),
        "Overview / Changes / Activity" => Some("概览 / 改动 / 活动"),
        "Pan" => Some("平移"),
        "Patch" => Some("补丁"),
        "Path: {path}" => Some("路径：{path}"),
        "Preview" => Some("预览"),
        "Preview is not ready" => Some("预览尚未就绪"),
        "Previous / next workspace" => Some("上一个 / 下一个工作区"),
        "Project  {project} · {workspace}" => Some("项目  {project} · {workspace}"),
        "Project name" => Some("项目名称"),
        "Project path" => Some("项目路径"),
        "Project {project} is missing" => Some("项目 {project} 缺失"),
        "Projects" => Some("项目"),
        "Pull" => Some("落后"),
        "Pull {count}" => Some("落后 {count}"),
        "Push" => Some("推送"),
        "Push {count}" => Some("推送 {count}"),
        "Quit" => Some("退出"),
        "Quit grazing" => Some("退出 grazing"),
        "Reading diff…" => Some("正在读取 diff…"),
        "Refresh" => Some("刷新"),
        "Refreshing" => Some("刷新中"),
        "Regenerate" => Some("重新生成"),
        "Removal plan is not ready" => Some("删除计划尚未就绪"),
        "Remove project" => Some("移除项目"),
        "Remove workspace" => Some("删除工作区"),
        "Remove workspace from its menu" => Some("从其菜单中删除工作区"),
        "Remove {project}" => Some("移除 {project}"),
        "Remove {project} from {reference}" => Some("从 {reference} 移除 {project}"),
        "Remove {reference}" => Some("删除 {reference}"),
        "Removes the project worktree, including non-Git files in it" => {
            Some("将移除项目 工作树，包括其中的非 Git 文件")
        }
        "Reset the patch pan" => Some("重置补丁水平位置"),
        "Resolve conflicts before continuing" => Some("请先解决冲突再继续"),
        "Restart grazing to use v{version}" => Some("重启 grazing 以使用 v{version}"),
        "Row" => Some("行"),
        "Run" => Some("运行"),
        "Run command" => Some("运行命令"),
        "Run command in every project" => Some("在每个项目中运行命令"),
        "Run in all projects" => Some("在全部项目中运行"),
        "Run in this project" => Some("在此项目中运行"),
        "Run in {project}" => Some("在 {project} 中运行"),
        "Running core jobs must finish before upgrading" => {
            Some("升级前必须等待运行中的 Core 任务完成")
        }
        "Runs in all projects" => Some("将在全部项目中运行"),
        "Runs in all {count} projects: {projects}" => {
            Some("将在全部 {count} 个项目中运行：{projects}")
        }
        "Runs in project: {project}" => Some("将在项目 {project} 中运行"),
        "Runs through cmd /C · enter Run · esc Cancel" => {
            Some("通过 cmd /C 运行 · 回车运行 · esc 取消")
        }
        "Runs through sh -c · enter Run · esc Cancel" => {
            Some("通过 sh -c 运行 · 回车运行 · esc 取消")
        }
        "Saving…" => Some("保存中…"),
        "Scan" => Some("扫描"),
        "Scan the directory first" => Some("请先扫描目录"),
        "Scan the source directory first" => Some("请先扫描源目录"),
        "Scanning directory…" => Some("正在扫描目录…"),
        "Scanning…" => Some("扫描中…"),
        "Scope" => Some("范围"),
        "Scroll" => Some("滚动"),
        "Select" => Some("选择"),
        "Select a file" => Some("选择一个文件"),
        "Select a file to view patch" => Some("选择文件以查看补丁"),
        "Select a workspace first" => Some("请先选择工作区"),
        "Select and copy text" => Some("选择并复制文本"),
        "Select at least one project" => Some("至少选择一个项目"),
        "Settings" => Some("设置"),
        "Show or hide the sidebar" => Some("显示或隐藏侧边栏"),
        "Sidebar / main" => Some("侧边栏 / 主区域"),
        "Skip" => Some("跳过"),
        "Source" => Some("来源"),
        "Source project directory is missing" => Some("源项目目录缺失"),
        "Source {source}" => Some("来源 {source}"),
        "Workspace  {reference}" => Some("工作区  {reference}"),
        "Staged" => Some("已暂存"),
        "State changed while this dialog was open; review the updated plan and confirm again" => {
            Some("对话框打开期间状态已变化；请查看更新后的计划并再次确认")
        }
        "Stop" => Some("停止"),
        "Stop job" => Some("停止任务"),
        "Stop this job and every process it started" => Some("停止此任务及其启动的所有进程"),
        "Stopped" => Some("已停止"),
        "Stopping job" => Some("正在停止任务"),
        "Suggestions" => Some("建议"),
        "Switched to it" => Some("已切换过去"),
        "Sync" => Some("同步"),
        "tab Type a name · esc Back" => Some("tab 输入名称 · esc 返回"),
        "Terminal too narrow for the sidebar" => Some("终端太窄，无法显示侧边栏"),
        "Terminal too small" => Some("终端太小"),
        "The job will continue in the background after grazing exits" => {
            Some("退出 grazing 后任务会继续在后台运行")
        }
        "The workspace path is added as a folder project" => Some("工作区路径将作为文件夹项目添加"),
        "Theme" => Some("主题"),
        "Theme · {name}" => Some("主题 · {name}"),
        "This help" => Some("此帮助"),
        "This workspace has no projects" => Some("此工作区没有项目"),
        "Toggle all projects or one" => Some("切换全部项目或单个项目"),
        "Tool" => Some("工具"),
        "Type a branch name" => Some("输入分支名称"),
        "Type a name" => Some("输入名称"),
        "Type a project name" => Some("输入项目名称"),
        "Type to filter" => Some("输入以筛选"),
        "Type to filter commands and workspaces" => Some("输入以筛选命令和工作区"),
        "Update check failed: {error}" => Some("检查更新失败：{error}"),
        "Update v{latest} available · press u" => Some("有可用更新 v{latest} · 按 u 升级"),
        "Updated to v{version} · restart grazing" => Some("已更新到 v{version} · 请重启 grazing"),
        "Upgrade" => Some("升级"),
        "Upgrade grazing" => Some("升级 grazing"),
        "Upgrade grazing to v{version}" => Some("将 grazing 升级到 v{version}"),
        "Upgrade or check for updates" => Some("升级或检查更新"),
        "Use" => Some("使用"),
        "What are you working on?" => Some("你在做什么？"),
        "Will check existing Orca projects before attaching" => Some("附加前将检查已有 Orca 项目"),
        "Will create a new Orca project named “{name}”" => Some("将创建新的 Orca 项目“{name}”"),
        "Will reuse existing Orca project “{existing}”" => {
            Some("将复用已有 Orca 项目“{existing}”")
        }
        "Will reuse existing Orca project “{existing}” and rename it to “{name}”" => {
            Some("将复用已有 Orca 项目“{existing}”并重命名为“{name}”")
        }
        "Working" => Some("未暂存"),
        "Working / Staged / Base" => Some("未暂存 / 已暂存 / 基准"),
        "Workspace" => Some("工作区"),
        "Workspace directory already exists: {path}" => Some("工作区目录已存在：{path}"),
        "Workspace id already exists; choose another workspace name" => {
            Some("工作区 id 已存在；请换一个工作区名称")
        }
        "Workspace is missing" => Some("缺少工作区"),
        "Workspace name cannot be empty" => Some("工作区名称不能为空"),
        "Workspace name cannot be {name}" => Some("工作区名称不能为 {name}"),
        "Workspace name cannot contain '@{'" => Some("工作区名称不能包含 '@{'"),
        "Workspace name cannot contain control characters" => Some("工作区名称不能包含控制字符"),
        "Workspace name cannot contain path separators" => Some("工作区名称不能包含路径分隔符"),
        "Workspace name cannot end with '.'" => Some("工作区名称不能以 '.' 结尾"),
        "Workspace name cannot end with '.lock'" => Some("工作区名称不能以 '.lock' 结尾"),
        "Workspace name cannot start or end with whitespace" => Some("工作区名称首尾不能有空白"),
        "Workspace name cannot start with '-'" => Some("工作区名称不能以 '-' 开头"),
        "Workspace path" => Some("工作区路径"),
        "Workspace {reference} · branch {branch} · projects {projects} · bases {bases}" => {
            Some("工作区 {reference} · 分支 {branch} · 项目 {projects} · 基准 {bases}")
        }
        "Workspace {reference} · projects {projects} · {branches}" => {
            Some("工作区 {reference} · 项目 {projects} · {branches}")
        }
        "Workspace {workspace}" => Some("工作区 {workspace}"),
        "Workspace {workspace} · branch {branch} · projects {projects} · bases {bases}" => {
            Some("工作区 {workspace} · 分支 {branch} · 项目 {projects} · 基准 {bases}")
        }
        "Workspace: {reference}" => Some("工作区：{reference}"),
        "Workspaces" => Some("工作区"),
        "Workspaces · {age}" => Some("工作区 · {age}"),
        "Worktree is missing" => Some("工作树 缺失"),
        "Wrap" => Some("换行"),
        "Wrap or unwrap long lines" => Some("切换长行换行"),
        "x Run command · n New workspace" => Some("x 运行命令 · n 新建工作区"),
        "Yes" => Some("是"),
        "Yes when the local base ref has commits to bring in" => {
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
        "{files} files  +{additions}  −{deletions} · {scope}" => {
            Some("{files} 个文件  +{additions}  −{deletions}  ·  {scope}")
        }
        "{files} files +{additions} −{deletions}" => {
            Some("{files} 个文件 +{additions} −{deletions}")
        }
        "{hash} {subject} · {when}" => Some("{hash} {subject} · {when}"),
        "{label} path is missing" => Some("{label}路径缺失"),
        "{label} · {name} · Attached" => Some("{label} · {name} · 已附加"),
        "{label} · {name} · Open failed: {error}" => Some("{label} · {name} · 打开失败：{error}"),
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
        "↑ v{version} available · u Upgrade" => Some("↑ v{version} 可用 · 按 u 升级"),
        "↵ {action}" => Some("↵ {action}"),
        "✓ Updated to v{version} · restart grazing" => {
            Some("✓ 已更新到 v{version} · 请重启 grazing")
        }
        "✓ {title} · {elapsed}" => Some("✓ {title} · {elapsed}"),
        "✕ {title} · {code} · {elapsed}" => Some("✕ {title} · {code} · {elapsed}"),
        "1 project · {selected} selected" => Some("1 个项目 · 已选 {selected} 个"),
        _ => None,
    }
}
