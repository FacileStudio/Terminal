mod bindings;
mod bindings_actions;
mod config;
pub mod hint;
mod hint_exec;
mod hint_hover;
mod hint_mode;
mod ime;
mod init;
mod input;
mod island;
mod island_click;
mod island_drag;
mod mouse;
mod mouse_report;
mod mouse_scroll;
mod overlays;
mod palette;
mod render;
mod render_grid;
mod render_grid_row;
mod render_panel;
mod scrollbar;
mod search;
mod search_nav;
mod selection;
mod splits;
mod tabs;
pub mod touch;

use crate::bindings::MouseBinding;
use crate::context::{self, ContextManager};
use crate::hints::HintState;
use crate::mouse::Mouse;
use crate::renderer::Renderer;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::error::Error;
use terminal_backend::event::{EventProxy, SearchState};
use terminal_backend::sugarloaf::Sugarloaf;
use terminal_window::event::Modifiers;
use touch::TouchPurpose;

pub struct Screen<'screen> {
    bindings: crate::bindings::KeyBindings,
    mouse_bindings: Vec<MouseBinding>,
    pub modifiers: Modifiers,
    pub mouse: Mouse,
    pub touchpurpose: TouchPurpose,
    pub search_state: SearchState,
    pub hint_state: HintState,
    pub renderer: Renderer,
    pub sugarloaf: Sugarloaf<'screen>,
    pub context_manager: context::ContextManager<EventProxy>,
    pub ime: crate::ime::Ime,
    last_preedit_row: Option<usize>,
    last_focused_match: Option<terminal_backend::crosswords::search::Match>,
    last_ime_cursor_pos: Option<(f32, f32, f32)>,
    hints_config: Vec<std::rc::Rc<terminal_backend::config::hints::Hint>>,
    hint_regex_cache:
        std::cell::RefCell<std::collections::HashMap<String, std::rc::Rc<onig::Regex>>>,
    last_hint_probe: Option<(
        crate::crosswords::pos::Pos,
        terminal_window::keyboard::ModifiersState,
    )>,
    #[cfg(target_os = "macos")]
    pub allow_manual_dragging: bool,
    last_chrome_press: Option<ChromePress>,
    last_close_press: Option<(std::time::Instant, f32)>,
    pub grids:
        rustc_hash::FxHashMap<usize, terminal_backend::sugarloaf::grid::GridRenderer>,
    pub grid_rasterizer: terminal_grid::GridGlyphRasterizer,
}

pub struct ChromePress {
    window_origin: Option<terminal_window::dpi::PhysicalPosition<i32>>,
    at: std::time::Instant,
}

pub struct ScreenWindowProperties {
    pub size: terminal_window::dpi::PhysicalSize<u32>,
    pub scale: f64,
    pub raw_window_handle: RawWindowHandle,
    pub raw_display_handle: RawDisplayHandle,
    pub window_id: terminal_window::window::WindowId,
}

#[inline]
pub(super) fn window_should_be_opaque(config: &terminal_backend::config::Config) -> bool {
    config.window.opacity >= 1.0 && !config.window.blur.is_glass()
}

impl Screen<'_> {
    pub fn new<'screen>(
        window_properties: ScreenWindowProperties,
        config: &terminal_backend::config::Config,
        event_proxy: EventProxy,
        font_library: &terminal_backend::sugarloaf::font::FontLibrary,
        open_url: Option<String>,
    ) -> Result<Screen<'screen>, Box<dyn Error>> {
        let (sugarloaf, renderer, context_manager) = init::bootstrap_screen(
            &window_properties, config, event_proxy, font_library, open_url,
        )?;
        let hints_config = config.hints.rules.iter().map(|h| std::rc::Rc::new(h.clone())).collect();
        Ok(Screen {
            search_state: SearchState::default(),
            hint_state: HintState::new(config.hints.alphabet.clone()),
            hints_config,
            hint_regex_cache: Default::default(),
            last_hint_probe: None,
            mouse_bindings: crate::bindings::default_mouse_bindings(),
            modifiers: Modifiers::default(),
            context_manager,
            ime: crate::ime::Ime::new(),
            last_preedit_row: None,
            last_focused_match: None,
            sugarloaf,
            mouse: Mouse::new(config.scroll.multiplier, config.scroll.divider),
            touchpurpose: TouchPurpose::default(),
            renderer,
            bindings: crate::bindings::default_key_bindings(config),
            last_ime_cursor_pos: None,
            #[cfg(target_os = "macos")]
            allow_manual_dragging: config.navigation.is_enabled(),
            last_chrome_press: None,
            last_close_press: None,
            grids: rustc_hash::FxHashMap::default(),
            grid_rasterizer: terminal_grid::GridGlyphRasterizer::new(),
        })
    }

    #[inline]
    pub fn ensure_grid(&mut self, route_id: usize, cols: u32, rows: u32) {
        use std::collections::hash_map::Entry;
        match self.grids.entry(route_id) {
            Entry::Occupied(mut e) => e.get_mut().resize(cols, rows),
            Entry::Vacant(e) => {
                e.insert(terminal_backend::sugarloaf::grid::GridRenderer::new(
                    &self.sugarloaf.ctx,
                    cols,
                    rows,
                ));
            }
        }
    }

    #[inline]
    pub fn ctx(&self) -> &ContextManager<EventProxy> {
        &self.context_manager
    }

    #[inline]
    pub fn ctx_mut(&mut self) -> &mut ContextManager<EventProxy> {
        &mut self.context_manager
    }

    #[inline]
    pub fn mark_dirty(&mut self) {
        self.context_manager
            .current_mut()
            .renderable_content
            .pending_update
            .set_dirty();
    }

    #[inline]
    pub fn touch_purpose(&mut self) -> &mut TouchPurpose {
        &mut self.touchpurpose
    }

    pub(super) fn is_close_press_tail(&self, x_unscaled: f32) -> bool {
        const CLOSE_TAIL_SLOP: f32 = 16.0;
        self.last_close_press.is_some_and(|(at, press_x)| {
            at.elapsed() <= crate::constants::MULTI_CLICK_THRESHOLD
                && (x_unscaled - press_x).abs() <= CLOSE_TAIL_SLOP
        })
    }
}
