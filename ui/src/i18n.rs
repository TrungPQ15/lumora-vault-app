//! Interface languages: English, Vietnamese, Chinese, Japanese and Korean.
//!
//! Messages live in `ui/locales/<code>.json` as flat `key: text` maps. Text
//! may contain `{name}` placeholders. Every locale must define every key; a
//! test enforces it.

use std::collections::HashMap;
use std::sync::OnceLock;

use leptos::prelude::*;

const STORAGE_KEY: &str = "lumora-vault.locale";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    Vi,
    Zh,
    Ja,
    Ko,
}

impl Locale {
    pub const ALL: [Locale; 5] = [Self::En, Self::Vi, Self::Zh, Self::Ja, Self::Ko];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Vi => "vi",
            Self::Zh => "zh",
            Self::Ja => "ja",
            Self::Ko => "ko",
        }
    }

    /// The language's own name.
    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Vi => "Tiếng Việt",
            Self::Zh => "中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
        }
    }

    /// Match a code such as `vi` or `zh-CN`; unknown codes give `None`.
    pub fn from_code(code: &str) -> Option<Self> {
        let primary = code.split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == primary)
    }

    fn source(self) -> &'static str {
        match self {
            Self::En => include_str!("../locales/en.json"),
            Self::Vi => include_str!("../locales/vi.json"),
            Self::Zh => include_str!("../locales/zh.json"),
            Self::Ja => include_str!("../locales/ja.json"),
            Self::Ko => include_str!("../locales/ko.json"),
        }
    }

    fn messages(self) -> &'static HashMap<String, String> {
        static CATALOGS: OnceLock<HashMap<Locale, HashMap<String, String>>> = OnceLock::new();
        let catalogs = CATALOGS.get_or_init(|| {
            Locale::ALL
                .into_iter()
                .map(|l| (l, serde_json::from_str(l.source()).unwrap_or_default()))
                .collect()
        });
        &catalogs[&self]
    }
}

/// The message for `key`, falling back to English, then to the key itself.
pub fn translate(locale: Locale, key: &str) -> String {
    locale
        .messages()
        .get(key)
        .or_else(|| Locale::En.messages().get(key))
        .cloned()
        .unwrap_or_else(|| key.to_owned())
}

/// The message for `key` with `{name}` placeholders filled in.
pub fn translate_with(locale: Locale, key: &str, args: &[(&str, String)]) -> String {
    args.iter()
        .fold(translate(locale, key), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), value)
        })
}

/// Error codes whose engine message adds useful detail (a file, a model, the
/// field that was wrong) after the translated summary.
const DETAILED_ERRORS: [&str; 3] = ["model_error", "document_error", "invalid_input"];

/// A translated sentence for an error `code` from the shell, falling back to
/// the engine's `message` for codes the interface does not know.
pub fn describe_error(locale: Locale, code: &str, message: &str) -> String {
    let code = match code {
        "encode" | "decode" => "json_error",
        other => other,
    };
    let key = format!("error.{code}");
    if !Locale::En.messages().contains_key(&key) {
        return message.to_owned();
    }
    let summary = translate(locale, &key);
    if DETAILED_ERRORS.contains(&code) && !message.is_empty() {
        translate_with(
            locale,
            "error.with_detail",
            &[("summary", summary), ("detail", message.to_owned())],
        )
    } else {
        summary
    }
}

/// The interface language, shared through Leptos context.
#[derive(Clone, Copy)]
pub struct I18n {
    pub locale: RwSignal<Locale>,
}

impl I18n {
    /// The saved language, else the system language, else English.
    pub fn load() -> Self {
        let saved = storage()
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .and_then(|code| Locale::from_code(&code));
        let system = web_sys::window()
            .and_then(|w| w.navigator().language())
            .and_then(|code| Locale::from_code(&code));
        Self {
            locale: RwSignal::new(saved.or(system).unwrap_or(Locale::En)),
        }
    }

    /// Translate reactively.
    pub fn t(&self, key: &str) -> String {
        translate(self.locale.get(), key)
    }

    /// Translate reactively with placeholders.
    pub fn tf(&self, key: &str, args: &[(&str, String)]) -> String {
        translate_with(self.locale.get(), key, args)
    }

    /// Switch language and remember the choice.
    pub fn set(&self, locale: Locale) {
        self.locale.set(locale);
        if let Some(storage) = storage() {
            let _ = storage.set_item(STORAGE_KEY, locale.code());
        }
        if let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            let _ = root.set_attribute("lang", locale.code());
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// The shared [`I18n`].
pub fn use_i18n() -> I18n {
    expect_context::<I18n>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<String> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_owned()))
            .collect()
    }

    #[test]
    fn every_locale_parses_and_has_the_same_keys() {
        let english: BTreeSet<_> = Locale::En.messages().keys().cloned().collect();
        assert!(english.len() > 50, "the English catalogue is complete");
        for locale in Locale::ALL {
            let source: HashMap<String, String> = serde_json::from_str(locale.source())
                .unwrap_or_else(|e| panic!("{} is not valid JSON: {e}", locale.code()));
            let keys: BTreeSet<_> = source.keys().cloned().collect();
            assert_eq!(keys, english, "{} keys differ from en", locale.code());
            for (key, text) in &source {
                assert!(!text.trim().is_empty(), "{}.{key} is empty", locale.code());
                assert_eq!(
                    placeholders(text),
                    placeholders(&Locale::En.messages()[key]),
                    "{}.{key} placeholders differ",
                    locale.code()
                );
            }
        }
    }

    #[test]
    fn describes_errors_in_the_chosen_language() {
        assert_eq!(
            describe_error(Locale::Vi, "runtime_unavailable", "connection refused"),
            "Ollama chưa chạy. Hãy mở Ollama rồi thử lại."
        );
        assert_eq!(
            describe_error(Locale::En, "document_error", "notes.pdf: damaged"),
            "A document could not be read: notes.pdf: damaged"
        );
        assert_eq!(
            describe_error(Locale::Ja, "decode", "bad json"),
            translate(Locale::Ja, "error.json_error")
        );
        assert_eq!(
            describe_error(Locale::Ko, "brand_new", "raw text"),
            "raw text"
        );
    }

    #[test]
    fn matches_locale_codes() {
        assert_eq!(Locale::from_code("vi-VN"), Some(Locale::Vi));
        assert_eq!(Locale::from_code("zh_CN"), Some(Locale::Zh));
        assert_eq!(Locale::from_code("KO"), Some(Locale::Ko));
        assert_eq!(Locale::from_code("fr"), None);
    }

    #[test]
    fn falls_back_and_fills_placeholders() {
        assert_eq!(translate(Locale::Vi, "no.such.key"), "no.such.key");
        let text = translate_with(
            Locale::En,
            "ingest.progress",
            &[("processed", "2".into()), ("total", "5".into())],
        );
        assert!(text.contains('2') && text.contains('5'));
    }
}
