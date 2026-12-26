use crate::constants;
use crate::layout::ContextDimension;
use terminal_backend::config::navigation::Navigation;
use terminal_backend::config::window::Decorations;
use terminal_backend::config::Config;
use terminal_window::window::Theme;

#[inline]
pub fn padding_top_from_config(
    navigation: &Navigation,
    padding_y_top: f32,
    #[allow(unused)] num_tabs: usize,
    #[allow(unused)] macos_use_unified_titlebar: bool,
    decorations: Decorations,
) -> f32 {
    let chromeless =
        matches!(decorations, Decorations::Buttonless | Decorations::Disabled);
    let single_hidden = navigation.hide_if_single && num_tabs <= 1;

    if navigation.is_enabled() && !single_hidden {
        return crate::renderer::island::ISLAND_HEIGHT + padding_y_top;
    }
    if chromeless {
        return padding_y_top;
    }

    #[cfg(target_os = "macos")]
    if navigation.is_enabled() {
        return crate::renderer::island::ISLAND_HEIGHT + padding_y_top;
    }

    #[cfg(target_os = "macos")]
    if navigation.mode == terminal_backend::config::navigation::NavigationMode::NativeTab {
        let additional = if macos_use_unified_titlebar {
            constants::ADDITIONAL_PADDING_Y_ON_UNIFIED_TITLEBAR
        } else {
            0.0
        };
        return additional + padding_y_top;
    }

    constants::PADDING_Y + padding_y_top
}

#[inline]
pub fn terminal_dimensions(layout: &ContextDimension) -> terminal_backend::event::WindowSize {
    let width = layout.width - layout.margin.left - layout.margin.right;
    let height = layout.height - layout.margin.top - layout.margin.bottom;
    terminal_backend::event::WindowSize {
        width: width as u16,
        height: height as u16,
        cols: layout.columns as u16,
        rows: layout.lines as u16,
    }
}

#[inline]
pub fn update_colors_based_on_theme(config: &mut Config, theme_opt: Option<Theme>) {
    if let Some(theme) = theme_opt {
        if let Some(adaptive_colors) = &config.adaptive_colors {
            match theme {
                Theme::Light => {
                    if let Some(light_colors) = adaptive_colors.light {
                        config.colors = light_colors;
                    }
                }
                Theme::Dark => {
                    if let Some(darkcolors) = adaptive_colors.dark {
                        config.colors = darkcolors;
                    }
                }
            }
        }
    }
}
