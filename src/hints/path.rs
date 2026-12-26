use std::path::{Path, PathBuf};

const URI_SCHEMES: &[&str] = &[
    "ipfs:",
    "ipns:",
    "magnet:",
    "mailto:",
    "gemini://",
    "gopher://",
    "https://",
    "http://",
    "news:",
    "file:",
    "git://",
    "ssh:",
    "ssh://",
    "ftp://",
    "tel:",
];

/// Resolve `text` as an existing local filesystem path against `cwd`, returning `None` for
/// URI schemes, non-existent paths, or relative paths without an absolute `cwd`.
pub fn resolve_path_for_opening(text: &str, cwd: Option<&Path>) -> Option<PathBuf> {
    let text = text.trim();
    if text.is_empty() || URI_SCHEMES.iter().any(|s| text.starts_with(s)) {
        return None;
    }

    let expanded = expand_prefix(text)?;
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        cwd.filter(|cwd| cwd.is_absolute())?.join(expanded)
    };

    absolute.exists().then_some(absolute)
}

fn expand_prefix(text: &str) -> Option<PathBuf> {
    if let Some(rest) = text.strip_prefix("~/") {
        return Some(dirs::home_dir()?.join(rest));
    }
    if text == "~" {
        return dirs::home_dir();
    }
    if let Some(rest) = text.strip_prefix('$') {
        return expand_env_path(rest);
    }
    Some(PathBuf::from(text))
}

fn expand_env_path(rest: &str) -> Option<PathBuf> {
    let (var_name, tail) = rest.split_once('/').unwrap_or((rest, ""));
    if var_name.is_empty() {
        return None;
    }
    let base = PathBuf::from(std::env::var(var_name).ok()?);
    Some(if tail.is_empty() { base } else { base.join(tail) })
}
