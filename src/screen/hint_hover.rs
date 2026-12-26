use crate::crosswords::grid::Dimensions;
use crate::crosswords::pos::Pos;
use terminal_backend::event::{EventProxy, TerminalDamage};
use terminal_backend::selection::SelectionRange;

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn update_highlighted_hints(&mut self) -> bool {
        let should_highlight = self
            .hints_config
            .iter()
            .any(|cfg| cfg.mouse.enabled && self.modifiers_match(&cfg.mouse.mods));
        let had_highlight = self.has_highlighted_hint();
        if !should_highlight {
            return self.clear_highlighted_hint();
        }
        let mods = self.modifiers.state();
        let viewport_point = self.mouse_position(0);
        if !had_highlight && self.last_hint_probe == Some((viewport_point, mods)) {
            return false;
        }
        let highlighted_hint = {
            let terminal = self.context_manager.current().terminal.lock();
            let point = Pos::new(
                viewport_point.row - terminal.display_offset(),
                viewport_point.col,
            );
            self.find_hint_at_point(&terminal, point)
        };
        self.last_hint_probe = Some((viewport_point, mods));
        self.apply_highlighted_hint(highlighted_hint, had_highlight)
    }

    fn apply_highlighted_hint(
        &mut self,
        highlighted_hint: Option<crate::hints::HintMatch>,
        had_highlight: bool,
    ) -> bool {
        let current = self.context_manager.current_mut();
        let old_hint = &current.renderable_content.highlighted_hint;
        let same = match (old_hint, &highlighted_hint) {
            (Some(a), Some(b)) => a.start == b.start && a.end == b.end && a.text == b.text,
            (None, None) => true,
            _ => false,
        };
        if same {
            return false;
        }
        {
            let mut terminal = current.terminal.lock();
            for h in old_hint.iter().chain(highlighted_hint.iter()) {
                terminal.damage_range_rows(&SelectionRange::new(h.start, h.end, false));
            }
        }
        let changed = highlighted_hint.is_some() || had_highlight;
        if changed {
            current
                .renderable_content
                .pending_update
                .set_terminal_damage(TerminalDamage::Partial);
        }
        current.renderable_content.highlighted_hint = highlighted_hint;
        changed
    }

    pub fn clear_highlighted_hint(&mut self) -> bool {
        self.last_hint_probe = None;
        let current = self.context_manager.current_mut();
        let had_highlight = current.renderable_content.highlighted_hint.is_some();
        if let Some(old) = &current.renderable_content.highlighted_hint {
            current
                .terminal
                .lock()
                .damage_range_rows(&SelectionRange::new(old.start, old.end, false));
            current
                .renderable_content
                .pending_update
                .set_terminal_damage(TerminalDamage::Partial);
        }
        current.renderable_content.highlighted_hint = None;
        had_highlight
    }

    fn modifiers_match(&self, required_mods: &[String]) -> bool {
        let current_mods = self.modifiers.state();
        required_mods.iter().all(|m| match m.as_str() {
            "Shift" => current_mods.shift_key(),
            "Control" | "Ctrl" => current_mods.control_key(),
            "Alt" => current_mods.alt_key(),
            "Super" | "Cmd" | "Command" => current_mods.super_key(),
            _ => false,
        })
    }

    fn find_hint_at_point(
        &self,
        terminal: &terminal_backend::crosswords::Crosswords<EventProxy>,
        point: Pos,
    ) -> Option<crate::hints::HintMatch> {
        let mut logical_line: Option<Option<crate::hints::LogicalLine>> = None;
        for cfg in self
            .hints_config
            .iter()
            .filter(|c| c.mouse.enabled && self.modifiers_match(&c.mouse.mods))
        {
            let hyperlink = cfg
                .hyperlinks
                .then(|| self.find_hyperlink_at_point(terminal, point))
                .flatten();
            if let Some(m) = hyperlink.or_else(|| {
                self.match_hint_regex(terminal, point, cfg, &mut logical_line)
            }) {
                return Some(m);
            }
        }
        None
    }

    fn match_hint_regex(
        &self,
        terminal: &terminal_backend::crosswords::Crosswords<EventProxy>,
        point: Pos,
        cfg: &std::rc::Rc<terminal_backend::config::hints::Hint>,
        logical_line: &mut Option<Option<crate::hints::LogicalLine>>,
    ) -> Option<crate::hints::HintMatch> {
        let regex = self.compiled_hint_regex(cfg.regex.as_deref()?)?;
        let line = logical_line
            .get_or_insert_with(|| crate::hints::LogicalLine::extract(terminal, point))
            .as_ref()?;
        let m = line.match_at(terminal, point, &regex, cfg.post_processing)?;
        Some(crate::hints::HintMatch {
            text: m.text,
            start: m.start,
            end: m.end,
            hint: cfg.clone(),
        })
    }

    fn find_hyperlink_at_point(
        &self,
        terminal: &terminal_backend::crosswords::Crosswords<EventProxy>,
        point: Pos,
    ) -> Option<crate::hints::HintMatch> {
        use terminal_backend::config::hints::{Hint, HintAction, HintInternalAction, HintMouse};
        let grid = &terminal.grid;
        if point.row >= grid.total_lines() as i32 || point.col.0 >= grid.columns() {
            return None;
        }
        let hyperlink = terminal.cell_hyperlink(point.row, point.col)?;
        let (mut start_col, mut end_col) = (point.col, point.col);
        while start_col > terminal_backend::crosswords::pos::Column(0)
            && terminal.cell_hyperlink(point.row, start_col - 1).as_ref() == Some(&hyperlink)
        {
            start_col -= 1;
        }
        while end_col < grid.columns() - 1
            && terminal.cell_hyperlink(point.row, end_col + 1).as_ref() == Some(&hyperlink)
        {
            end_col += 1;
        }
        let action = HintAction::Action { action: HintInternalAction::Open };
        let hint = Hint {
            regex: None, hyperlinks: true, post_processing: false, persist: false,
            action, mouse: HintMouse::default(), binding: None,
        };
        Some(crate::hints::HintMatch {
            text: hyperlink.uri().to_string(),
            start: Pos::new(point.row, start_col),
            end: Pos::new(point.row, end_col),
            hint: std::rc::Rc::new(hint),
        })
    }

    fn compiled_hint_regex(&self, pattern: &str) -> Option<std::rc::Rc<onig::Regex>> {
        if let Some(regex) = self.hint_regex_cache.borrow().get(pattern) {
            return Some(regex.clone());
        }
        let regex = std::rc::Rc::new(onig::Regex::new(pattern).ok()?);
        self.hint_regex_cache
            .borrow_mut()
            .insert(pattern.to_string(), regex.clone());
        Some(regex)
    }
}
