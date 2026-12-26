#[macro_use]
mod macros;

mod action;
mod action_parse;
mod ctrl_seq;
mod defaults;
mod key_parse;
pub mod kitty_keyboard;
mod platform;
#[cfg(all(target_os = "macos", not(test)))]
mod platform_macos;
#[cfg(not(any(target_os = "macos", target_os = "windows", test)))]
mod platform_unix;
#[cfg(all(target_os = "windows", not(test)))]
mod platform_windows;

#[cfg(test)]
mod config_tests;
#[cfg(test)]
mod match_tests;
#[cfg(test)]
mod trigger_tests;

pub use action::{Action, FontSizeAction, SearchAction, ViAction};
pub use ctrl_seq::ctrl_seq;
pub use defaults::{default_key_bindings, default_mouse_bindings};

use crate::crosswords::Mode;
use bitflags::bitflags;
use std::fmt::Debug;
use terminal_window::event::MouseButton;
use terminal_window::keyboard::{Key, KeyLocation, ModifiersState, PhysicalKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding<T> {
    pub mods: ModifiersState,
    pub action: Action,
    pub mode: BindingMode,
    pub notmode: BindingMode,
    pub trigger: T,
}

impl<T: Eq> Binding<T> {
    #[inline]
    pub fn is_triggered_by(&self, mode: BindingMode, mods: ModifiersState, input: &T) -> bool {
        self.trigger == *input
            && self.mods == mods
            && mode.contains(self.mode.clone())
            && !mode.intersects(self.notmode.clone())
    }

    #[inline]
    pub fn triggers_match(&self, binding: &Binding<T>) -> bool {
        if self.trigger != binding.trigger || self.mods != binding.mods {
            return false;
        }
        let selfmode = if self.mode.is_empty() {
            BindingMode::all()
        } else {
            self.mode.clone()
        };
        let bindingmode = if binding.mode.is_empty() {
            BindingMode::all()
        } else {
            binding.mode.clone()
        };
        if !selfmode.intersects(bindingmode) {
            return false;
        }
        !(self.mode.intersects(binding.notmode.clone())
            || binding.mode.intersects(self.notmode.clone()))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum BindingKey {
    #[allow(dead_code)]
    Scancode(PhysicalKey),
    Keycode {
        key: Key,
        location: KeyLocation,
    },
}

pub type KeyBinding = Binding<BindingKey>;
pub type KeyBindings = Vec<KeyBinding>;
pub type MouseBinding = Binding<MouseButton>;

bitflags! {
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct BindingMode: u8 {
        const APP_CURSOR          = 0b0000_0001;
        const APP_KEYPAD          = 0b0000_0010;
        const ALT_SCREEN          = 0b0000_0100;
        const VI                  = 0b0000_1000;
        const SEARCH              = 0b0001_0000;
        const DISAMBIGUATE_KEYS   = 0b0010_0000;
        const ALL_KEYS_AS_ESC     = 0b0100_0000;
    }
}

impl BindingMode {
    pub fn new(mode: &Mode, search: bool) -> BindingMode {
        let mut binding_mode = BindingMode::empty();
        binding_mode.set(BindingMode::APP_CURSOR, mode.contains(Mode::APP_CURSOR));
        binding_mode.set(BindingMode::APP_KEYPAD, mode.contains(Mode::APP_KEYPAD));
        binding_mode.set(BindingMode::ALT_SCREEN, mode.contains(Mode::ALT_SCREEN));
        binding_mode.set(BindingMode::SEARCH, search);
        binding_mode.set(
            BindingMode::DISAMBIGUATE_KEYS,
            mode.contains(Mode::DISAMBIGUATE_ESC_CODES),
        );
        binding_mode.set(
            BindingMode::ALL_KEYS_AS_ESC,
            mode.contains(Mode::REPORT_ALL_KEYS_AS_ESC),
        );
        binding_mode.set(BindingMode::VI, mode.contains(Mode::VI));
        binding_mode
    }
}
