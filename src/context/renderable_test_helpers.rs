use super::renderable::RenderableContent;
use terminal_backend::ansi::CursorShape;
use terminal_backend::crosswords::pos::{Column, Line};
use terminal_backend::crosswords::square::Square;
use terminal_backend::crosswords::{Crosswords, CrosswordsSize};
use terminal_backend::event::{TerminalDamage, VoidListener, WindowId};

pub(super) const COLS: usize = 40;
pub(super) const ROWS: usize = 12;

pub(super) fn new_term() -> Crosswords<VoidListener> {
    Crosswords::new(
        CrosswordsSize::new(COLS, ROWS),
        CursorShape::Block,
        VoidListener,
        WindowId::from(0),
        0,
        100,
    )
}

pub(super) fn row_text<R: std::ops::Index<Column, Output = Square> + ?Sized>(
    row: &R,
    cols: usize,
) -> String {
    (0..cols)
        .map(|c| {
            let ch = row[Column(c)].c();
            if ch == '\0' { ' ' } else { ch }
        })
        .collect()
}

pub(super) fn visible_range(term: &Crosswords<VoidListener>) -> std::ops::Range<i32> {
    let start = -(term.display_offset() as i32);
    start..start + term.screen_lines() as i32
}

pub(super) fn grid_text(term: &Crosswords<VoidListener>) -> Vec<String> {
    let cols = term.columns();
    visible_range(term).map(|y| row_text(&term.grid[Line(y)], cols)).collect()
}

pub(super) struct Frame {
    pub(super) content: RenderableContent,
    pub(super) painted: Vec<String>,
    pub(super) cursor_shaping_break: bool,
    pub(super) copied: usize,
    pub(super) rebuilt: Vec<usize>,
}

impl Frame {
    pub(super) fn new() -> Self {
        Self {
            content: RenderableContent::new(Default::default()),
            painted: vec![String::new(); ROWS],
            cursor_shaping_break: true,
            copied: 0,
            rebuilt: Vec::new(),
        }
    }

    pub(super) fn consume(
        &mut self,
        term: &mut Crosswords<VoidListener>,
        ui: &mut Option<TerminalDamage>,
    ) {
        let (rows, cols) = (term.screen_lines(), term.columns());
        if let Some(ui) = ui.take() {
            self.content.pending_update.set_terminal_damage(ui);
        }
        let snapshot_rows = self.content.visible_rows.len();
        self.rebuilt.clear();
        if !self.content.update_from_terminal(term, false) {
            return;
        }
        self.copied = self.content.visible_rows.iter().filter(|row| row.dirty()).count();
        let damage = self.resolve_frame_damage();
        self.painted.resize(rows, String::new());
        if matches!(damage, TerminalDamage::Full) || snapshot_rows != rows {
            self.rebuild_rows(cols, true);
            return;
        }
        if let TerminalDamage::Scroll(scroll) = damage {
            scroll.rotate(&mut self.painted);
        }
        if matches!(damage, TerminalDamage::Partial | TerminalDamage::Scroll(_)) {
            self.rebuild_rows(cols, false);
        }
    }

    fn resolve_frame_damage(&mut self) -> TerminalDamage {
        let cursor = &self.content.cursor;
        let shaped = (self.cursor_shaping_break
            && cursor.is_visible()
            && cursor.content != CursorShape::Hidden)
            .then_some((cursor.pos.row.0 as u16, cursor.pos.col.0 as u16));
        let marked = self.content.mark_cursor_rows(shaped);
        let damage = std::mem::replace(&mut self.content.frame_damage, TerminalDamage::Noop);
        if marked && matches!(damage, TerminalDamage::Noop | TerminalDamage::CursorOnly) {
            TerminalDamage::Partial
        } else {
            damage
        }
    }

    fn rebuild_rows(&mut self, cols: usize, all: bool) {
        for (y, (painted, row)) in
            self.painted.iter_mut().zip(&mut self.content.visible_rows).enumerate()
        {
            if !all && !row.dirty() {
                continue;
            }
            *painted = row_text(row, cols);
            row.set_dirty(false);
            self.rebuilt.push(y);
        }
    }
}
