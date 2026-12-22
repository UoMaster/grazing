use super::*;

pub(crate) fn cases() -> Vec<Case> {
    vec![
        ("overview_en_120x36", 120, 36, sample_app),
        ("overview_zh_120x36", 120, 36, zh_app),
        ("overview_en_100x30", 100, 30, sample_app),
        ("overview_zh_100x30", 100, 30, zh_app),
        ("overview_en_80x24", 80, 24, sample_app),
        ("changes_en_120x36", 120, 36, changes_app),
        ("changes_zh_120x36", 120, 36, changes_zh),
        ("changes_en_100x30", 100, 30, changes_app),
        ("changes_zh_100x30", 100, 30, changes_zh),
        ("changes_en_80x24", 80, 24, changes_app),
        ("changes_fullscreen_en_120x36", 120, 36, changes_fullscreen),
        ("changes_empty_en_100x30", 100, 30, changes_empty),
        ("activity_en_120x36", 120, 36, || {
            activity_app(Language::English)
        }),
        ("activity_zh_100x30", 100, 30, || {
            activity_app(Language::SimplifiedChinese)
        }),
        ("settings_en_120x36", 120, 36, || {
            settings_app(Language::English)
        }),
        ("settings_zh_100x30", 100, 30, || {
            settings_app(Language::SimplifiedChinese)
        }),
        ("help_en_120x36", 120, 36, help_app),
        ("palette_en_120x36", 120, 36, palette_app),
        ("context_en_100x30", 100, 30, context_app),
        ("picker_en_100x30", 100, 30, picker_app),
        ("input_en_120x36", 120, 36, input_app),
        ("confirm_danger_en_120x36", 120, 36, || {
            confirm_app(Language::English, true)
        }),
        ("confirm_danger_zh_120x36", 120, 36, || {
            confirm_app(Language::SimplifiedChinese, true)
        }),
        ("agents_tools_en_120x36", 120, 36, agents_tools_app),
        ("agents_name_en_100x30", 100, 30, agents_name_app),
        ("theme_en_120x36", 120, 36, theme_app),
        ("build_projects_en_120x36", 120, 36, build_projects_app),
        ("build_intent_en_100x30", 100, 30, build_intent_app),
        ("build_name_en_120x36", 120, 36, build_name_app),
        ("build_bases_en_120x36", 120, 36, build_bases_app),
        ("build_preview_en_120x36", 120, 36, || {
            build_preview_app(Language::English)
        }),
        ("build_preview_zh_100x30", 100, 30, || {
            build_preview_app(Language::SimplifiedChinese)
        }),
        ("empty_overview_en_120x36", 120, 36, empty_app),
        ("update_en_120x36", 120, 36, update_app),
        ("toast_en_100x30", 100, 30, toast_app),
        (
            "runtime_running_en_120x36",
            120,
            36,
            super::runtime::snapshot_running_app,
        ),
        (
            "runtime_overlay_en_120x36",
            120,
            36,
            super::runtime::snapshot_overlay_app,
        ),
        (
            "runtime_params_en_120x36",
            120,
            36,
            super::runtime::snapshot_params_app,
        ),
        (
            "runtime_unconfigured_en_100x30",
            100,
            30,
            super::runtime::snapshot_unconfigured_app,
        ),
        (
            "runtime_multi_running_en_120x36",
            120,
            36,
            super::super::runtime_fixture::snapshot_multi_running_en,
        ),
        (
            "runtime_multi_selected_en_120x36",
            120,
            36,
            super::super::runtime_fixture::snapshot_multi_selected_en,
        ),
        (
            "runtime_multi_running_zh_100x30",
            100,
            30,
            super::super::runtime_fixture::snapshot_multi_running_zh,
        ),
        (
            "runtime_changes_en_100x30",
            100,
            30,
            super::super::runtime_fixture::snapshot_changes_en,
        ),
        (
            "runtime_hidden_sidebar_en_80x24",
            80,
            24,
            super::super::runtime_fixture::snapshot_narrow_hidden_en,
        ),
        (
            "runtime_narrow_sidebar_en_64x20",
            64,
            20,
            super::super::runtime_fixture::snapshot_narrow_sidebar_en,
        ),
        (
            "runtime_switching_en_120x36",
            120,
            36,
            super::super::runtime_fixture::snapshot_switching_en,
        ),
        (
            "runtime_degraded_en_100x30",
            100,
            30,
            super::super::runtime_fixture::snapshot_degraded_en,
        ),
        (
            "runtime_failed_en_100x30",
            100,
            30,
            super::super::runtime_fixture::snapshot_failed_en,
        ),
        (
            "runtime_stopped_en_100x30",
            100,
            30,
            super::super::runtime_fixture::snapshot_stopped_en,
        ),
    ]
}
