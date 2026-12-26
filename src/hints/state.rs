use super::label::LabelGenerator;
use super::scan::{find_hyperlink_matches, find_regex_matches};
use std::rc::Rc;
use terminal_backend::config::hints::Hint;
use terminal_backend::crosswords::pos::Pos;
use terminal_backend::crosswords::Crosswords;
use terminal_backend::event::EventListener;

/// State for hint selection mode.
pub struct HintState {
    pub(super) active_hint: Option<Rc<Hint>>,
    pub(super) matches: Vec<HintMatch>,
    pub(super) labels: Vec<Vec<char>>,
    pub(super) keys: Vec<char>,
    alphabet: String,
}

/// A match found by a hint.
#[derive(Debug, Clone)]
pub struct HintMatch {
    pub text: String,
    pub start: Pos,
    pub end: Pos,
    pub hint: Rc<Hint>,
}

impl HintState {
    pub fn new(alphabet: String) -> Self {
        Self {
            active_hint: None,
            matches: Vec::new(),
            labels: Vec::new(),
            keys: Vec::new(),
            alphabet,
        }
    }

    /// Check if hint mode is active.
    pub fn is_active(&self) -> bool {
        self.active_hint.is_some()
    }

    /// Start hint mode with the given hint configuration.
    pub fn start(&mut self, hint: Rc<Hint>) {
        self.active_hint = Some(hint);
        self.keys.clear();
    }

    /// Stop hint mode.
    pub fn stop(&mut self) {
        self.active_hint = None;
        self.matches.clear();
        self.labels.clear();
        self.keys.clear();
    }

    /// Update visible matches for the current hint.
    pub fn update_matches<T: EventListener>(&mut self, term: &Crosswords<T>) {
        self.matches.clear();

        let Some(hint) = self.active_hint.clone() else {
            return;
        };

        if let Some(regex_pattern) = &hint.regex {
            if let Ok(regex) = onig::Regex::new(regex_pattern) {
                find_regex_matches(term, &regex, hint.clone(), &mut self.matches);
            }
        }

        if hint.hyperlinks {
            find_hyperlink_matches(term, hint, &mut self.matches);
        }

        if self.matches.is_empty() {
            self.stop();
            return;
        }

        self.matches.sort_by_key(|m| (m.start.row, m.start.col));
        self.matches.dedup_by_key(|m| m.start);

        self.labels.clear();
        let mut generator = LabelGenerator::new(&self.alphabet);
        for _ in 0..self.matches.len() {
            self.labels.push(generator.next());
        }
    }

    /// Handle keyboard input during hint selection.
    pub fn keyboard_input<T: EventListener>(
        &mut self,
        term: &Crosswords<T>,
        c: char,
    ) -> Option<HintMatch> {
        match c {
            '\x08' | '\x1f' => {
                self.keys.pop();
                self.update_matches(term);
                return None;
            }
            '\x1b' | '\x03' => {
                self.stop();
                return None;
            }
            _ => (),
        }

        let persist = self.active_hint.as_ref()?.persist;
        let visible_labels = self.visible_labels();
        let (index, remaining) = visible_labels
            .iter()
            .rev()
            .find(|(_, rem)| !rem.is_empty() && rem[0] == c)?;

        if remaining.len() == 1 {
            let hint_match = self.matches.get(*index)?.clone();
            if persist {
                self.keys.clear();
            } else {
                self.stop();
            }
            Some(hint_match)
        } else {
            self.keys.push(c);
            None
        }
    }

    /// Get current matches.
    pub fn matches(&self) -> &[HintMatch] {
        &self.matches
    }

    /// Get visible labels filtered by current input.
    pub fn visible_labels(&self) -> Vec<(usize, Vec<char>)> {
        let keys_len = self.keys.len();
        self.labels
            .iter()
            .enumerate()
            .filter_map(|(i, label)| {
                if label.len() >= keys_len && label[..keys_len] == self.keys[..] {
                    Some((i, label[keys_len..].to_vec()))
                } else {
                    None
                }
            })
            .collect()
    }
}
