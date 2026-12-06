use super::catalog::Catalog;
use super::format::placeholders;

/// Differences between English and another language file.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// Keys English has that the language lacks (they fall back to English).
    pub missing: Vec<String>,
    /// Keys the language has that English does not (probably typos or stale keys).
    pub extra: Vec<String>,
    /// Keys whose `{n}` placeholders differ from English: (key, english, translated).
    pub placeholder_mismatch: Vec<(String, String, String)>,
}

impl Report {
    /// Errors that must fail a check. Missing keys are only a to-do list because
    /// partial languages are allowed to load.
    #[cfg(test)]
    pub fn has_errors(&self) -> bool {
        !self.extra.is_empty() || !self.placeholder_mismatch.is_empty()
    }
}

pub fn compare(english: &Catalog, other: &Catalog) -> Report {
    let mut report = Report::default();
    for (key, english_text) in english.entries() {
        match other.get(key) {
            None => report.missing.push(key.clone()),
            Some(text) if placeholders(text) != placeholders(english_text) => report
                .placeholder_mismatch
                .push((key.clone(), english_text.clone(), text.to_string())),
            Some(_) => {}
        }
    }
    report.extra = other
        .entries()
        .keys()
        .filter(|key| english.get(key).is_none())
        .cloned()
        .collect();
    report.missing.sort();
    report.extra.sort();
    report.placeholder_mismatch.sort();
    report
}
