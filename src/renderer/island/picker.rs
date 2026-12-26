use super::layout::{tab_strip_layout, TabStripLayout, ISLAND_HEIGHT};
use super::picker_render::{hit_picker_swatch, PICKER_HEIGHT};
use super::Island;
use crate::context::ContextManager;
use std::time::Instant;
use terminal_backend::event::EventProxy;
use terminal_window::event::{ElementState, KeyEvent};
use terminal_window::keyboard::{Key, NamedKey};

impl Island {
    pub fn toggle_color_picker(
        &mut self,
        tab_index: usize,
        current_title: &str,
        context_manager: &mut ContextManager<EventProxy>,
    ) {
        if self.color_picker_tab == Some(tab_index) {
            self.apply_rename(context_manager);
            self.color_picker_tab = None;
        } else {
            self.color_picker_tab = Some(tab_index);
            self.rename_input = context_manager
                .custom_title(tab_index)
                .map(str::to_string)
                .unwrap_or_else(|| current_title.to_string());
            self.rename_caret_time = Instant::now();
        }
    }

    pub fn close_color_picker(&mut self, context_manager: &mut ContextManager<EventProxy>) {
        if self.color_picker_tab.is_some() {
            self.apply_rename(context_manager);
        }
        self.color_picker_tab = None;
    }

    pub fn dismiss_color_picker(&mut self) {
        self.color_picker_tab = None;
    }

    pub(crate) fn apply_rename(&mut self, context_manager: &mut ContextManager<EventProxy>) {
        if let Some(tab) = self.color_picker_tab {
            let trimmed = self.rename_input.trim().to_string();
            let title = (!trimmed.is_empty()).then_some(trimmed);
            context_manager.set_custom_title(tab, title);
        }
    }

    pub fn handle_rename_input(
        &mut self,
        key_event: &KeyEvent,
        context_manager: &mut ContextManager<EventProxy>,
    ) {
        if key_event.state != ElementState::Pressed {
            return;
        }
        match &key_event.logical_key {
            Key::Named(NamedKey::Escape) => self.color_picker_tab = None,
            Key::Named(NamedKey::Enter) => {
                self.apply_rename(context_manager);
                self.color_picker_tab = None;
            }
            Key::Named(NamedKey::Backspace) => {
                self.rename_input.pop();
                self.rename_caret_time = Instant::now();
            }
            _ => {
                if let Some(text) = key_event.text.as_ref() {
                    self.append_rename_text(text.as_str());
                }
            }
        }
    }

    pub fn append_rename_text(&mut self, text: &str) -> bool {
        if self.color_picker_tab.is_none() || !crate::renderer::is_printable_text(text) {
            return false;
        }
        self.rename_input.push_str(text);
        self.rename_caret_time = Instant::now();
        true
    }

    pub fn is_color_picker_open(&self) -> bool {
        self.color_picker_tab.is_some()
    }

    pub fn handle_color_picker_click(
        &mut self,
        mouse: (f32, f32),
        strip: (f32, f32, usize),
        context_manager: &mut ContextManager<EventProxy>,
    ) -> bool {
        let Some(picker_tab) = self.color_picker_tab else {
            return false;
        };
        let (scale_factor, window_width, num_tabs) = strip;
        let mx = mouse.0 / scale_factor;
        let my = mouse.1 / scale_factor;
        let TabStripLayout { left_margin, tab_width, .. } =
            tab_strip_layout(window_width, scale_factor, num_tabs, self.max_tab_width);
        let tab_x = left_margin + picker_tab as f32 * tab_width;

        if my < ISLAND_HEIGHT || my > ISLAND_HEIGHT + PICKER_HEIGHT {
            self.apply_rename(context_manager);
            self.color_picker_tab = None;
            return false;
        }

        if let Some(color_opt) = hit_picker_swatch((mx, my), tab_x, tab_width) {
            context_manager.set_custom_color(picker_tab, color_opt);
            self.apply_rename(context_manager);
            self.color_picker_tab = None;
        }
        true
    }
}
