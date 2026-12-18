pub use grazing_schema::Language;

mod zh;

pub fn t(lang: Language, en: &'static str) -> &'static str {
    match lang {
        Language::English => en,
        Language::SimplifiedChinese => zh::lookup(en).unwrap_or(en),
    }
}

pub fn tr(lang: Language, en: &'static str, args: &[(&str, &str)]) -> String {
    let mut text = t(lang, en).to_string();
    for (key, value) in args {
        text = text.replace(&format!("{{{key}}}"), value);
    }
    text
}
