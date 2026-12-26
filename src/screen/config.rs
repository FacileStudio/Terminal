use crate::bindings::FontSizeAction;
use crate::context::renderable::RenderableContent;
use crate::renderer::{utils::padding_top_from_config, Renderer};
use terminal_backend::config::layout::Margin;

use super::init::apply_background_and_warnings;
use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn update_config(
        &mut self,
        config: &terminal_backend::config::Config,
        font_library: &terminal_backend::sugarloaf::font::FontLibrary,
        should_update_font_library: bool,
    ) {
        if should_update_font_library {
            self.sugarloaf.update_font(font_library);
            self.grid_rasterizer.clear_font_caches();
            for grid in self.grids.values_mut() {
                grid.clear_atlas();
            }
        }
        let s = self.sugarloaf.style_mut();
        s.font_size = config.fonts.size;
        s.line_height = config.line_height;
        #[cfg(wgpu_backend)]
        self.sugarloaf.update_filters(config.renderer.filters.as_slice());

        self.bindings = crate::bindings::default_key_bindings(config);
        self.rebuild_renderer(config);
        self.apply_config_to_grids(config);
        self.mouse
            .set_multiplier_and_divider(config.scroll.multiplier, config.scroll.divider);
        self.context_manager.config.keyboard = config.keyboard.clone();
        self.context_manager.config.cursor_shape = config.cursor.shape;
        self.context_manager.config.cursor_blinking = config.cursor.blinking;
        self.context_manager.config.title = config.title.clone();
        apply_background_and_warnings(&mut self.sugarloaf, &mut self.renderer, config);
    }

    fn rebuild_renderer(&mut self, config: &terminal_backend::config::Config) {
        let old_island = self.renderer.island.take();
        let was_focused = self.renderer.is_window_focused;
        self.renderer = Renderer::new(config);
        self.renderer.is_window_focused = was_focused;
        self.renderer.decorations = config.window.decorations;
        if let Some(mut island) = old_island {
            island.update_colors(config.colors.tabs, config.colors.tabs_active);
            island.max_tab_width = config.navigation.max_tab_width;
            self.renderer.island = Some(island);
        }
    }

    fn apply_config_to_grids(&mut self, config: &terminal_backend::config::Config) {
        let padding_y_top = padding_top_from_config(
            &config.navigation,
            config.margin.top,
            self.ctx().len(),
            config.window.macos_use_unified_titlebar,
            config.window.decorations,
        );
        let colors = terminal_backend::config::colors::term::List::from(&config.colors);
        self.context_manager.config.colors = colors;
        self.context_manager.config.scrollback_compression = config.scrollback_compression;
        let scale = self.sugarloaf.scale_factor();
        let scaled_margin = Margin::new(
            padding_y_top * scale,
            config.margin.right * scale,
            config.margin.bottom * scale,
            config.margin.left * scale,
        );
        for grid in self.context_manager.contexts_mut() {
            grid.update_line_height(config.line_height);
            grid.update_scaled_margin(scaled_margin);
            for item in grid.contexts_mut().values_mut() {
                let ctx = item.context_mut();
                ctx.dimension.rebaseline_font_size(config.fonts.size);
                ctx.dimension.line_height = config.line_height;
            }
            grid.update_dimensions(&self.sugarloaf);
            refresh_grid_terminals(grid, config, colors);
        }
    }

    pub fn change_font_size(&mut self, action: FontSizeAction) {
        let dim = &mut self.context_manager.current_mut().dimension;
        let changed = match action {
            FontSizeAction::Increase => dim.increase_font_size(),
            FontSizeAction::Decrease => dim.decrease_font_size(),
            FontSizeAction::Reset => dim.reset_font_size(),
        };
        if !changed {
            return;
        }
        self.context_manager
            .current_grid_mut()
            .update_dimensions(&self.sugarloaf);
        self.mark_dirty();
        self.refresh_titles();
        self.renderer.trail_cursor.snap();
    }

    #[inline]
    pub fn resize(
        &mut self,
        new_size: terminal_window::dpi::PhysicalSize<u32>,
    ) -> &mut Self {
        if self
            .context_manager
            .current()
            .renderable_content
            .selection_range
            .is_some()
        {
            self.clear_selection();
        }
        self.sugarloaf.resize(new_size.width, new_size.height);
        self.context_manager
            .resize_all_grids(new_size.width as f32, new_size.height as f32);
        self.renderer.trail_cursor.snap();
        self
    }

    pub fn reconcile_scale(
        &mut self,
        winit_window: &terminal_window::window::Window,
    ) -> bool {
        let live_scale = winit_window.scale_factor() as f32;
        if live_scale > 0.0
            && (live_scale - self.sugarloaf.scale_factor()).abs() > f32::EPSILON
        {
            self.set_scale(live_scale, winit_window.inner_size());
            return true;
        }
        false
    }

    #[inline]
    pub fn set_scale(
        &mut self,
        new_scale: f32,
        new_size: terminal_window::dpi::PhysicalSize<u32>,
    ) -> &mut Self {
        self.sugarloaf.rescale(new_scale);
        self.sugarloaf.resize(new_size.width, new_size.height);

        for grid in self.context_manager.contexts_mut() {
            let old_scale = grid.current().dimension.dimension.scale.max(1.0);
            let ratio = new_scale / old_scale;
            let m = grid.scaled_margin;
            grid.update_scaled_margin(Margin::new(
                m.top * ratio,
                m.right * ratio,
                m.bottom * ratio,
                m.left * ratio,
            ));
            grid.update_scale(new_scale);
            for item in grid.contexts_mut().values_mut() {
                let ctx = item.context_mut();
                ctx.dimension.update_scale(new_scale);
                ctx.renderable_content
                    .pending_update
                    .set_terminal_damage(terminal_backend::event::TerminalDamage::Full);
            }
            grid.update_dimensions(&self.sugarloaf);
        }
        self.context_manager
            .resize_all_grids(new_size.width as f32, new_size.height as f32);
        self.refresh_titles();
        self.mark_dirty();
        self.renderer.trail_cursor.snap();
        self
    }
}

fn refresh_grid_terminals(
    grid: &mut crate::layout::ContextGrid<terminal_backend::event::EventProxy>,
    config: &terminal_backend::config::Config,
    colors: terminal_backend::config::colors::term::List,
) {
    for item in grid.contexts_mut().values_mut() {
        let ctx = item.context_mut();
        ctx.renderable_content = RenderableContent::from_cursor_config(&config.cursor);
        ctx.renderable_content.pending_update.set_dirty();
        let mut terminal = ctx.terminal.lock();
        terminal.set_default_colors(colors);
        terminal.set_compress_when_quiet(config.scrollback_compression);
        terminal.set_default_cursor_style(config.cursor.shape, config.cursor.blinking);
    }
}
