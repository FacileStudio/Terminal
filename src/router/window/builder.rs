use terminal_backend::config::window::{Decorations, WindowMode};
use terminal_backend::config::Config;
use terminal_window::window::{Fullscreen, Icon, WindowAttributes, WindowLevel};

pub const LOGO_ICON: &[u8] = include_bytes!("../resources/images/terminal-logo.ico");
pub const DEFAULT_MINIMUM_WINDOW_HEIGHT: i32 = 200;
pub const DEFAULT_MINIMUM_WINDOW_WIDTH: i32 = 300;

#[cfg(all(
    any(feature = "wayland", feature = "x11"),
    not(any(target_os = "macos", windows))
))]
pub const APPLICATION_ID: &str = "studio.facile.Terminal";

pub struct WindowSpec<'a> {
    pub title: &'a str,
    pub config: &'a Config,
    pub tab_id: Option<&'a str>,
    pub app_id: Option<&'a str>,
    pub quake: bool,
}

fn load_window_icon() -> Icon {
    let image_icon = image_rs::load_from_memory(LOGO_ICON).unwrap();
    Icon::from_rgba(
        image_icon.to_rgba8().into_raw(),
        image_icon.width(),
        image_icon.height(),
    )
    .unwrap()
}

fn apply_decorations(mut builder: WindowAttributes, config: &Config) -> WindowAttributes {
    match config.window.decorations {
        Decorations::Disabled => builder = builder.with_decorations(false),
        Decorations::Transparent => {
            #[cfg(target_os = "macos")]
            {
                use terminal_window::platform::macos::WindowAttributesExtMacOS;
                builder = builder.with_titlebar_transparent(true);
            }
        }
        Decorations::Buttonless => {
            #[cfg(target_os = "macos")]
            {
                use terminal_window::platform::macos::WindowAttributesExtMacOS;
                builder = builder.with_titlebar_buttons_hidden(true);
            }
        }
        _ => {}
    }
    builder
}

#[cfg(target_os = "macos")]
fn apply_macos_attributes(
    mut builder: WindowAttributes,
    config: &Config,
    tab_id: Option<&str>,
) -> WindowAttributes {
    use terminal_window::platform::macos::WindowAttributesExtMacOS;

    builder = builder
        .with_transparent(true)
        .with_colorspace(config.window.colorspace.to_terminal_window_colorspace());

    if let (Some(x), Some(y)) = (
        config.window.macos_traffic_light_position_x,
        config.window.macos_traffic_light_position_y,
    ) {
        builder = builder.with_traffic_light_position(x, y);
    }

    if config.navigation.is_native() {
        if let Some(identifier) = tab_id {
            builder = builder
                .with_tabbing_identifier(identifier)
                .with_unified_titlebar(config.window.macos_use_unified_titlebar);
        }
    } else {
        use crate::constants::TRAFFIC_LIGHT_PADDING;
        builder = builder
            .with_title_hidden(true)
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true);

        if config.navigation.is_enabled() {
            builder = builder
                .with_traffic_light_position(TRAFFIC_LIGHT_PADDING, TRAFFIC_LIGHT_PADDING)
                .with_mouse_down_can_move_window(false);
        }
    }

    builder
}

#[cfg(not(target_os = "macos"))]
fn apply_non_macos_attributes(
    mut builder: WindowAttributes,
    spec: &WindowSpec<'_>,
) -> WindowAttributes {
    #[cfg(all(feature = "x11", not(windows)))]
    {
        use terminal_window::platform::x11::WindowAttributesExtX11;
        let app_name = spec.app_id.unwrap_or(APPLICATION_ID);
        builder = builder.with_name(app_name.to_lowercase(), app_name);
    }

    #[cfg(all(feature = "wayland", not(windows)))]
    {
        use terminal_window::platform::wayland::WindowAttributesExtWayland;
        let app_name = spec.app_id.unwrap_or(APPLICATION_ID);
        builder = builder.with_name(app_name.to_lowercase(), app_name);
    }

    #[cfg(target_os = "windows")]
    {
        use terminal_window::platform::windows::WindowAttributesExtWindows;
        if let Some(shadow) = spec.config.window.windows_use_undecorated_shadow {
            builder = builder.with_undecorated_shadow(shadow);
        }
        if let Some(no_redir) = spec.config.window.windows_use_no_redirection_bitmap {
            builder = builder.with_no_redirection_bitmap(no_redir);
        }
        builder = builder.with_cloaked(true);
    }

    let _ = spec;
    builder
}

fn apply_window_mode(mut builder: WindowAttributes, config: &Config) -> WindowAttributes {
    match config.window.mode {
        WindowMode::Fullscreen => {
            builder = builder.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        WindowMode::Maximized => {
            builder = builder.with_maximized(true);
        }
        _ => {
            builder = builder.with_inner_size(terminal_window::dpi::LogicalSize {
                width: config.window.width,
                height: config.window.height,
            });
        }
    }
    builder
}

pub fn create_window_builder(spec: &WindowSpec<'_>) -> WindowAttributes {
    let mut builder = WindowAttributes::default()
        .with_title(spec.title)
        .with_min_inner_size(terminal_window::dpi::LogicalSize {
            width: DEFAULT_MINIMUM_WINDOW_WIDTH,
            height: DEFAULT_MINIMUM_WINDOW_HEIGHT,
        })
        .with_resizable(true)
        .with_decorations(true)
        .with_transparent(spec.config.window.opacity < 1.)
        .with_blur(spec.config.window.blur.into())
        .with_window_icon(Some(load_window_icon()));

    if spec.quake {
        builder = builder
            .with_decorations(false)
            .with_window_level(WindowLevel::AlwaysOnTop);
    }

    builder = apply_decorations(builder, spec.config);

    #[cfg(target_os = "macos")]
    {
        let _ = spec.app_id;
        builder = apply_macos_attributes(builder, spec.config, spec.tab_id);
    }

    #[cfg(not(target_os = "macos"))]
    {
        builder = apply_non_macos_attributes(builder, spec);
    }

    if !spec.quake {
        builder = apply_window_mode(builder, spec.config);
    }

    builder
}
