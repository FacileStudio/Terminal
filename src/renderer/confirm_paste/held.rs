use super::text::{line_range, plural, Lines, LINE_CHARS_MAX};
use terminal_backend::paste;

const PREVIEW_LINES: usize = 4;
const WARN_COLOR: [u8; 4] = [224, 162, 78, 255];
const DANGER_COLOR: [u8; 4] = [226, 104, 91, 255];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    Lines,
    BracketedLines,
    BracketEnd,
}

#[derive(Debug)]
pub(crate) struct Held {
    pub text: String,
    pub reason: Reason,
    pub line_count: usize,
    pub bytes: usize,
    pub replaced: usize,
    pub shown: std::ops::Range<usize>,
    pub preview: Vec<String>,
}

fn scan_lines(text: &str) -> (usize, usize, Option<usize>) {
    let mut line_count = 0;
    let mut replaced = 0;
    let mut first_replaced_line = None;
    for (index, line) in Lines::new(text).enumerate() {
        let in_line = line.chars().filter(|&c| paste::is_replaced(c)).count();
        if in_line > 0 && first_replaced_line.is_none() {
            first_replaced_line = Some(index);
        }
        replaced += in_line;
        line_count = index + 1;
    }
    (line_count, replaced, first_replaced_line)
}

impl Held {
    pub(crate) fn new(text: String, bracketed: bool) -> Self {
        let reason = if !paste::is_safe_with(&text, true) {
            Reason::BracketEnd
        } else if bracketed {
            Reason::BracketedLines
        } else {
            Reason::Lines
        };
        let (line_count, replaced, first_replaced_line) = scan_lines(&text);
        let start = first_replaced_line.map_or(0, |line| line.saturating_sub(1));
        let end = (start + PREVIEW_LINES).min(line_count);
        let shown = end.saturating_sub(PREVIEW_LINES)..end;
        let preview = Lines::new(&text)
            .skip(shown.start)
            .take(shown.len())
            .map(|line| line.chars().take(LINE_CHARS_MAX).collect())
            .collect();
        Self {
            bytes: text.len(),
            text,
            reason,
            line_count,
            replaced,
            shown,
            preview,
        }
    }

    pub(crate) fn title(&self) -> String {
        match self.reason {
            Reason::BracketEnd => "Paste holds a bracketed paste end".to_owned(),
            Reason::Lines | Reason::BracketedLines => {
                format!("Paste {}?", plural(self.line_count, "line"))
            }
        }
    }

    pub(crate) fn why(&self) -> &'static str {
        match self.reason {
            Reason::Lines => {
                "The program isn't taking a bracketed paste, so each line runs as typed."
            }
            Reason::BracketedLines => {
                "Line breaks are confirmed even in bracketed pastes (paste-bracketed-safe)."
            }
            Reason::BracketEnd => "It could end the paste early and let the rest run as typed.",
        }
    }

    pub(crate) fn meta(&self) -> String {
        let mut meta = format!(
            "{} · {}",
            plural(self.line_count, "line"),
            plural(self.bytes, "byte")
        );
        if self.replaced > 0 {
            meta.push_str(&format!(
                " · {} sent as spaces",
                plural(self.replaced, "control character")
            ));
        }
        meta
    }

    pub(crate) fn shown(&self) -> std::ops::Range<usize> {
        self.shown.clone()
    }

    pub(crate) fn hidden(&self) -> Option<String> {
        let len = self.line_count;
        let shown = self.shown();
        if shown.start == 0 && shown.end == len {
            return None;
        }
        if shown.start == 0 {
            let more = len - shown.end;
            return Some(format!(
                "+{more} more {}",
                if more == 1 { "line" } else { "lines" }
            ));
        }
        let mut parts = vec![line_range(1, shown.start)];
        if shown.end < len {
            parts.push(line_range(shown.end + 1, len));
        }
        Some(format!("{} hidden", parts.join(" and ")))
    }

    pub(crate) fn accent(&self) -> [u8; 4] {
        if self.reason == Reason::BracketEnd {
            DANGER_COLOR
        } else {
            WARN_COLOR
        }
    }
}
