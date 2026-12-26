use crate::context::{self, next_rich_text_id, process_open_url, ContextManager};
use crate::layout::ContextDimension;
use crate::renderer::{utils::padding_top_from_config, Renderer};
use std::error::Error;
use terminal_backend::config::layout::Margin;
use terminal_backend::config::renderer::Backend;
use terminal_backend::error::{RioError, RioErrorLevel, RioErrorType};
use terminal_backend::event::EventProxy;
use terminal_backend::sugarloaf::{
    layout::RootStyle, Sugarloaf, SugarloafBackend, SugarloafErrors, SugarloafRenderer,
    SugarloafWindow, SugarloafWindowSize,
};

use super::{window_should_be_opaque, ScreenWindowProperties};

pub(super) fn working_dir_error(
    config: &terminal_backend::config::Config,
) -> Option<RioError> {
    let dir = config.working_dir.as_deref()?;
    if teletypewriter::in_flatpak() {
        return None;
    }
    let why = teletypewriter::check_working_dir(dir).err()?;
    Some(RioError {
        level: RioErrorLevel::Warning,
        report: RioErrorType::InvalidWorkingDirectory(why),
    })
}

pub(super) fn resolve_backend(
    config: &terminal_backend::config::Config,
) -> SugarloafBackend {
    if config.renderer.use_cpu {
        return SugarloafBackend::Cpu;
    }
    match config.renderer.backend {
        #[cfg(target_os = "linux")]
        Backend::Vulkan => SugarloafBackend::Vulkan,
        #[cfg(all(not(target_os = "linux"), wgpu_backend))]
        Backend::Vulkan => SugarloafBackend::Wgpu(wgpu::Backends::VULKAN),
        #[cfg(all(not(target_os = "linux"), not(wgpu_backend)))]
        Backend::Vulkan => SugarloafBackend::Cpu,
        #[cfg(target_os = "macos")]
        Backend::Metal => SugarloafBackend::Metal,
        #[cfg(all(wgpu_backend, target_arch = "wasm32"))]
        Backend::Webgpu => {
            SugarloafBackend::Wgpu(wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL)
        }
        #[cfg(all(wgpu_backend, not(target_arch = "wasm32")))]
        Backend::Webgpu => SugarloafBackend::Wgpu(wgpu::Backends::all()),
        #[cfg(not(wgpu_backend))]
        Backend::Webgpu => SugarloafBackend::Cpu,
    }
}

pub(super) fn init_sugarloaf<'screen>(
    props: &ScreenWindowProperties,
    config: &terminal_backend::config::Config,
    font_library: &terminal_backend::sugarloaf::font::FontLibrary,
) -> (Sugarloaf<'screen>, Option<SugarloafErrors>) {
    let layout =
        RootStyle::new(props.scale as f32, config.fonts.size, config.line_height);
    let window = SugarloafWindow {
        handle: props.raw_window_handle,
        display: props.raw_display_handle,
        scale: props.scale as f32,
        size: SugarloafWindowSize {
            width: props.size.width as f32,
            height: props.size.height as f32,
        },
    };
    let renderer = SugarloafRenderer {
        backend: resolve_backend(config),
        font_features: config.fonts.features.clone(),
        colorspace: config.window.colorspace.to_sugarloaf_colorspace(),
        prefer_alpha_capable_adapter: !window_should_be_opaque(config),
    };
    #[cfg_attr(not(wgpu_backend), allow(unused_mut))]
    let (mut sugarloaf, errors) =
        match Sugarloaf::new(window, renderer, font_library, layout) {
            Ok(instance) => (instance, None),
            Err(with_errors) => (with_errors.instance, Some(with_errors.errors)),
        };
    #[cfg(wgpu_backend)]
    sugarloaf.update_filters(config.renderer.filters.as_slice());
    (sugarloaf, errors)
}

pub(super) fn build_context_manager_config(
    config: &terminal_backend::config::Config,
    open_url: Option<String>,
) -> context::ContextManagerConfig {
    let (shell, working_dir) = process_open_url(
        config.shell.to_owned(),
        config.working_dir.to_owned(),
        config.editor.to_owned(),
        open_url.as_deref(),
    );
    context::ContextManagerConfig {
        #[cfg(test)]
        dead_pty: false,
        cwd: config.navigation.current_working_directory,
        shell,
        working_dir,
        spawn_performer: true,
        use_fork: config.use_fork,
        shell_integration: config.shell_integration,
        is_native: config.navigation.is_native(),
        split_color: config.colors.split,
        split_active_color: config.colors.split_active,
        panel: config.panel,
        title: config.title.clone(),
        keyboard: config.keyboard.clone(),
        scrollback_history_limit: config.scrollback_history_limit,
        scrollback_compression: config.scrollback_compression,
        grapheme_clustering: config.grapheme_clustering,
        colors: terminal_backend::config::colors::term::List::from(&config.colors),
        cursor_shape: config.cursor.shape,
        cursor_blinking: config.cursor.blinking,
    }
}

