use std::collections::BTreeSet;
use std::fmt::Display;

/// Replaces `{0}`, `{1}`, ... with the matching argument. A placeholder without an
/// argument is left as written so a bad translation never panics.
pub fn substitute(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after
            .find('}')
            .and_then(|end| after[..end].parse::<usize>().ok().map(|index| (index, end)))
        {
            Some((index, end)) if index < args.len() => {
                out.push_str(&args[index].to_string());
                rest = &after[end + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Placeholder numbers used by a template, e.g. `"{0} at {1}"` gives `{0, 1}`.
pub fn placeholders(template: &str) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        if let Some(end) = after.find('}')
            && let Ok(index) = after[..end].parse::<usize>()
        {
            found.insert(index);
        }
        rest = after;
    }
    found
}
