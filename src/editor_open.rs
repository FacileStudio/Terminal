use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLocation {
    pub path: PathBuf,
    pub line: Option<u32>,
    pub col: Option<u32>,
}

fn split_line_col(raw: &str) -> (&str, Option<u32>, Option<u32>) {
    let trimmed = raw.trim().trim_end_matches(':');
    let parts: Vec<&str> = trimmed.rsplitn(3, ':').collect();
    if parts.len() == 3 {
        if let (Ok(col), Ok(line)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
            return (parts[2], Some(line), Some(col));
        }
    }
    if parts.len() >= 2 {
        if let Ok(line) = parts[0].parse::<u32>() {
            let prefix = &trimmed[..trimmed.len() - parts[0].len() - 1];
            return (prefix, Some(line), None);
        }
    }
    (trimmed, None, None)
}

pub fn parse_file_location(text: &str, cwd: Option<&Path>) -> Option<FileLocation> {
    let (candidate, line, col) = split_line_col(text);
    let path = crate::hints::resolve_path_for_opening(candidate, cwd)?;
    Some(FileLocation { path, line, col })
}

fn build_editor_args(editor_bin: &str, loc: &FileLocation) -> Vec<String> {
    let base = Path::new(editor_bin)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(editor_bin);
    let path_str = loc.path.to_string_lossy();
    let goto = match (loc.line, loc.col) {
        (Some(l), Some(c)) => format!("{path_str}:{l}:{c}"),
        (Some(l), None) => format!("{path_str}:{l}"),
        _ => path_str.clone().into_owned(),
    };
    match base {
        "code" | "code-insiders" | "cursor" | "codium" => vec!["--goto".into(), goto],
        "zed" | "subl" | "helix" | "hx" => vec![goto],
        "nvim" | "vim" | "vi" => match loc.line {
            Some(line) => vec![format!("+{line}"), path_str.into_owned()],
            None => vec![path_str.into_owned()],
        },
        _ => vec![path_str.into_owned()],
    }
}

fn is_tui_editor(editor_bin: &str) -> bool {
    let base = Path::new(editor_bin)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(editor_bin);
    matches!(
        base,
        "nvim" | "vim" | "vi" | "hx" | "helix" | "nano" | "micro" | "emacs"
    )
}

pub fn open_file_location(loc: &FileLocation) -> bool {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            std::env::var("EDITOR")
                .ok()
                .filter(|s| !s.trim().is_empty())
        });
    let Some(editor) = editor else {
        return false;
    };
    let mut parts = editor.split_whitespace();
    let Some(bin) = parts.next() else {
        return false;
    };
    let mut args: Vec<String> = parts.map(str::to_string).collect();
    args.extend(build_editor_args(bin, loc));

    if is_tui_editor(bin) {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let mut cmd = Command::new(exe);
        cmd.arg("-e").arg(bin).args(&args);
        return cmd.spawn().is_ok();
    }

    Command::new(bin).args(&args).spawn().is_ok()
}

pub fn try_open_hint_in_editor(text: &str, cwd: Option<&Path>) -> bool {
    let Some(loc) = parse_file_location(text, cwd) else {
        return false;
    };
    loc.line.is_some() && open_file_location(&loc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_path_line_and_col() {
        assert_eq!(
            split_line_col("src/main.rs:42:10"),
            ("src/main.rs", Some(42), Some(10))
        );
        assert_eq!(
            split_line_col("src/main.rs:42"),
            ("src/main.rs", Some(42), None)
        );
        assert_eq!(split_line_col("src/main.rs"), ("src/main.rs", None, None));
    }

    #[test]
    fn builds_editor_specific_goto_args() {
        let loc = FileLocation {
            path: PathBuf::from("/tmp/a.rs"),
            line: Some(12),
            col: Some(4),
        };
        assert_eq!(
            build_editor_args("code", &loc),
            vec!["--goto", "/tmp/a.rs:12:4"]
        );
        assert_eq!(build_editor_args("zed", &loc), vec!["/tmp/a.rs:12:4"]);
        assert_eq!(build_editor_args("nvim", &loc), vec!["+12", "/tmp/a.rs"]);
    }
}
