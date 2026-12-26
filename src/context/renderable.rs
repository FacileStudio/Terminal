pub use super::pending_update::PendingUpdate;

use rustc_hash::FxHashMap;
use std::time::Instant;
use terminal_backend::ansi::graphics::{
    AtlasPlacement, KittyPlacement, StoredImage, VirtualPlacement,
};
use terminal_backend::config::colors::term::TermColors;
use terminal_backend::config::CursorConfig;
use terminal_backend::crosswords::grid::row::Row;
use terminal_backend::crosswords::pos::CursorState;
use terminal_backend::crosswords::square::Square;
use terminal_backend::crosswords::{Crosswords, Mode};
use terminal_backend::event::{EventListener, ScrollDamage, TerminalDamage};
use terminal_backend::selection::SelectionRange;

#[derive(Clone, Copy, Debug)]
pub enum BackgroundState {
    Set(terminal_backend::sugarloaf::Color),
    Reset,
}

#[derive(Clone, Copy, Debug)]
pub enum WindowUpdate {
    Background(BackgroundState),
}

#[derive(Clone, Copy, Debug)]
pub struct HintLabel {
    pub position: terminal_backend::crosswords::pos::Pos,
    pub label: char,
    pub is_first: bool,
}

#[derive(Default)]
pub struct RenderableContent {
    pub cursor: CursorState,
    pub has_blinking_enabled: bool,
    pub is_blinking_cursor_visible: bool,
    pub selection_range: Option<SelectionRange>,
    pub hint_labels: Option<Vec<HintLabel>>,
    pub highlighted_hint: Option<crate::hints::HintMatch>,
    pub hint_matches: Option<Vec<terminal_backend::crosswords::search::Match>>,
    pub last_typing: Option<Instant>,
    pub last_blink_toggle: Option<Instant>,
    pub pending_update: PendingUpdate,
    pub background: Option<BackgroundState>,
    pub frame_damage: TerminalDamage,
    pub visible_rows: Vec<Row<Square>>,
    pub row_styles: Vec<Vec<terminal_backend::crosswords::style::Style>>,
    pub shaped_cursor: Option<(u16, u16)>,
    pub extras: FxHashMap<u16, terminal_backend::crosswords::square::Extras>,
    pub term_colors: TermColors,
    pub display_offset: usize,
    pub columns: usize,
    pub screen_lines: usize,
    pub history_size: usize,
    pub lines_evicted: u64,
    pub atlas_placements: Vec<AtlasPlacement>,
    pub blinking_cursor: bool,
    pub is_vi_mode: bool,
    pub kitty_virtual_placements: FxHashMap<(u32, u32), VirtualPlacement>,
    pub kitty_images: FxHashMap<u32, StoredImage>,
    pub kitty_placements: Vec<KittyPlacement>,
    pub kitty_graphics_dirty: bool,
}

impl RenderableContent {
    pub fn new(cursor: CursorState) -> Self {
        Self {
            cursor,
            frame_damage: TerminalDamage::Full,
            ..Self::default()
        }
    }

    pub fn from_cursor_config(config_cursor: &CursorConfig) -> Self {
        Self::new(CursorState::new(config_cursor.shape.into()))
    }

    /// Copy the terminal's visible state into this snapshot, returning whether a snapshot was taken.
    pub fn update_from_terminal<U: EventListener>(
        &mut self,
        terminal: &mut Crosswords<U>,
        force_full_damage: bool,
    ) -> bool {
        terminal.damage_event_in_flight = false;
        if terminal.synchronized_output() {
            self.handle_synchronized_hold(force_full_damage);
            return false;
        }
        let damage = self.compute_frame_damage(terminal, force_full_damage);
        terminal.reset_damage();
        let rotation = terminal.snapshot_visible(
            &damage,
            &mut self.visible_rows,
            &mut self.row_styles,
            &mut self.extras,
        );
        let damage = self.apply_snapshot_rotation(rotation, damage);
        self.term_colors = terminal.colors;
        self.display_offset = terminal.display_offset();
        self.columns = terminal.columns();
        self.screen_lines = terminal.screen_lines();
        self.history_size = terminal.history_size();
        self.lines_evicted = terminal.lines_evicted();
        self.blinking_cursor = terminal.blinking_cursor;
        self.cursor = terminal.cursor();
        self.is_vi_mode = terminal.mode().contains(Mode::VI);
        self.sync_kitty_graphics(terminal);
        self.frame_damage = PendingUpdate::merge_terminal_damages(self.frame_damage, damage);
        true
    }

