use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

type Bundle = FluentBundle<FluentResource>;

const ENGLISH: &str = include_str!("../assets/locales/en.ftl");
const RUSSIAN: &str = include_str!("../assets/locales/ru.ftl");

pub struct I18n {
    bundles: Vec<Bundle>,
}

impl I18n {
    pub fn language(&self) -> &str {
        self.bundles
            .first()
            .and_then(|b| b.locales.first())
            .map_or("en", |id| id.language.as_str())
    }
    pub fn system() -> Self {
        let requested = std::env::var("MONNID_LANG")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(sys_locale::get_locale)
            .unwrap_or_else(|| "en".to_owned());
        Self::new(&requested)
    }

    pub fn new(requested: &str) -> Self {
        let language = requested.trim().split(['-', '_', '.']).next().unwrap_or("");
        let mut bundles = Vec::with_capacity(2);
        if language.eq_ignore_ascii_case("ru") {
            bundles.extend(load("ru", RUSSIAN));
        }
        bundles.extend(load("en", ENGLISH));
        if let Some(active) = bundles.first() {
            tracing::debug!(locale = %active.locales[0], "Selected interface language");
        }
        Self { bundles }
    }

    pub fn text(&self, key: &str, args: Option<&FluentArgs<'_>>) -> String {
        for bundle in &self.bundles {
            let Some(pattern) = bundle.get_message(key).and_then(|m| m.value()) else {
                continue;
            };
            let mut errors = Vec::new();
            let value = bundle.format_pattern(pattern, args, &mut errors);
            if errors.is_empty() {
                return value.into_owned();
            }
            tracing::warn!(key, ?errors, "Could not format translation");
        }
        tracing::warn!(key, "No usable translation");
        key.to_owned()
    }
}

fn load(tag: &str, source: &str) -> Option<Bundle> {
    let locale = tag.parse::<LanguageIdentifier>().ok()?;
    let resource = FluentResource::try_new(source.to_owned())
        .map_err(|(_, errors)| tracing::error!(tag, ?errors, "Invalid Fluent syntax"))
        .ok()?;
    let mut bundle = FluentBundle::new(vec![locale]);
    bundle
        .add_resource(resource)
        .map_err(|errors| tracing::error!(tag, ?errors, "Invalid Fluent messages"))
        .ok()?;
    Some(bundle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_language_and_resolves_references() {
        for tag in ["ru-RU", "RU_ru.UTF-8", "ru"] {
            let ru = I18n::new(tag);
            assert_eq!(ru.text("action-save", None), "Сохранить");
            assert_eq!(ru.text("welcome-title", None), "Добро пожаловать в Monnid");
        }
        assert_eq!(
            I18n::new("fr").text("welcome-title", None),
            "Welcome to Monnid"
        );
    }

    #[test]
    fn formats_project_and_counts() {
        let ru = I18n::new("ru");
        let mut args = FluentArgs::new();
        args.set("project", "Проект");
        assert!(ru.text("window-title", Some(&args)).contains("Проект"));
        for (count, suffix) in [
            (0, "открытых файлов"),
            (1, "открытый файл"),
            (2, "открытых файла"),
            (11, "открытых файлов"),
            (21, "открытый файл"),
            (24, "открытых файла"),
        ] {
            args.set("count", count);
            let text = ru.text("open-files", Some(&args));
            assert!(text.ends_with(suffix), "{text}");
        }
    }

    #[test]
    fn falls_back_for_missing_or_invalid_messages() {
        let mut locale = I18n::new("en");
        let partial = load("ru", "action-save = { $missing }");
        assert!(partial.is_some());
        locale.bundles.splice(0..0, partial);
        assert_eq!(locale.text("action-save", None), "Save");
        assert_eq!(locale.text("action-close", None), "Close");
        assert_eq!(locale.text("unknown-key", None), "unknown-key");
        assert!(load("ru", "bad = {").is_none());
    }
}

#[cfg(test)]
mod resources {
    use super::*;
    #[test]
    fn both_languages_have_the_same_messages_and_resolve_without_fallback() {
        let keys = |s: &str| {
            s.lines()
                .filter_map(|l| l.split_once(" =").map(|(key, _)| key.to_owned()))
                .collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(keys(ENGLISH), keys(RUSSIAN));
        for (tag, source) in [("ru", RUSSIAN), ("en", ENGLISH)] {
            let local = I18n {
                bundles: load(tag, source).into_iter().collect(),
            };
            let mut args = FluentArgs::new();
            args.set("project", "demo");
            args.set("count", 2);
            for k in keys(source) {
                assert_ne!(local.text(&k, Some(&args)), k)
            }
        }
    }
}
