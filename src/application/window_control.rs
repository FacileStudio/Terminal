use crate::event::RioEvent;
use terminal_window::event_loop::ActiveEventLoop;
#[cfg(target_os = "macos")]
use terminal_window::platform::macos::{ActiveEventLoopExtMacOS, WindowExtMacOS};
use terminal_window::window::Fullscreen;

use super::Application;

impl Application<'_> {
    pub(super) fn try_handle_window_control_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
        event: &RioEvent,
    ) -> bool {
        match event {
            RioEvent::CreateWindow => self.router.create_window(
                event_loop,
                self.event_proxy.clone(),
                &self.config,
                crate::router::WindowCreateOptions {
                    app_id: self.app_id.as_deref(),
                    ..Default::default()
                },
            ),
            RioEvent::ToggleQuake => self.toggle_quake_window(event_loop),
            RioEvent::CreateConfigEditor => self.open_config_editor(event_loop),
            RioEvent::Minimize(set_minimize) => {
                if let Some(route) = self.router.routes.get_mut(&window_id) {
                    route.window.winit_window.set_minimized(*set_minimize);
                }
            }
            RioEvent::ToggleFullScreen => self.toggle_fullscreen(window_id),
            RioEvent::ToggleAppearanceTheme => self.toggle_appearance_theme(window_id),
            RioEvent::Exit | RioEvent::Quit => {
                self.handle_exit_event(event_loop, window_id)
            }
            _ => return false,
        }
        true
    }

    fn open_config_editor(&mut self, event_loop: &ActiveEventLoop) {
        if self.config.navigation.open_config_with_split {
            self.router.open_config_split(&self.config);
        } else {
            self.router.open_config_window(
                event_loop,
                self.event_proxy.clone(),
                &self.config,
            );
        }
    }

    fn toggle_fullscreen(&mut self, window_id: terminal_backend::event::WindowId) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let next = match route.window.winit_window.fullscreen() {
            None => Some(Fullscreen::Borderless(None)),
            Some(_) => None,
        };
        route.window.winit_window.set_fullscreen(next);
    }

    fn handle_exit_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if self.config.confirm_before_quit {
            route.confirm_quit();
        } else {
            event_loop.exit();
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn try_handle_macos_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
        event: &RioEvent,
    ) -> bool {
        match event {
            RioEvent::CreateNativeTab(dir) => {
                self.create_native_tab(event_loop, window_id, dir.clone());
            }
            RioEvent::CloseWindow => {
                self.router.routes.remove(&window_id);
                if self.router.routes.is_empty() && !self.config.confirm_before_quit {
                    event_loop.exit();
                }
            }
            RioEvent::Hide => event_loop.hide_application(),
            RioEvent::HideOtherApplications => event_loop.hide_other_applications(),
            other => return self.try_handle_macos_tab_select(window_id, other),
        }
        true
    }

    #[cfg(target_os = "macos")]
    fn create_native_tab(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
        working_dir_overwrite: Option<String>,
    ) {
        let Some(route) = self.router.routes.get(&window_id) else {
            return;
        };
        let mut config = self.config.clone();
        if working_dir_overwrite.is_some() {
            config.working_dir = working_dir_overwrite;
        }
        self.router.create_native_tab(
            event_loop,
            self.event_proxy.clone(),
            &config,
            crate::router::WindowCreateOptions {
                tab_id: Some(&route.window.winit_window.tabbing_identifier()),
                ..Default::default()
            },
        );
    }

    #[cfg(target_os = "macos")]
    fn try_handle_macos_tab_select(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: &RioEvent,
    ) -> bool {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return false;
        };
        let win = &route.window.winit_window;
        match event {
            RioEvent::SelectNativeTabByIndex(i) => win.select_tab_at_index(*i),
            RioEvent::SelectNativeTabLast => win.select_tab_at_index(win.num_tabs() - 1),
            RioEvent::SelectNativeTabNext => win.select_next_tab(),
            RioEvent::SelectNativeTabPrev => win.select_previous_tab(),
            _ => return false,
        }
        true
    }
}