    fn handle_synchronized_hold(&mut self, force_full_damage: bool) {
        if force_full_damage {
            self.pending_update.set_terminal_damage(TerminalDamage::Full);
        }
        self.pending_update.reset();
        if !matches!(self.frame_damage, TerminalDamage::Scroll(_) | TerminalDamage::Full) {
            self.frame_damage = TerminalDamage::Noop;
        }
        self.kitty_graphics_dirty = false;
    }

    fn compute_frame_damage<U: EventListener>(
        &mut self,
        terminal: &Crosswords<U>,
        force_full_damage: bool,
    ) -> TerminalDamage {
        let ui_damage = self.pending_update.take_terminal_damage();
        self.pending_update.reset();
        let pty_damage = terminal.peek_damage_event();
        let damage = if force_full_damage {
            TerminalDamage::Full
        } else {
            match (ui_damage, pty_damage) {
                (Some(ui), Some(pty)) => PendingUpdate::merge_terminal_damages(ui, pty),
                (Some(d), None) | (None, Some(d)) => d,
                (None, None) => TerminalDamage::Noop,
            }
        };
        match damage {
            TerminalDamage::Scroll(_) if self.paints_over_rows(terminal) => TerminalDamage::Full,
            other => other,
        }
    }

    fn apply_snapshot_rotation(
        &mut self,
        rotation: Option<ScrollDamage>,
        damage: TerminalDamage,
    ) -> TerminalDamage {
        match (rotation, damage) {
            (Some(rotation), _) => {
                self.shaped_cursor = self.shaped_cursor.and_then(|(row, col)| {
                    let r = row as usize;
                    if !(rotation.start..rotation.end).contains(&r) {
                        return Some((row, col));
                    }
                    let moved = r as i64 - rotation.delta as i64;
                    (rotation.start as i64..rotation.end as i64)
                        .contains(&moved)
                        .then_some((moved as u16, col))
                });
                TerminalDamage::Scroll(rotation)
            }
            (None, TerminalDamage::Scroll(_)) => TerminalDamage::Partial,
            (None, other) => other,
        }
    }

    fn sync_kitty_graphics<U: EventListener>(&mut self, terminal: &mut Crosswords<U>) {
        if !terminal.graphics.kitty_graphics_dirty {
            self.kitty_graphics_dirty = false;
            return;
        }
        self.kitty_virtual_placements = terminal.graphics.kitty_virtual_placements.clone();
        self.kitty_images = terminal.graphics.kitty_images.clone();
        let mut placements: Vec<_> = terminal
            .graphics
            .kitty_placements
            .values()
            .filter(|p| terminal.graphics.kitty_images.contains_key(&p.image_id))
            .cloned()
            .collect();
        placements.sort_by_key(|p| (p.z_index, p.image_id, p.placement_id));
        self.kitty_placements = placements;
        self.atlas_placements = terminal.graphics.atlas_placements.clone();
        self.kitty_graphics_dirty = true;
        terminal.graphics.kitty_graphics_dirty = false;
    }

    fn paints_over_rows<U: EventListener>(&self, terminal: &Crosswords<U>) -> bool {
        let lines = terminal.screen_lines() as i32;
        let on_screen = |range: &SelectionRange, offset: usize| {
            let top = -(offset as i32);
            range.start.row.0 < top + lines && range.end.row.0 >= top
        };
        self.selection_range.as_ref().is_some_and(|range| {
            on_screen(range, self.display_offset) || on_screen(range, terminal.display_offset())
        }) || self.hint_labels.is_some()
            || self.highlighted_hint.is_some()
            || self.hint_matches.as_ref().is_some_and(|m| !m.is_empty())
    }

    /// Mark the rows reshaped by a cursor cell change, returning whether any row was marked.
    pub fn mark_cursor_rows(&mut self, cursor: Option<(u16, u16)>) -> bool {
        if cursor == self.shaped_cursor {
            return false;
        }
        let mut marked = false;
        for (row, _) in self.shaped_cursor.into_iter().chain(cursor) {
            if let Some(visible) = self.visible_rows.get_mut(row as usize) {
                visible.set_dirty(true);
                marked = true;
            }
        }
        self.shaped_cursor = cursor;
        marked
    }
}
