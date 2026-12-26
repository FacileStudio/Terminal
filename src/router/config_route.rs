use crate::event::EventProxy;
use crate::router::route::Route;
use crate::router::route_window::{RouteWindow, TargetWindowSpec};
use crate::router::routes::{assistant::Assistant, RoutePath};
use crate::router::Router;
use terminal_backend::config::{Config as RioConfig, Shell};
use terminal_backend::event::WindowId;
use terminal_window::event_loop::ActiveEventLoop;

fn config_editor_shell(config: &RioConfig) -> RioConfig {
    let editor = config.editor.clone();
    let mut args = editor.args;
    args.push(
        terminal_backend::config::config_file_path()
            .display()
            .to_string(),
    );
    RioConfig {
        shell: Shell {
            program: editor.program,
            args,
        },
        ..config.clone()
    }
}

impl Router<'_> {
    pub fn open_config_window(
        &mut self,
        event_loop: &ActiveEventLoop,
        event_proxy: EventProxy,
        config: &RioConfig,
    ) {
        if let Some(route_id) = self.config_route {
            if let Some(route) = self.routes.get(&route_id) {
                route.window.winit_window.focus_window();
                return;
            }
        }

        let new_config = config_editor_shell(config);
        let window = RouteWindow::from_target(TargetWindowSpec {
            event_loop,
            event_proxy,
            config: &new_config,
            font_library: &self.font_library,
            window_name: "Terminal Settings",
            tab_id: None,
            open_url: None,
            app_id: None,
            quake: false,
        });
        let id: WindowId = window.winit_window.id().into();
        let route = Route::new(Assistant::new(), RoutePath::Terminal, window);
        self.routes.insert(id, route);
        self.config_route = Some(id);
    }

    pub fn open_config_split(&mut self, config: &RioConfig) {
        let new_config = config_editor_shell(config);
        let Some(window_id) = self.get_focused_route() else {
            return;
        };
        let Some(route) = self.routes.get_mut(&window_id) else {
            return;
        };
        route.window.screen.split_right_with_config(new_config);
    }
}
