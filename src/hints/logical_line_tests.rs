use super::logical_line::{trim_match_tail, GridMatch, LogicalLine};
use terminal_backend::ansi::CursorShape;
use terminal_backend::config::hints::DEFAULT_URL_REGEX;
use terminal_backend::crosswords::pos::{Column, Line, Pos};
use terminal_backend::crosswords::square::Wide;
use terminal_backend::crosswords::{Crosswords, CrosswordsSize};
use terminal_backend::event::{VoidListener, WindowId};
use terminal_unicode::UnicodeWidthChar;

fn mock_term(content: &str) -> Crosswords<VoidListener> {
    let lines: Vec<&str> = content.split('\n').collect();
    let num_cols = lines
        .iter()
        .map(|l| l.chars().filter(|c| *c != '\r').map(|c| c.width().unwrap()).sum())
        .max()
        .unwrap_or(0);
    let size = CrosswordsSize::new(num_cols, lines.len());
    let mut term = Crosswords::new(size, CursorShape::Block, VoidListener {}, WindowId::from(0), 0, 10_000);
    for (idx, text) in lines.iter().enumerate() {
        let line = Line(idx as i32);
        if !text.ends_with('\r') && line + 1 != lines.len() {
            term.grid[line][Column(num_cols - 1)].set_wrapline(true);
        }
        let mut col = 0;
        for c in text.chars().take_while(|c| *c != '\r') {
            term.grid[line][Column(col)].set_c(c);
            let width = c.width().unwrap();
            if width == 2 {
                term.grid[line][Column(col)].set_wide(Wide::Wide);
                term.grid[line][Column(col + 1)].set_wide(Wide::Spacer);
            }
            col += width;
        }
    }
    term
}

fn match_at(term: &Crosswords<VoidListener>, row: i32, col: usize) -> Option<GridMatch> {
    let regex = onig::Regex::new(DEFAULT_URL_REGEX).unwrap();
    let point = Pos::new(Line(row), Column(col));
    LogicalLine::extract(term, point)?.match_at(term, point, &regex, true)
}

#[test]
fn test_match_at_point_plain_ascii_line() {
    let term = mock_term(
        "Dev server is listening at http://localhost:1313/ (bind address 127.0.0.1)",
    );

    for col in [27, 35, 48] {
        let m = match_at(&term, 0, col).unwrap_or_else(|| panic!("no match at col {col}"));
        assert_eq!(m.text, "http://localhost:1313/");
        assert_eq!(m.start, Pos::new(Line(0), Column(27)));
        assert_eq!(m.end, Pos::new(Line(0), Column(48)));
    }
    assert!(match_at(&term, 0, 26).is_none());
    assert!(match_at(&term, 0, 50).is_none());
}

#[test]
fn test_match_at_point_multibyte_prefix() {
    let term = mock_term("\u{2502}\u{2502} see http://a.b/c after");

    let m = match_at(&term, 0, 10).expect("hover on the url");
    assert_eq!(m.text, "http://a.b/c");
    assert_eq!(m.start, Pos::new(Line(0), Column(7)));
    assert_eq!(m.end, Pos::new(Line(0), Column(18)));
}

#[test]
fn test_match_at_point_wide_prefix() {
    let term = mock_term("\u{65e5}\u{672c} http://a.b/c");

    let m = match_at(&term, 0, 8).expect("hover on the url");
    assert_eq!(m.text, "http://a.b/c");
    assert_eq!(m.start, Pos::new(Line(0), Column(5)));
    assert_eq!(m.end, Pos::new(Line(0), Column(16)));
}

#[test]
fn test_match_at_point_wrapped_url() {
    let term = mock_term("see http://examp\nle.com/path here");

    let from_first = match_at(&term, 0, 6).expect("hover on first row");
    assert_eq!(from_first.text, "http://example.com/path");
    assert_eq!(from_first.start, Pos::new(Line(0), Column(4)));
    assert_eq!(from_first.end, Pos::new(Line(1), Column(10)));

    let from_second = match_at(&term, 1, 3).expect("hover on second row");
    assert_eq!(from_second, from_first);
    assert!(match_at(&term, 1, 13).is_none());
}

#[test]
fn test_match_at_point_clipped_long_line() {
    let url = "http://example.com/path";
    let mut rows: Vec<String> = (0..201).map(|_| "x".repeat(300)).collect();
    rows[100] = format!(
        "{} {} {}",
        "x".repeat(99),
        url,
        "x".repeat(300 - 99 - url.len() - 2)
    );
    let term = mock_term(&rows.join("\n"));

    let m = match_at(&term, 100, 110).expect("hover on the url");
    assert_eq!(m.text, url);
    assert_eq!(m.start, Pos::new(Line(100), Column(100)));
    assert_eq!(m.end, Pos::new(Line(100), Column(122)));
    assert!(match_at(&term, 100, 95).is_none());
}

#[test]
fn test_trim_match_tail_cases() {
    let cases = [
        ("http://a.b/c", "http://a.b/c"),
        ("http://a.b/c)x", "http://a.b/c"),
        ("http://a.b/(c)", "http://a.b/(c)"),
        ("http://a.b/c,.", "http://a.b/c"),
        ("https://example.com)", "https://example.com"),
        ("https://example.com,", "https://example.com"),
        ("https://example.com.", "https://example.com"),
        ("https://example.com/path(with)parens", "https://example.com/path(with)parens"),
        ("https://example.com/path)", "https://example.com/path"),
        ("https://example.com.'),", "https://example.com"),
        ("https://example.com/path]", "https://example.com/path"),
        ("https://example.com/path[with]brackets", "https://example.com/path[with]brackets"),
        (")", ""),
    ];
    for (input, expected) in cases {
        assert_eq!(&input[..trim_match_tail(input)], expected);
    }
}
