use std::collections::HashMap;
use std::path::Path;

/// Key that holds a language's own display name inside a translation file.
pub const LANGUAGE_NAME_KEY: &str = "languagename";

/// One flat translation file: dotted keys mapped to text with `{0}`/`{1}` placeholders.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Catalog {
    language_name: Option<String>,
    entries: HashMap<String, String>,
}

impl Catalog {
    /// Parses a flat JSON object. Non-string values and empty strings are ignored,
    /// so a half-translated file still loads and missing keys fall back to English.
    pub fn parse(json: &str) -> Result<Self, String> {
        let raw: HashMap<String, serde_json::Value> =
            serde_json::from_str(json).map_err(|error| error.to_string())?;
        let mut catalog = Catalog::default();
        for (key, value) in raw {
            let Some(text) = value.as_str().filter(|text| !text.is_empty()) else {
                continue;
            };
            if key == LANGUAGE_NAME_KEY {
                catalog.language_name = Some(text.to_string());
            } else {
                catalog.entries.insert(key, text.to_string());
            }
        }
        Ok(catalog)
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&contents).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn language_name(&self) -> Option<&str> {
        self.language_name.as_deref()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn entries(&self) -> &HashMap<String, String> {
        &self.entries
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}
