use super::ContextManager;
use crate::event::RioEvent;
use crate::layout::PanelImages;
use std::time::Instant;
use terminal_backend::event::EventListener;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[inline]
    pub fn minimize(&mut self) {
        self.event_proxy.send_event(RioEvent::Minimize(true), self.window_id);
    }

    #[inline]
    pub fn hide(&mut self) {
        self.event_proxy.send_event(RioEvent::Hide, self.window_id);
    }

    #[inline]
    pub fn quit(&mut self) {
        self.event_proxy.send_event(RioEvent::Quit, self.window_id);
    }

    #[cfg(target_os = "macos")]
    #[inline]
    pub fn hide_other_apps(&mut self) {
        self.event_proxy
            .send_event(RioEvent::HideOtherApplications, self.window_id);
    }

    #[inline]
    pub fn switch_to_settings(&mut self) {
        self.event_proxy
            .send_event(RioEvent::CreateConfigEditor, self.window_id);
    }

    #[inline]
    pub fn set_last_typing(&mut self) {
        self.current_mut().renderable_content.last_typing = Some(Instant::now());
    }

    #[inline]
    pub fn keep_only_active_context_visible(&self, sugarloaf: &mut impl PanelImages) {
        for (idx, context) in self.contexts.iter().enumerate() {
            context.set_all_rich_text_visibility(sugarloaf, idx == self.current_index);
        }
    }

    #[inline]
    pub fn switch_context_visibility(
        &self,
        sugarloaf: &mut impl PanelImages,
        old_index: usize,
        new_index: usize,
    ) {
        if let Some(old_context) = self.contexts.get(old_index) {
            old_context.set_all_rich_text_visibility(sugarloaf, false);
        }
        if let Some(new_context) = self.contexts.get(new_index) {
            new_context.set_all_rich_text_visibility(sugarloaf, true);
        }
    }
}
