mod held;
mod layout;
mod render;
mod text;
#[cfg(test)]
mod tests;

use held::Held;
use terminal_backend::paste;
use terminal_backend::sugarloaf::Sugarloaf;

pub struct ConfirmPaste {
    protection: bool,
    bracketed_safe: bool,
    pending: Option<Held>,
}

impl ConfirmPaste {
    pub fn new(protection: bool, bracketed_safe: bool) -> Self {
        Self {
            protection,
            bracketed_safe,
            pending: None,
        }
    }

    pub fn needs_confirmation(&self, text: &str, bracketed: bool) -> bool {
        if !self.protection {
            return false;
        }
        if bracketed && self.bracketed_safe {
            !paste::is_safe_with(text, true)
        } else {
            !paste::is_safe(text)
        }
    }

    pub fn hold(&mut self, text: String, bracketed: bool) {
        self.pending = Some(Held::new(text, bracketed));
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.pending.is_some()
    }

    pub fn take(&mut self) -> Option<String> {
        self.pending.take().map(|held| held.text)
    }

    pub fn cancel(&mut self) {
        self.pending = None;
    }

    pub fn render(&self, sugarloaf: &mut Sugarloaf, dimensions: (f32, f32, f32)) {
        if let Some(held) = &self.pending {
            render::render_held(held, sugarloaf, dimensions);
        }
    }
}
