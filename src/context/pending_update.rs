use terminal_backend::event::TerminalDamage;

#[derive(Debug, Default)]
pub struct PendingUpdate {
    dirty: bool,
    terminal_damage: Option<TerminalDamage>,
}

impl PendingUpdate {
    #[inline]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn set_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn set_terminal_damage(&mut self, damage: TerminalDamage) {
        self.dirty = true;
        self.terminal_damage = Some(match self.terminal_damage.take() {
            None => damage,
            Some(existing) => Self::merge_terminal_damages(existing, damage),
        });
    }

    #[cfg(test)]
    pub fn has_terminal_damage(&self) -> bool {
        self.terminal_damage.is_some()
    }

    pub fn take_terminal_damage(&mut self) -> Option<TerminalDamage> {
        self.terminal_damage.take()
    }

    pub fn reset(&mut self) {
        self.dirty = false;
    }

    pub fn merge_terminal_damages(
        existing: TerminalDamage,
        new: TerminalDamage,
    ) -> TerminalDamage {
        use TerminalDamage::*;
        match (existing, new) {
            (Full, _) | (_, Full) | (Scroll(_), Scroll(_)) => Full,
            (Scroll(scroll), _) | (_, Scroll(scroll)) => Scroll(scroll),
            (Partial, _) | (_, Partial) => Partial,
            (CursorOnly, _) | (_, CursorOnly) => CursorOnly,
            (Noop, Noop) => Noop,
        }
    }
}
