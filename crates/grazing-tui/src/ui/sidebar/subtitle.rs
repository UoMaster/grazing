use crate::app::App;

pub(super) fn sidebar_subtitle(
    app: &App,
    details: &grazing_schema::WorkspaceDetails,
    width: usize,
) -> String {
    if let Some(intent) = &details.intent {
        return crate::input::fit(&format!("↳ {intent}"), width);
    }
    if details.projects.is_empty() {
        return app.t("No projects").to_string();
    }
    let mut text = String::new();
    for (index, project) in details.projects.iter().enumerate() {
        let part = if index == 0 {
            project.name.clone()
        } else {
            format!(" · {}", project.name)
        };
        let remaining = details.projects.len() - index;
        let suffix = if remaining > 1 {
            format!(" +{remaining}")
        } else {
            String::new()
        };
        if console::measure_text_width(&format!("{text}{part}{suffix}")) > width {
            let suffix = if remaining > 0 {
                format!(" +{remaining}")
            } else {
                String::new()
            };
            let candidate = format!("{text}{suffix}");
            return crate::input::fit(&candidate, width);
        }
        text.push_str(&part);
    }
    crate::input::fit(&text, width)
}
