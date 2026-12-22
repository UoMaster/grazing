pub(super) fn lookup(en: &str) -> Option<&'static str> {
    match en {
        "Running" => Some("运行中"),
        "Switching" => Some("切换中"),
        "Switching to" => Some("正在切换到"),
        "Stopping" => Some("停止中"),
        "Degraded" => Some("降级"),
        "Invalid runtime config" => Some("运行配置无效"),
        "○ Stopped" => Some("○ 已停止"),
        "○ Not configured" => Some("○ 未配置运行方式"),
        "Switch runtime here" => Some("切换到这里运行"),
        "Stop runtime" => Some("停止运行"),
        "Runtime status" => Some("运行状态"),
        "Runtime" => Some("运行"),
        "Log" => Some("日志"),
        "Runtime · {reference}" => Some("运行 · {reference}"),
        "Switch runtime here · {reference}" => Some("切换到这里运行 · {reference}"),
        "Status" => Some("状态"),
        "Active {reference}" => Some("当前 {reference}"),
        "Switching to {reference}" => Some("正在切换到 {reference}"),
        "Stopping {reference}" => Some("正在停止 {reference}"),
        "Params {params}" => Some("参数 {params}"),
        "Verify passed" => Some("验证通过"),
        "Verify failed" => Some("验证失败"),
        "Verify failed · {error}" => Some("验证失败 · {error}"),
        "Services" => Some("服务"),
        "No services declared" => Some("未声明服务"),
        "healthy" => Some("健康"),
        "unhealthy" => Some("不可用"),
        "not checked" => Some("未检查"),
        "Loading runtime…" => Some("正在加载运行状态…"),
        "Loading log…" => Some("正在加载日志…"),
        "No log lines yet" => Some("暂无日志"),
        "Not configured" => Some("未配置运行方式"),
        "Failed" => Some("失败"),
        "○ Not configured · add .grazing/runtime.toml" => {
            Some("○ 未配置运行方式 · 添加 .grazing/runtime.toml")
        }
        "! Not configured · add .grazing/runtime.toml to {source}" => {
            Some("! 未配置运行方式 · 在 {source} 添加 .grazing/runtime.toml")
        }
        "! Invalid runtime config · {error}" => Some("! 运行配置无效 · {error}"),
        "Invalid runtime config · {error}" => Some("运行配置无效 · {error}"),
        "No runtime configured · add .grazing/runtime.toml" => {
            Some("未配置运行方式 · 添加 .grazing/runtime.toml")
        }
        "Runtime is busy" => Some("运行切换进行中"),
        "Runtime is not running" => Some("当前没有运行中的目标"),
        "Switching runtime to {reference}" => Some("正在切换运行到 {reference}"),
        "Stopping runtime {reference}" => Some("正在停止运行 {reference}"),
        "Runtime stopped" => Some("运行已停止"),
        "Runtime switch failed: {error}" => Some("切换运行失败：{error}"),
        "Runtime stop failed: {error}" => Some("停止运行失败：{error}"),
        "Stops the local runtime services for this workspace" => {
            Some("将停止此工作区的本地运行服务")
        }
        "Switch" => Some("切换"),
        "Values are passed as GRAZING_PARAM_* variables" => {
            Some("值将通过 GRAZING_PARAM_* 环境变量传入")
        }
        "Switching…" => Some("正在切换…"),
        "● Running {reference}" => Some("● 运行中 {reference}"),
        "! Degraded {reference}" => Some("! 降级 {reference}"),
        "✕ Failed {reference} · {error}" => Some("✕ 失败 {reference} · {error}"),
        "✕ Failed · {error}" => Some("✕ 失败 · {error}"),
        "○ Stopped {reference}" => Some("○ 已停止 {reference}"),
        "● Switching to {reference}" => Some("● 正在切换到 {reference}"),
        "● Stopping {reference}" => Some("● 正在停止 {reference}"),
        "{healthy}/{total} services healthy" => Some("{healthy}/{total} 个服务健康"),
        "Fields" => Some("字段"),
        _ => None,
    }
}
