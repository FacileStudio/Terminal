use crate::context::renderable::HintLabel;
use terminal_backend::clipboard::{Clipboard, ClipboardType};
use terminal_backend::config::hints::{HintAction, HintCommand, HintInternalAction};
use terminal_backend::event::TerminalDamage;

use super::Screen;

impl Screen<'_> {
    pub(super) fn stop_hint_mode_if_active(&mut self) {
        if self.hint_state.is_active() {
            self.hint_state.stop();
            self.update_hint_state();
        }
    }

    pub fn start_hint_mode(
        &mut self,
        hint: std::rc::Rc<terminal_backend::config::hints::Hint>,
    ) {
        self.hint_state.start(hint);
        let terminal = self.context_manager.current().terminal.lock();
        self.hint_state.update_matches(&*terminal);
        drop(terminal);
        self.update_hint_state();
        self.mark_dirty();
    }

    fn hint_open_target(&self, hint_match: &crate::hints::HintMatch) -> String {
        let cwd = self
            .context_manager
            .current()
            .terminal
            .lock()
            .current_directory
            .clone();
        match crate::hints::resolve_path_for_opening(&hint_match.text, cwd.as_deref()) {
            Some(resolved) => resolved.to_string_lossy().into_owned(),
            None => hint_match.text.clone(),
        }
    }

    pub(super) fn execute_hint_action(
        &mut self,
        hint_match: &crate::hints::HintMatch,
        clipboard: &mut Clipboard,
    ) {
        match &hint_match.hint.action {
            HintAction::Action { action } => {
                self.execute_hint_internal_action(action, hint_match, clipboard);
            }
            HintAction::Command { command } => {
                let arg_text = self.hint_open_target(hint_match);
                match command {
                    HintCommand::Simple(program) => self.exec(program, [&arg_text]),
                    HintCommand::WithArgs { program, args } => {
                        let mut all_args = args.clone();
                        all_args.push(arg_text);
                        self.exec(program, &all_args);
                    }
                }
            }
        }
    }

    fn execute_hint_internal_action(
        &mut self,
        action: &HintInternalAction,
        hint_match: &crate::hints::HintMatch,
        clipboard: &mut Clipboard,
    ) {
        match action {
            HintInternalAction::Copy => clipboard.set(ClipboardType::Clipboard, hint_match.text.clone()),
            HintInternalAction::Paste => self.paste(hint_match.text.clone(), true),
            HintInternalAction::Select => {
                let sel = terminal_backend::selection::SelectionRange::new(
                    hint_match.start, hint_match.end, false,
                );
                self.context_manager.current_mut().set_selection(Some(sel));
                self.mark_dirty();
            }
            HintInternalAction::MoveViModeCursor => {
                self.context_manager.current().terminal.lock().vi_mode_cursor.pos = hint_match.start;
                self.mark_dirty();
            }
            HintInternalAction::Open => {
                let cwd = self.context_manager.current().terminal.lock().current_directory.clone();
                if !crate::editor_open::try_open_hint_in_editor(&hint_match.text, cwd.as_deref()) {
                    let target = self.hint_open_target(hint_match);
                    self.open_with_default_handler(&target);
                }
            }
        }
    }

    pub fn update_hint_state(&mut self) {
        if self.hint_state.is_active() {
            self.update_hint_labels();
            let matches = self
                .hint_state
                .matches()
                .iter()
                .map(|m| m.start..=m.end)
                .collect();
            self.context_manager
                .current_mut()
                .renderable_content
                .hint_matches = Some(matches);
            self.mark_hint_dirty_lines();
        } else if !self.search_active() {
            let current = self.context_manager.current_mut();
            current.renderable_content.hint_matches = None;
            current.renderable_content.hint_labels = None;
            current
                .renderable_content
                .pending_update
                .set_terminal_damage(TerminalDamage::Full);
        }
    }

    fn mark_hint_dirty_lines(&mut self) {
        let current = self.context_manager.current_mut();
        let hint_labels = current.renderable_content.hint_labels.clone();
        let hint_matches = current.renderable_content.hint_matches.clone();
        let mut terminal = current.terminal.lock();
        let offset = terminal.display_offset() as i32;
        let screen_lines = terminal.screen_lines();

        let is_visible = |line: i32| {
            let row = line + offset;
            row >= 0 && (row as usize) < screen_lines
        };
        let label_lines = hint_labels.iter().flatten().map(|l| l.position.row.0);
        let match_lines = hint_matches
            .iter()
            .flatten()
            .flat_map(|m| m.start().row.0..=m.end().row.0);
        let mut any = false;
        for line in label_lines.chain(match_lines).filter(|&l| is_visible(l)) {
            terminal.grid.header_mut(terminal_backend::crosswords::pos::Line(line)).set_dirty(true);
            any = true;
        }
        drop(terminal);
        let dmg = if any { TerminalDamage::Partial } else { TerminalDamage::Full };
        current.renderable_content.pending_update.set_terminal_damage(dmg);
    }

    fn update_hint_labels(&mut self) {
        let hint_labels = self.hint_state.is_active().then(|| {
            let matches = self.hint_state.matches();
            self.hint_state
                .visible_labels()
                .into_iter()
                .filter_map(|(idx, rem)| matches.get(idx).map(|m| (m, rem)))
                .flat_map(|(m, rem)| {
                    rem.into_iter().enumerate().map(move |(i, label)| HintLabel {
                        position: terminal_backend::crosswords::pos::Pos::new(
                            m.start.row,
                            m.start.col + i,
                        ),
                        label,
                        is_first: i == 0,
                    })
                })
                .collect()
        });
        self.context_manager.current_mut().renderable_content.hint_labels = hint_labels;
    }
}
