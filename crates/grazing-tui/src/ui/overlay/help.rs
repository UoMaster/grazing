use super::*;
use crate::ui::design;

pub(super) fn render(app: &App, scroll: usize, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let lines = help_lines(app.lang);
    let Some(modal) = Modal::render(
        buf,
        area,
        design::ModalWidth::Regular,
        design::help_height(area, lines.len()),
        app.t("Keys"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Help)));
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    let scroll = scroll.min(max_scroll);
    for (y, line) in (body.y..).zip(lines.iter().skip(scroll).take(view)) {
        match line {
            HelpLine::Section(title) => {
                widgets::put(
                    buf,
                    body.x,
                    y,
                    body.width,
                    title,
                    Style::new()
                        .fg(theme.accent_color())
                        .bg(theme.panel())
                        .add_modifier(Modifier::BOLD),
                );
            }
            HelpLine::Item(key, text) => {
                widgets::put(
                    buf,
                    body.x + 2,
                    y,
                    design::HELP_KEY_COLUMN.saturating_sub(2),
                    key,
                    Style::new().fg(theme.text_primary()).bg(theme.panel()),
                );
                widgets::put(
                    buf,
                    body.x + design::HELP_KEY_COLUMN,
                    y,
                    body.width.saturating_sub(design::HELP_KEY_COLUMN),
                    text,
                    Style::new().fg(theme.text_muted()).bg(theme.panel()),
                );
            }
            HelpLine::Blank => {}
        }
    }
    let close_label = format!("esc {}", app.t("Close"));
    let rects = modal::button_row(
        buf,
        modal.footer.x,
        modal.footer.y,
        modal.footer.right(),
        &[(&close_label, ButtonKind::Ghost)],
        &theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::HelpClose));
    }
    modal::hint_right(buf, modal.footer, "j/k", app.t("Scroll"), &theme);
    if max_scroll > 0 && body.height > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right(), body.y, 1, body.height),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            &theme,
        );
    }
}

pub(super) enum HelpLine {
    Section(&'static str),
    Item(&'static str, &'static str),
    Blank,
}

fn help_lines(lang: crate::i18n::Language) -> Vec<HelpLine> {
    use crate::i18n::t;
    use HelpLine::*;
    vec![
        Section(t(lang, "Navigation")),
        Item("j/k  ↑/↓", t(lang, "Move selection")),
        Item("h/l  ←/→", t(lang, "Sidebar / main")),
        Item("[ / ]", t(lang, "Previous / next workspace")),
        Item("g / G", t(lang, "First / last")),
        Item("tab", t(lang, "Next view")),
        Item("1 / 2 / 3", t(lang, "Overview / Changes / Activity")),
        Item("m", t(lang, "Context menu")),
        Item("↵", t(lang, "Open, menu, or patch")),
        Item("esc", t(lang, "Back")),
        Item("z", t(lang, "Show or hide the sidebar")),
        Blank,
        Section(t(lang, "Mouse")),
        Item(t(lang, "Click"), t(lang, "Open, focus, or run")),
        Item(t(lang, "Drag"), t(lang, "Select and copy text")),
        Blank,
        Section(t(lang, "Workspaces")),
        Item("n", t(lang, "New workspace")),
        Item("a", t(lang, "Add project")),
        Item("x", t(lang, "Run command in every project")),
        Item("d / D", t(lang, "Changes · all / project")),
        Item("y / o", t(lang, "Copy / open path")),
        Item("r", t(lang, "Refresh")),
        Item("F", t(lang, "Fetch remotes and refresh status")),
        Item("u", t(lang, "Upgrade or check for updates")),
        Item("X", t(lang, "Remove workspace from its menu")),
        Blank,
        Section(t(lang, "Changes")),
        Item("w / S / b", t(lang, "Working / Staged / Base")),
        Item("A", t(lang, "Toggle all projects or one")),
        Item("enter / space", t(lang, "Open directory or focus patch")),
        Item("h / l", t(lang, "Fold tree / pan focused patch")),
        Item("W", t(lang, "Wrap or unwrap long lines")),
        Item("0", t(lang, "Reset the patch pan")),
        Item("f", t(lang, "Fullscreen changes")),
        Blank,
        Section(t(lang, "Git status")),
        Item(t(lang, "Changes"), t(lang, "Files modified in the project")),
        Item(
            t(lang, "Ahead"),
            t(lang, "Commits on top of the local base ref"),
        ),
        Item(
            t(lang, "Sync"),
            t(lang, "Yes when the local base ref has commits to bring in"),
        ),
        Item(
            t(lang, "Pull"),
            t(lang, "Commits behind the local base ref"),
        ),
        Item(t(lang, "Push"), t(lang, "Commits not pushed to the remote")),
        Item(t(lang, "Conflict"), t(lang, "Files with merge conflicts")),
        Item(
            t(lang, "Local refs"),
            t(
                lang,
                "Ahead/behind use local refs and do not fetch; press F to fetch",
            ),
        ),
        Blank,
        Section(t(lang, "Everywhere")),
        Item("/", t(lang, "Filter workspaces")),
        Item("^p  :", t(lang, "Command palette")),
        Item("t", t(lang, "Theme")),
        Item("s", t(lang, "Settings")),
        Item("?", t(lang, "This help")),
        Item("q  ^c", t(lang, "Quit")),
    ]
}