pub(super) fn bootstrap_screen<'screen>(
    props: &ScreenWindowProperties,
    config: &terminal_backend::config::Config,
    event_proxy: EventProxy,
    font_library: &terminal_backend::sugarloaf::font::FontLibrary,
    open_url: Option<String>,
) -> Result<(Sugarloaf<'screen>, Renderer, ContextManager<EventProxy>), Box<dyn Error>> {
    let (mut sugarloaf, sugarloaf_errors) = init_sugarloaf(props, config, font_library);
    let mut renderer = Renderer::new(config);
    let cm_config = build_context_manager_config(config, open_url);
    let context_manager = start_initial_context_manager(
        props,
        config,
        event_proxy,
        (&sugarloaf, sugarloaf_errors),
        cm_config,
    )?;
    apply_background_and_warnings(&mut sugarloaf, &mut renderer, config);
    Ok((sugarloaf, renderer, context_manager))
}

fn start_initial_context_manager(
    props: &ScreenWindowProperties,
    config: &terminal_backend::config::Config,
    event_proxy: EventProxy,
    sugarloaf_init: (&Sugarloaf<'_>, Option<SugarloafErrors>),
    cm_config: context::ContextManagerConfig,
) -> Result<ContextManager<EventProxy>, Box<dyn Error>> {
    let (sl, sugarloaf_errors) = sugarloaf_init;
    let (w, m, s) = (&config.window, config.margin, props.scale as f32);
    let pad = padding_top_from_config(
        &config.navigation,
        m.top,
        1,
        w.macos_use_unified_titlebar,
        w.decorations,
    );
    let (mr, mb, ml) = (m.right, m.bottom, m.left);
    let margin = Margin::new(pad, mr, mb, ml);
    let scaled_margin = Margin::new(pad * s, mr * s, mb * s, ml * s);
    let (lh, fs) = (config.line_height, config.fonts.size);
    let metrics = sl.compute_cell_metrics(fs, lh, s);
    let wh = (props.size.width as f32, props.size.height as f32);
    let size = ContextDimension::build(wh, metrics, lh, fs, margin);
    let (window_id, rich_text_id) = (props.window_id.into(), next_rich_text_id());
    ContextManager::start(context::ContextStartSpec {
        event_proxy,
        window_id,
        rich_text_id,
        config: cm_config,
        size,
        scaled_margin,
        sugarloaf_errors,
    })
}

pub(super) fn apply_background_and_warnings(
    sugarloaf: &mut Sugarloaf<'_>,
    renderer: &mut Renderer,
    config: &terminal_backend::config::Config,
) {
    sugarloaf.set_window_opaque(window_should_be_opaque(config));
    sugarloaf.set_background_color(Some(renderer.dynamic_background.1));
    if let Some(image) = &config.window.background_image {
        if let Err(message) = sugarloaf.set_background_image(image) {
            renderer.assistant.set_error(RioError {
                level: RioErrorLevel::Warning,
                report: RioErrorType::BackgroundImageLoadFailure(message),
            });
        }
    } else {
        sugarloaf.clear_background_image();
    }
    if let Some(error) = working_dir_error(config) {
        renderer.assistant.set_error(error);
    }
}

#[cfg(test)]
mod tests {
    use super::working_dir_error;
    use terminal_backend::config::Config;
    use terminal_backend::error::RioErrorType;

    #[test]
    fn working_dir_error_checks_paths() {
        let tmp = std::env::temp_dir().to_string_lossy().into_owned();
        for dir in [None, Some(tmp), Some("~".into())] {
            let cfg = Config {
                working_dir: dir,
                ..Config::default()
            };
            assert!(working_dir_error(&cfg).is_none());
        }
        let missing = std::env::temp_dir()
            .join("rio-working-dir-that-does-not-exist")
            .to_string_lossy()
            .into_owned();
        let cfg = Config {
            working_dir: Some(missing),
            ..Config::default()
        };
        let error = working_dir_error(&cfg).expect("reported");
        assert!(matches!(
            error.report,
            RioErrorType::InvalidWorkingDirectory(ref why) if why.contains("can't be opened")
        ));
    }
}
