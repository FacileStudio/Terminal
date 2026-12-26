use crate::event::RioEvent;
use crate::renderer::utils::update_colors_based_on_theme;
use crate::router::Route;
use terminal_window::event_loop::ActiveEventLoop;

use super::{title_tracks_size, Application};

fn reply_glyph_query(route: &mut Route, route_id: usize, cp: u32) {
    use terminal_backend::ansi::glyph_protocol::{format_query_response, QueryStatus};

    let library = route.window.screen.sugarloaf.font_library();
    let in_glossary = library
        .glyph_registry_for(route_id)
        .is_some_and(|r| r.contains(cp));
    let status = QueryStatus::new(in_glossary, library.covers_codepoint(cp));
    let resp = format_query_response(cp, status);
    if let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) {
        item.context_mut().messenger.send_reply(resp.into_bytes());
    }
}

fn reply_grapheme_query(route: &mut Route, route_id: usize, cps: &[char], one_cell: bool) {
    use terminal_backend::ansi::glyph_protocol::{
        format_grapheme_query_response, QueryStatus,
    };

    let status = if one_cell {
        let screen = &mut route.window.screen;
        let library = screen.sugarloaf.font_library().clone();
        screen
            .grid_rasterizer
            .grapheme_query_status(cps, &library, route_id)
    } else {
        QueryStatus::Free
    };
    let resp = format_grapheme_query_response(cps, status);
    if let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) {
        item.context_mut().messenger.send_reply(resp.into_bytes());
    }
}

impl Application<'_> {
    pub(super) fn handle_update_config(&mut self, event_loop: &ActiveEventLoop) {
        let mut config = match terminal_backend::config::Config::try_load() {
            Ok(config) => config,
            Err(error) => {
                log::warn!("failed to reload config, keeping active config: {error:?}");
                self.report_config_error(&error);
                return;
            }
        };
        self.overrides.apply(&mut config);
        let has_font_updates = self.config.fonts != config.fonts;
        let has_binding_updates = self.config.bindings != config.bindings;
        let font_errors = has_font_updates.then(|| {
            let (lib, err) =
                terminal_backend::sugarloaf::font::FontLibrary::new(config.fonts.clone());
            *self.router.font_library = lib;
            err
        }).flatten();
        self.config = config;
        self.title_tracks_size = title_tracks_size(&self.config);
        if has_binding_updates {
            self.setup_quake_hotkey();
        }
        let theme = self.config.force_theme.map(|t| t.to_window_theme())
            .or_else(|| event_loop.system_theme());
        update_colors_based_on_theme(&mut self.config, theme);
        self.apply_config_to_routes(has_font_updates, font_errors.as_ref());
        self.router.update_titles();
    }

    fn report_config_error(&mut self, error: &terminal_backend::config::ConfigError) {
        let err = error.to_owned().into();
        for route in self.router.routes.values_mut() {
            route.report_error(&err);
            route.request_redraw();
        }
    }

    fn apply_config_to_routes(
        &mut self,
        has_font_updates: bool,
        font_errors: Option<&terminal_backend::sugarloaf::SugarloafErrors>,
    ) {
        for route in self.router.routes.values_mut() {
            if let Some(err) = font_errors {
                route
                    .window
                    .screen
                    .context_manager
                    .report_error_fonts_not_found(err.fonts_not_found.clone());
            }
            route.update_config(&self.config, &self.router.font_library, has_font_updates);
            if !self.config.bell.tab_indicator {
                route.window.screen.context_manager.clear_all_bells();
            }
            route.window.configure_window(&self.config);
            route.clear_errors();
            route.request_redraw();
        }
    }

    pub(super) fn toggle_appearance_theme(
        &mut self,
        window_id: terminal_backend::event::WindowId,
    ) {
        use terminal_backend::config::theme::AppearanceTheme;

        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let current = self
            .config
            .force_theme
            .or_else(|| {
                route
                    .window
                    .winit_window
                    .theme()
                    .map(AppearanceTheme::from_window_theme)
            })
            .unwrap_or(AppearanceTheme::Dark);
        let toggled = current.toggled();
        self.config.force_theme = Some(toggled);
        update_colors_based_on_theme(&mut self.config, Some(toggled.to_window_theme()));
        route
            .window
            .screen
            .update_config(&self.config, &self.router.font_library, false);
        route.window.configure_window(&self.config);
    }

    pub(super) fn handle_glyph_protocol_event(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: RioEvent,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        match event {
            RioEvent::GlyphProtocolInstalled { route_id, registry } => {
                route
                    .window
                    .screen
                    .sugarloaf
                    .font_library()
                    .install_glyph_registry(route_id, registry);
            }
            RioEvent::GlyphProtocolQuery { route_id, cp } => {
                reply_glyph_query(route, route_id, cp);
            }
            RioEvent::GlyphProtocolGraphemeQuery {
                route_id,
                cps,
                one_cell,
            } => {
                reply_grapheme_query(route, route_id, &cps, one_cell);
            }
            _ => {}
        }
    }
}
