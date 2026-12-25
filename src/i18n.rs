use std::{cell::Cell, collections::HashMap, fmt::Display, sync::LazyLock};

type Catalog = HashMap<String, String>;
thread_local! {static LANG: Cell<&'static str> = const { Cell::new("en") };}

pub fn set(locale: &str) {
    LANG.set(match locale {
        "ja" => "ja",
        "ko" => "ko",
        "vi" => "vi",
        _ => "en",
    })
}

pub fn current() -> &'static str {
    LANG.get()
}

fn catalog(lang: &str) -> &'static Catalog {
    static EN: LazyLock<Catalog> =
        LazyLock::new(|| serde_json::from_str(include_str!("../locales/rust/en.json")).unwrap());
    static JA: LazyLock<Catalog> =
        LazyLock::new(|| serde_json::from_str(include_str!("../locales/rust/ja.json")).unwrap());
    static KO: LazyLock<Catalog> =
        LazyLock::new(|| serde_json::from_str(include_str!("../locales/rust/ko.json")).unwrap());
    static VI: LazyLock<Catalog> =
        LazyLock::new(|| serde_json::from_str(include_str!("../locales/rust/vi.json")).unwrap());
    match lang {
        "ja" => &JA,
        "ko" => &KO,
        "vi" => &VI,
        _ => &EN,
    }
}

pub fn text(id: &'static str) -> &'static str {
    catalog(current())
        .get(id)
        .or_else(|| catalog("en").get(id))
        .map(String::as_str)
        .unwrap_or(id)
}

pub fn render(id: &'static str, values: &[&dyn Display]) -> String {
    let mut parts = text(id).split('{');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (part, value) in parts.zip(values) {
        use std::fmt::Write;
        let _ = write!(out, "{value}");
        out.push_str(part.split_once('}').map_or(part, |(_, s)| s));
    }
    out
}
#[test]
fn locale_isolation() {
    set("vi");
    assert_eq!(render("added", &[&"A{B}"]), "Đã thêm A{B}");
    for lang in ["ja", "ko", "vi", "en"] {
        assert_eq!(catalog(lang).len(), catalog("en").len());
        assert!(
            catalog("en")
                .keys()
                .all(|key| catalog(lang).contains_key(key))
        );
    }
    set("invalid");
    assert_eq!(current(), "en");
    assert_eq!(render("added", &[&"A"]), "Added A");
}
