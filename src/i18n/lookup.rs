use super::catalog::Catalog;
use super::discovery;
use super::format::{placeholders, substitute};
use super::validate::compare;
use std::fmt::Display;
use std::sync::RwLock;

const ENGLISH_ID: &str = "English";
/// English is compiled in so the UI is never blank, even if `translations/` is missing.
const ENGLISH_JSON: &str = include_str!("../../translations/English.json");

struct State {
    english: Catalog,
    active: Option<Catalog>,
}

static STATE: RwLock<Option<State>> = RwLock::new(None);

fn english_catalog() -> Catalog {
    Catalog::parse(ENGLISH_JSON).unwrap_or_else(|error| {
        eprintln!("Built-in English translation is invalid: {error}");
        Catalog::default()
    })
}

fn with_state<R>(read: impl FnOnce(&State) -> R) -> R {
    {
        let guard = STATE
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(state) = guard.as_ref() {
            return read(state);
        }
    }
    let mut guard = STATE
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let state = guard.get_or_insert_with(|| State {
        english: english_catalog(),
        active: None,
    });
    read(state)
}

/// Prints translator-facing problems to stderr. The language still loads: missing
/// keys fall back to English and unknown keys are simply never looked up.
fn warn_about_problems(language_id: &str, catalog: &Catalog) {
    let report = compare(&english_catalog(), catalog);
    if !report.missing.is_empty() {
        eprintln!(
            "Language '{language_id}' is missing {} keys; English is used for them.",
            report.missing.len()
        );
    }
    for key in &report.extra {
        eprintln!("Language '{language_id}' has a key English does not: {key}");
    }
    for (key, english, translated) in &report.placeholder_mismatch {
        eprintln!(
            "Language '{language_id}': {key} has different placeholders ({translated:?} vs English {english:?})"
        );
    }
}

/// Loads the saved language. Call once at startup and again when the user picks another.
pub fn init(language_id: &str) {
    set_language(language_id);
}

/// Switches the active language. Unknown or unreadable languages fall back to
/// English; the return value says whether the requested language is now active.
pub fn set_language(language_id: &str) -> bool {
    let mut loaded = true;
    let active = if language_id == ENGLISH_ID {
        None
    } else {
        match discovery::load_language(language_id) {
            Ok(catalog) => {
                warn_about_problems(language_id, &catalog);
                Some(catalog)
            }
            Err(error) => {
                eprintln!("Language '{language_id}' not loaded, using English: {error}");
                loaded = false;
                None
            }
        }
    };
    let mut guard = STATE
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let english = guard
        .take()
        .map(|state| state.english)
        .unwrap_or_else(english_catalog);
    *guard = Some(State { english, active });
    loaded
}

/// Text for `key` in the active language, then English, then the key itself.
pub fn t(key: &str) -> String {
    with_state(|state| {
        state
            .active
            .as_ref()
            .and_then(|catalog| catalog.get(key))
            .or_else(|| state.english.get(key))
            .unwrap_or(key)
            .to_string()
    })
}

/// Like [`t`], then fills `{0}`, `{1}`, ... from `args`. A translation whose
/// placeholders differ from English is ignored so raw `{0}` never reaches the UI.
pub fn tr(key: &str, args: &[&dyn Display]) -> String {
    let text = with_state(|state| {
        pick_template(
            state.active.as_ref().and_then(|catalog| catalog.get(key)),
            state.english.get(key),
            key,
        )
    });
    substitute(&text, args)
}

/// Active-language template unless its placeholders differ from English.
pub(super) fn pick_template(active: Option<&str>, english: Option<&str>, key: &str) -> String {
    match (active, english) {
        (Some(active), Some(english)) if placeholders(active) != placeholders(english) => {
            english.to_string()
        }
        (Some(text), _) | (None, Some(text)) => text.to_string(),
        (None, None) => key.to_string(),
    }
}
