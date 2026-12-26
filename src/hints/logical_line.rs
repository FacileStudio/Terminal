use terminal_backend::crosswords::pos::{Column, Line, Pos};
use terminal_backend::crosswords::square::Wide;
use terminal_backend::crosswords::Crosswords;
use terminal_backend::event::EventListener;

/// A regex match resolved against the grid with inclusive cell bounds.
#[derive(Debug, PartialEq, Eq)]
pub struct GridMatch {
    pub start: Pos,
    pub end: Pos,
    pub text: String,
}

/// The logical (unwrapped) line under a point, paired with a byte-to-cell map.
pub struct LogicalLine {
    text: String,
    map: Vec<Pos>,
}

impl LogicalLine {
    /// Extract the logical line containing `point`, following soft wraps in both directions.
    pub fn extract<T: EventListener>(term: &Crosswords<T>, point: Pos) -> Option<Self> {
        let (start_line, end_line) = wrapped_line_bounds(term, point)?;
        let cols = term.columns();
        let rows = (end_line - start_line + 1) as usize;
        let mut text = String::with_capacity(rows * cols);
        let mut map = Vec::with_capacity(rows * cols);

        for l in start_line..=end_line {
            append_row_cells(term, Line(l), cols, &mut text, &mut map);
        }
        while text.ends_with(' ') {
            text.pop();
            map.pop();
        }

        Some(LogicalLine { text, map })
    }

    /// Find the regex match covering `point` in this line.
    pub fn match_at<T: EventListener>(
        &self,
        term: &Crosswords<T>,
        point: Pos,
        regex: &onig::Regex,
        post_processing: bool,
    ) -> Option<GridMatch> {
        let mut region = onig::Region::new();
        let mut offset = 0;

        while offset < self.text.len() {
            let (m_start, m_end) = search_next(&self.text, offset, regex, &mut region)?;
            offset = m_end.max(m_start + 1);

            if m_start >= m_end || m_end > self.map.len() {
                continue;
            }
            if point < self.map[m_start] {
                break;
            }
            if let Some(found) =
                self.resolve_span(term, point, (m_start, m_end), post_processing)
            {
                return Some(found);
            }
        }

        None
    }

    fn resolve_span<T: EventListener>(
        &self,
        term: &Crosswords<T>,
        point: Pos,
        span: (usize, usize),
        post_processing: bool,
    ) -> Option<GridMatch> {
        let (m_start, m_end) = span;
        let trimmed_len = if post_processing {
            trim_match_tail(&self.text[m_start..m_end])
        } else {
            m_end - m_start
        };
        if trimmed_len == 0 {
            return None;
        }
        let mut end = self.map[m_start + trimmed_len - 1];
        if point > end {
            return None;
        }
        if end.col.0 + 1 < term.columns() && term.grid[end.row][end.col].wide() == Wide::Wide {
            end.col = Column(end.col.0 + 1);
        }

        Some(GridMatch {
            start: self.map[m_start],
            end,
            text: self.text[m_start..m_start + trimmed_len].to_string(),
        })
    }
}

fn wrapped_line_bounds<T: EventListener>(
    term: &Crosswords<T>,
    point: Pos,
) -> Option<(i32, i32)> {
    const SCAN_CELLS: usize = 2048;

    let cols = term.columns();
    let topmost = -(term.history_size() as i32);
    let bottommost = term.bottommost_line().0;
    if cols == 0 || point.row.0 < topmost || point.row.0 > bottommost || point.col.0 >= cols {
        return None;
    }

    let wraps = |line: i32| term.grid[Line(line)][Column(cols - 1)].wrapline();
    let max_rows = (SCAN_CELLS / cols).max(1) as i32;

    let mut start_line = point.row.0;
    while start_line > topmost && point.row.0 - start_line < max_rows && wraps(start_line - 1) {
        start_line -= 1;
    }
    let mut end_line = point.row.0;
    while end_line < bottommost && end_line - point.row.0 < max_rows && wraps(end_line) {
        end_line += 1;
    }
    Some((start_line, end_line))
}

fn append_row_cells<T: EventListener>(
    term: &Crosswords<T>,
    line: Line,
    cols: usize,
    text: &mut String,
    map: &mut Vec<Pos>,
) {
    for c in 0..cols {
        let col = Column(c);
        let pos = Pos::new(line, col);
        let square = &term.grid[line][col];
        if matches!(square.wide(), Wide::Spacer | Wide::LeadingSpacer) {
            continue;
        }
        for (i, ch) in term.grid.cell_text(pos).enumerate() {
            let ch = if i == 0 && ch == '\0' { ' ' } else { ch };
            text.push(ch);
            map.extend(std::iter::repeat_n(pos, ch.len_utf8()));
        }
    }
}

fn search_next(
    text: &str,
    offset: usize,
    regex: &onig::Regex,
    region: &mut onig::Region,
) -> Option<(usize, usize)> {
    const RETRY_LIMIT: u32 = 100_000;

    region.clear();
    let match_param = onig::MatchParam::default();
    unsafe {
        onig_sys::onig_set_retry_limit_in_search_of_match_param(
            match_param.as_raw(),
            RETRY_LIMIT.into(),
        );
    }
    let found = regex.search_with_param(
        text,
        offset,
        text.len(),
        onig::SearchOptions::SEARCH_OPTION_NONE,
        Some(region),
        match_param,
    );
    match found {
        Ok(Some(_)) => region.pos(0),
        Ok(None) | Err(_) => None,
    }
}

pub(super) fn trim_match_tail(text: &str) -> usize {
    let mut open_parens = 0i32;
    let mut open_brackets = 0i32;
    let mut cut = text.len();
    for (idx, ch) in text.char_indices() {
        match ch {
            '(' => open_parens += 1,
            '[' => open_brackets += 1,
            ')' if open_parens == 0 => {
                cut = idx;
                break;
            }
            ')' => open_parens -= 1,
            ']' if open_brackets == 0 => {
                cut = idx;
                break;
            }
            ']' => open_brackets -= 1,
            _ => (),
        }
    }
    text[..cut]
        .trim_end_matches(['.', ',', ':', ';', '?', '!', '(', '[', '\''])
        .len()
}
