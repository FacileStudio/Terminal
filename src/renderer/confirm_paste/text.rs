use terminal_backend::paste;

pub(crate) const LINE_CHARS_MAX: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece {
    Text,
    Replaced,
    Control,
}

pub(crate) struct Lines<'a> {
    rest: Option<&'a str>,
}

impl<'a> Lines<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self { rest: Some(text) }
    }
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        match rest.find(['\r', '\n']) {
            Some(at) => {
                let skip = if rest[at..].starts_with("\r\n") { 2 } else { 1 };
                let after = &rest[at + skip..];
                self.rest = (!after.is_empty()).then_some(after);
                Some(&rest[..at])
            }
            None => {
                self.rest = None;
                Some(rest)
            }
        }
    }
}

pub(crate) fn pieces(line: &str) -> Vec<(String, Piece)> {
    let mut pieces: Vec<(String, Piece)> = Vec::new();
    for c in line.chars().take(LINE_CHARS_MAX) {
        let (shown, kind) = if c == '\t' {
            (" ".to_owned(), Piece::Text)
        } else if paste::is_replaced(c) {
            (caret(c), Piece::Replaced)
        } else if c.is_control() {
            (caret(c), Piece::Control)
        } else {
            (c.to_string(), Piece::Text)
        };
        match pieces.last_mut() {
            Some((text, last)) if *last == kind => text.push_str(&shown),
            _ => pieces.push((shown, kind)),
        }
    }
    pieces
}

pub(crate) fn caret(c: char) -> String {
    match c as u32 {
        code @ 0..=0x1f => format!("^{}", char::from(code as u8 + 0x40)),
        0x7f => "^?".to_owned(),
        code => format!("<{code:02X}>"),
    }
}

pub(crate) fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

pub(crate) fn line_range(from: usize, to: usize) -> String {
    if from == to {
        format!("line {from}")
    } else {
        format!("lines {from}–{to}")
    }
}
