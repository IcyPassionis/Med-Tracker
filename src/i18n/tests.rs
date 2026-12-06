use super::catalog::Catalog;
use super::discovery::discover_in;
use super::format::{placeholders, substitute};
use super::validate::compare;
use std::fs;
use std::path::{Path, PathBuf};

fn translations_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("translations")
}

fn load(name: &str) -> Catalog {
    Catalog::from_file(&translations_dir().join(name)).expect("translation file must parse")
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("med-tracker-i18n-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn substitute_fills_numbered_placeholders() {
    assert_eq!(
        substitute("{1} at {0}", &[&"08:00", &"Aspirin"]),
        "Aspirin at 08:00"
    );
    assert_eq!(substitute("{0}{0}", &[&7]), "77");
}

#[test]
fn substitute_leaves_unknown_placeholders_and_stray_braces() {
    assert_eq!(substitute("{0} {2} {x} {", &[&"a"]), "a {2} {x} {");
    assert_eq!(substitute("plain", &[]), "plain");
}

#[test]
fn placeholders_are_collected() {
    let found: Vec<usize> = placeholders("{1} then {0} then {1}").into_iter().collect();
    assert_eq!(found, vec![0, 1]);
}

#[test]
fn catalog_ignores_empty_and_non_string_values() {
    let catalog =
        Catalog::parse(r#"{"languagename":"Test","a":"x","b":"","c":5,"d":null}"#).unwrap();
    assert_eq!(catalog.language_name(), Some("Test"));
    assert_eq!(catalog.get("a"), Some("x"));
    assert_eq!(catalog.len(), 1);
}

#[test]
fn catalog_rejects_invalid_json() {
    assert!(Catalog::parse("[1,2").is_err());
}

#[test]
fn compare_reports_missing_extra_and_placeholder_problems() {
    let english = Catalog::parse(r#"{"a":"A {0}","b":"B","c":"C {0} {1}"}"#).unwrap();
    let other = Catalog::parse(r#"{"a":"X","c":"Y {0} {1}","z":"stray"}"#).unwrap();
    let report = compare(&english, &other);
    assert_eq!(report.missing, vec!["b"]);
    assert_eq!(report.extra, vec!["z"]);
    assert_eq!(report.placeholder_mismatch.len(), 1);
    assert_eq!(report.placeholder_mismatch[0].0, "a");
    assert!(report.has_errors());
}

#[test]
fn partial_language_has_no_errors_only_missing_keys() {
    let english = Catalog::parse(r#"{"a":"A","b":"B"}"#).unwrap();
    let partial = Catalog::parse(r#"{"languagename":"P","a":"X"}"#).unwrap();
    let report = compare(&english, &partial);
    assert_eq!(report.missing, vec!["b"]);
    assert!(!report.has_errors());
}

#[test]
fn discovery_lists_english_first_and_user_files_override() {
    let bundled = temp_dir("bundled");
    let user = temp_dir("user");
    fs::write(
        bundled.join("English.json"),
        r#"{"languagename":"English"}"#,
    )
    .unwrap();
    fs::write(bundled.join("Turkish.json"), r#"{"languagename":"Türkçe"}"#).unwrap();
    fs::write(
        user.join("Turkish.json"),
        r#"{"languagename":"Türkçe (mine)"}"#,
    )
    .unwrap();
    fs::write(user.join("German.json"), r#"{"languagename":"Deutsch"}"#).unwrap();
    fs::write(user.join("Broken.json"), "{ nope").unwrap();
    fs::write(user.join("notes.txt"), "ignored").unwrap();

    let found = discover_in(&[bundled.clone(), user.clone()]);
    let names: Vec<&str> = found.iter().map(|info| info.name.as_str()).collect();
    assert_eq!(names, vec!["English", "Deutsch", "Türkçe (mine)"]);

    let _ = fs::remove_dir_all(bundled);
    let _ = fs::remove_dir_all(user);
}

#[test]
fn discovery_always_offers_english() {
    let found = discover_in(&[PathBuf::from("/nonexistent/med-tracker")]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "English");
}

#[test]
fn language_without_languagename_uses_file_name() {
    let dir = temp_dir("noname");
    fs::write(dir.join("Klingon.json"), r#"{"a":"b"}"#).unwrap();
    let found = discover_in(std::slice::from_ref(&dir));
    assert!(
        found
            .iter()
            .any(|info| info.id == "Klingon" && info.name == "Klingon")
    );
    let _ = fs::remove_dir_all(dir);
}

fn other_language_files() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(translations_dir())
        .unwrap()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".json") && name != "English.json")
        .collect();
    names.sort();
    names
}

/// Always runs: translations may be partial, but must never contain keys English
/// lacks or placeholders that differ from English.
#[test]
fn shipped_translations_have_no_extra_keys_or_bad_placeholders() {
    let english = load("English.json");
    assert!(
        english.language_name().is_some(),
        "English.json needs languagename"
    );
    let mut problems = Vec::new();
    for name in other_language_files() {
        let catalog = load(&name);
        assert!(
            catalog.language_name().is_some(),
            "{name} needs languagename"
        );
        let report = compare(&english, &catalog);
        println!(
            "{name}: {} of {} keys missing",
            report.missing.len(),
            english.len()
        );
        for key in &report.extra {
            problems.push(format!("{name}: key not in English: {key}"));
        }
        for (key, en, tr) in &report.placeholder_mismatch {
            problems.push(format!(
                "{name}: {key}: placeholders differ: {en:?} vs {tr:?}"
            ));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// Translator checklist: `cargo test translations_are_complete -- --ignored`.
/// Fails with the list of missing keys. Ignored until Turkish is translated.
#[test]
#[ignore = "run when finishing a translation to list missing keys"]
fn translations_are_complete() {
    let english = load("English.json");
    let mut lines = Vec::new();
    for name in other_language_files() {
        let report = compare(&english, &load(&name));
        for key in &report.missing {
            lines.push(format!("{name}: missing {key}"));
        }
    }
    assert!(lines.is_empty(), "\n{}", lines.join("\n"));
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Catches typos: every literal key passed to `t("..")`/`tr("..", ..)` must exist.
#[test]
fn every_literal_key_used_in_source_exists_in_english() {
    let english = load("English.json");
    let mut files = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut missing = Vec::new();
    for file in files {
        if file.ends_with("i18n/tests.rs") {
            continue;
        }
        let source = fs::read_to_string(&file).unwrap();
        for call in ["t(\"", "tr(\""] {
            let mut rest = source.as_str();
            while let Some(position) = rest.find(call) {
                let before = rest[..position].chars().last();
                let after = &rest[position + call.len()..];
                let is_call = !before.is_some_and(|c| c.is_alphanumeric() || c == '_');
                if is_call && let Some(end) = after.find('"') {
                    let key = &after[..end];
                    if key.contains('.') && english.get(key).is_none() {
                        missing.push(format!("{}: {key}", file.display()));
                    }
                }
                rest = after;
            }
        }
    }
    assert!(
        missing.is_empty(),
        "keys missing from English.json:\n{}",
        missing.join("\n")
    );
}

#[test]
fn translation_with_different_placeholders_falls_back_to_english() {
    use super::lookup::pick_template;
    assert_eq!(
        pick_template(Some("günde bir {1}"), Some("{0} at {1}"), "k"),
        "{0} at {1}"
    );
    assert_eq!(
        pick_template(Some("{1} saat {0}"), Some("{0} at {1}"), "k"),
        "{1} saat {0}"
    );
    assert_eq!(pick_template(None, Some("English"), "k"), "English");
    assert_eq!(pick_template(None, None, "k"), "k");
}
