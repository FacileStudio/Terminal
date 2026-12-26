use super::logical_line::trim_match_tail;
use super::state::HintMatch;
use std::rc::Rc;
use terminal_backend::config::hints::Hint;
use terminal_backend::crosswords::grid::Dimensions;
use terminal_backend::crosswords::pos::{Column, Line, Pos};
use terminal_backend::crosswords::Crosswords;
use terminal_backend::event::EventListener;

pub(super) fn find_regex_matches<T: EventListener>(
    term: &Crosswords<T>,
    regex: &onig::Regex,
    hint: Rc<Hint>,
    out: &mut Vec<HintMatch>,
) {
    let grid = &term.grid;
    let display_offset = grid.display_offset() as i32;
    let total_lines = grid.total_lines() as i32;

    for line_idx in 0..grid.screen_lines() {
        let line = Line(line_idx as i32 - display_offset);
        if line < Line(0) || line.0 >= total_lines {
            continue;
        }
        collect_line_regex_matches(term, line, regex, &hint, out);
    }
}

fn collect_line_regex_matches<T: EventListener>(
    term: &Crosswords<T>,
    line: Line,
    regex: &onig::Regex,
    hint: &Rc<Hint>,
    out: &mut Vec<HintMatch>,
) {
    let (line_text, char_cols) = extract_line_text(term, line);
    for (start, end) in regex.find_iter(&line_text) {
        let Some(m) = build_regex_match(&line_text, &char_cols, line, (start, end), hint) else {
            continue;
        };
        out.push(m);
    }
}

fn build_regex_match(
    line_text: &str,
    char_cols: &[Column],
    line: Line,
    span: (usize, usize),
    hint: &Rc<Hint>,
) -> Option<HintMatch> {
    let first = line_text[..span.0].chars().count();
    let &start_col = char_cols.get(first)?;
    let mut match_text = line_text[span.0..span.1].to_string();

    if hint.post_processing {
        match_text.truncate(trim_match_tail(&match_text));
        if match_text.is_empty() {
            return None;
        }
    }

    let last = first + match_text.chars().count().saturating_sub(1);
    let end_col = char_cols[last.min(char_cols.len() - 1)];

    Some(HintMatch {
        text: match_text,
        start: Pos::new(line, start_col),
        end: Pos::new(line, end_col),
        hint: hint.clone(),
    })
}

pub(super) fn find_hyperlink_matches<T: EventListener>(
    term: &Crosswords<T>,
    hint: Rc<Hint>,
    out: &mut Vec<HintMatch>,
) {
    let grid = &term.grid;
    let display_offset = grid.display_offset() as i32;
    let total_lines = grid.total_lines() as i32;

    for line_idx in 0..grid.screen_lines() {
        let line = Line(line_idx as i32 - display_offset);
        if line < Line(0) || line.0 >= total_lines {
            continue;
        }
        collect_line_hyperlinks(term, line, &hint, out);
    }
}

fn collect_line_hyperlinks<T: EventListener>(
    term: &Crosswords<T>,
    line: Line,
    hint: &Rc<Hint>,
    out: &mut Vec<HintMatch>,
) {
    let cols = term.grid.columns();
    let mut col = 0usize;
    while col < cols {
        let Some(link) = term.cell_hyperlink(line, Column(col)) else {
            col += 1;
            continue;
        };

        let start_col = col;
        let mut end_col = col;
        while end_col < cols && term.cell_hyperlink(line, Column(end_col)).as_ref() == Some(&link)
        {
            end_col += 1;
        }

        out.push(HintMatch {
            text: link.uri().to_string(),
            start: Pos::new(line, Column(start_col)),
            end: Pos::new(line, Column(end_col - 1)),
            hint: hint.clone(),
        });
        col = end_col;
    }
}

fn extract_line_text<T: EventListener>(
    term: &Crosswords<T>,
    line: Line,
) -> (String, Vec<Column>) {
    let grid = &term.grid;
    let mut text = String::new();
    let mut cols = Vec::with_capacity(grid.columns());

    for col in 0..grid.columns() {
        let cell = &grid[line][Column(col)];
        text.push(cell.c());
        cols.push(Column(col));
        if cell.has_grapheme() {
            for &mark in grid.row(line).marks().get(col) {
                text.push(mark);
                cols.push(Column(col));
            }
        }
    }

    text.truncate(text.trim_end().len());
    (text, cols)
}
