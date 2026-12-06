use super::catalog::Catalog;
use std::fmt;
use std::path::{Path, PathBuf};

/// A language file found on disk. `id` is the file name without `.json` and is what
/// `settings.json` stores; `name` is the file's own `languagename`.
#[derive(Debug, Clone, PartialEq)]
pub struct LanguageInfo {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

impl fmt::Display for LanguageInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// Folder users can drop extra language files into.
pub fn user_translations_dir() -> Option<PathBuf> {
    crate::persistence::data_dir().map(|dir| dir.join("translations"))
}

/// Bundled folder, resolved like `audio/` and `icons/` (the working directory is
/// moved to the resource root at startup).
fn bundled_translations_dir() -> PathBuf {
    PathBuf::from("translations")
}

pub fn discover_languages() -> Vec<LanguageInfo> {
    let user = user_translations_dir();
    let mut dirs = vec![bundled_translations_dir()];
    dirs.extend(user);
    discover_in(&dirs)
}

/// Scans folders in order; a later folder replaces an earlier file with the same id,
/// so user files can override bundled ones. English is always listed first.
pub fn discover_in(dirs: &[PathBuf]) -> Vec<LanguageInfo> {
    let mut found: Vec<LanguageInfo> = Vec::new();
    for dir in dirs {
        for info in scan_dir(dir) {
            match found.iter_mut().find(|existing| existing.id == info.id) {
                Some(existing) => *existing = info,
                None => found.push(info),
            }
        }
    }
    if !found.iter().any(|info| info.id == "English") {
        found.push(LanguageInfo {
            id: "English".to_string(),
            name: "English".to_string(),
            path: PathBuf::new(),
        });
    }
    found.sort_by(|a, b| {
        (a.id != "English", a.name.to_lowercase()).cmp(&(b.id != "English", b.name.to_lowercase()))
    });
    found
}

fn scan_dir(dir: &Path) -> Vec<LanguageInfo> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut infos = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let Some(id) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        match Catalog::from_file(&path) {
            Ok(catalog) => infos.push(LanguageInfo {
                id: id.to_string(),
                name: catalog.language_name().unwrap_or(id).to_string(),
                path,
            }),
            Err(error) => eprintln!("Skipping translation file: {error}"),
        }
    }
    infos
}

/// Loads a language by id, preferring the user folder over the bundled one.
/// A user file that fails to parse does not hide a valid bundled file.
pub fn load_language(id: &str) -> Result<Catalog, String> {
    let file = format!("{id}.json");
    let mut candidates: Vec<PathBuf> = user_translations_dir()
        .map(|dir| dir.join(&file))
        .into_iter()
        .collect();
    candidates.push(bundled_translations_dir().join(&file));
    let mut last_error = format!("no {file} found");
    for path in candidates.iter().filter(|path| path.is_file()) {
        match Catalog::from_file(path) {
            Ok(catalog) => return Ok(catalog),
            Err(error) => {
                eprintln!("Skipping unreadable translation file: {error}");
                last_error = error;
            }
        }
    }
    Err(last_error)
}
