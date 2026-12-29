//! Texts of the command line, in the language of the person. Data and JSON are never translated.

use std::collections::BTreeMap;
use std::error::Error;
use std::sync::OnceLock;

use application::settings::use_cases::{GetSettingsHandler, GetSettingsQuery};
use application::shared::ports::PortError;
use bootstrap::Runtime;
use domain::LanguagePreference;

type Catalog = BTreeMap<String, String>;

static LANGUAGE: OnceLock<LanguagePreference> = OnceLock::new();

/// Follows the language chosen in the app. Until this runs, the one of the terminal is used.
pub async fn follow_settings(runtime: &Runtime) {
    let handler = GetSettingsHandler::new(runtime.app_settings());
    if let Ok(out) = handler.handle(GetSettingsQuery).await {
        let _already_known = LANGUAGE.set(out.settings.language());
    }
}

/// Text of `key` in `locales/cli`, with `subject` in its place.
#[must_use]
pub fn text(key: &str, subject: &str) -> String {
    static CATALOGS: OnceLock<[Catalog; 3]> = OnceLock::new();
    let catalogs = CATALOGS.get_or_init(|| {
        [
            read(include_str!("../../../locales/cli/en.json")),
            read(include_str!("../../../locales/cli/pt-BR.json")),
            read(include_str!("../../../locales/cli/es.json")),
        ]
    });
    fill(catalogs, language(), key, subject)
}

/// Texts of `--help` and of the refusals of the command line, in each language.
pub fn help_catalogs() -> &'static [Catalog; 3] {
    static CATALOGS: OnceLock<[Catalog; 3]> = OnceLock::new();
    CATALOGS.get_or_init(|| {
        [
            read(include_str!("../../../locales/help/en.json")),
            read(include_str!("../../../locales/help/pt-BR.json")),
            read(include_str!("../../../locales/help/es.json")),
        ]
    })
}

/// Text of `key` in `locales/help`. The help shows before the app opens, so it follows the
/// language of the terminal.
#[must_use]
pub fn help(key: &str) -> Option<&'static str> {
    in_language(help_catalogs(), language()).get(key).map(String::as_str)
}

/// Says why the command failed and ends the process.
pub fn fail(error: impl Into<Box<dyn Error + Send + Sync>>) -> ! {
    tell(error);
    std::process::exit(1);
}

/// Says what went wrong, apart from what the command answers.
pub fn tell(error: impl Into<Box<dyn Error + Send + Sync>>) {
    eprintln!("{}", describe(error.into().as_ref(), language()));
}

/// The message of the error code. The technical detail goes below it: the terminal is the log.
fn describe(error: &(dyn Error + Send + Sync + 'static), language: LanguagePreference) -> String {
    static CATALOGS: OnceLock<[Catalog; 3]> = OnceLock::new();
    let catalogs = CATALOGS.get_or_init(|| {
        [
            read(include_str!("../../../locales/errors/en.json")),
            read(include_str!("../../../locales/errors/pt-BR.json")),
            read(include_str!("../../../locales/errors/es.json")),
        ]
    });
    let unknown = PortError::rejected(error);
    let error = error.downcast_ref::<PortError>().unwrap_or(&unknown);
    let (code, subject) = error.message();
    let message = fill(catalogs, language, code, subject);
    match error {
        PortError::Validation(reason) | PortError::NotFound(reason) => match reason.detail() {
            Some(detail) => format!("{message}\n  {detail}"),
            None => message,
        },
        PortError::Refused { .. } | PortError::Git(_) => message,
        technical => format!("{message}\n  {technical}"),
    }
}

fn language() -> LanguagePreference {
    LANGUAGE.get().copied().unwrap_or_else(|| {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()));
        from_locale(locale.as_deref().unwrap_or_default())
    })
}

fn from_locale(locale: &str) -> LanguagePreference {
    match locale.get(..2) {
        Some("pt") => LanguagePreference::PtBr,
        Some("es") => LanguagePreference::Es,
        _ => LanguagePreference::En,
    }
}

fn read(json: &str) -> Catalog {
    serde_json::from_str(json).expect("the catalogs are checked by the tests")
}

fn in_language([en, pt_br, es]: &[Catalog; 3], language: LanguagePreference) -> &Catalog {
    match language {
        LanguagePreference::En => en,
        LanguagePreference::PtBr => pt_br,
        LanguagePreference::Es => es,
    }
}

fn fill(catalogs: &[Catalog; 3], language: LanguagePreference, key: &str, subject: &str) -> String {
    in_language(catalogs, language)
        .get(key)
        .map_or_else(|| key.to_owned(), |text| text.replace("{{subject}}", subject))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use application::shared::ports::PortError;
    use domain::LanguagePreference;

    use super::{Catalog, describe, from_locale, read};

    fn catalogs() -> [Catalog; 3] {
        [
            read(include_str!("../../../locales/cli/en.json")),
            read(include_str!("../../../locales/cli/pt-BR.json")),
            read(include_str!("../../../locales/cli/es.json")),
        ]
    }

    fn used_keys(folder: &Path, keys: &mut Vec<String>) {
        for entry in std::fs::read_dir(folder).expect("folder") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                used_keys(&path, keys);
            } else {
                let source = std::fs::read_to_string(&path).expect("source");
                let calls = source.split("text(\"").skip(1);
                keys.extend(calls.filter_map(|rest| Some(rest.split_once('"')?.0.to_owned())));
            }
        }
    }

    #[test]
    fn every_text_exists_in_every_language_and_none_is_left_over() {
        let mut used = Vec::new();
        let commands = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands");
        used_keys(&commands, &mut used);
        used.sort();
        used.dedup();
        for catalog in catalogs() {
            assert_eq!(catalog.into_keys().collect::<Vec<_>>(), used);
        }
    }

    #[test]
    fn a_failure_speaks_the_language_of_the_person() {
        let error = PortError::missing("card.not_found", "card-1");
        let messages = [LanguagePreference::En, LanguagePreference::PtBr, LanguagePreference::Es]
            .map(|language| describe(&error, language));
        assert!(messages.iter().all(|message| !message.contains("card.not_found")));
        assert_ne!(messages[0], messages[1]);
        assert_ne!(messages[1], messages[2]);
    }

    #[test]
    fn a_technical_failure_shows_its_detail_below_the_message() {
        let message = describe(&PortError::Io("denied".into()), LanguagePreference::En);
        assert!(message.ends_with("\n  io: denied"), "{message}");
        let message = describe(&std::io::Error::other("address in use"), LanguagePreference::En);
        assert!(message.ends_with("\n  address in use"), "{message}");
    }

    #[test]
    fn the_language_of_the_terminal_is_read_from_its_locale() {
        assert_eq!(from_locale("pt_BR.UTF-8"), LanguagePreference::PtBr);
        assert_eq!(from_locale("es_MX"), LanguagePreference::Es);
        assert_eq!(from_locale("C"), LanguagePreference::En);
        assert_eq!(from_locale(""), LanguagePreference::En);
    }
}
