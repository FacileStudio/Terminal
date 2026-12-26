use crate::config::navigation::{
    clamp_max_tab_width, clamp_unfocused_split_opacity, Navigation,
};
use crate::config::platform::{
    PlatformConfig, PlatformNavigation, PlatformRenderer, PlatformWindow,
};
use crate::config::renderer::Renderer;
use crate::config::window::Window;
use crate::config::Config;

fn apply_opt<T>(dst: &mut T, src: Option<T>) {
    if let Some(val) = src {
        *dst = val;
    }
}

fn apply_some<T>(dst: &mut Option<T>, src: Option<T>) {
    if let Some(val) = src {
        *dst = Some(val);
    }
}

fn merge_window_platform(dst: &mut Window, src: &PlatformWindow) {
    apply_opt(
        &mut dst.macos_use_unified_titlebar,
        src.macos_use_unified_titlebar,
    );
    apply_opt(&mut dst.macos_use_shadow, src.macos_use_shadow);
    apply_some(
        &mut dst.macos_traffic_light_position_x,
        src.macos_traffic_light_position_x,
    );
    apply_some(
        &mut dst.macos_traffic_light_position_y,
        src.macos_traffic_light_position_y,
    );
    apply_some(&mut dst.initial_title, src.initial_title.clone());
    apply_some(
        &mut dst.windows_use_undecorated_shadow,
        src.windows_use_undecorated_shadow,
    );
    apply_some(
        &mut dst.windows_use_no_redirection_bitmap,
        src.windows_use_no_redirection_bitmap,
    );
    apply_some(
        &mut dst.windows_corner_preference,
        src.windows_corner_preference.clone(),
    );
}

fn merge_window(dst: &mut Window, src: &PlatformWindow) {
    apply_opt(&mut dst.width, src.width);
    apply_opt(&mut dst.height, src.height);
    apply_some(&mut dst.columns, src.columns);
    apply_some(&mut dst.rows, src.rows);
    apply_opt(&mut dst.mode, src.mode);
    apply_opt(&mut dst.opacity, src.opacity);
    apply_opt(&mut dst.blur, src.blur);
    #[cfg(feature = "renderer")]
    apply_some(&mut dst.background_image, src.background_image.clone());
    apply_opt(&mut dst.decorations, src.decorations);
    apply_opt(&mut dst.colorspace, src.colorspace);
    merge_window_platform(dst, src);
}

fn merge_navigation(dst: &mut Navigation, src: &PlatformNavigation) {
    apply_opt(&mut dst.mode, src.mode);
    apply_opt(&mut dst.color_automation, src.color_automation.clone());
    apply_opt(&mut dst.clickable, src.clickable);
    apply_opt(
        &mut dst.current_working_directory,
        src.current_working_directory,
    );
    apply_opt(&mut dst.use_terminal_title, src.use_terminal_title);
    apply_opt(&mut dst.hide_if_single, src.hide_if_single);
    apply_opt(&mut dst.use_split, src.use_split);
    apply_opt(
        &mut dst.open_config_with_split,
        src.open_config_with_split,
    );
    apply_opt(&mut dst.unfocused_split_opacity, src.unfocused_split_opacity);
    apply_some(&mut dst.unfocused_split_fill, src.unfocused_split_fill);
    apply_opt(&mut dst.max_tab_width, src.max_tab_width);
}

fn merge_renderer(dst: &mut Renderer, src: &PlatformRenderer) {
    apply_opt(&mut dst.backend, src.backend.clone());
    apply_opt(
        &mut dst.disable_unfocused_render,
        src.disable_unfocused_render,
    );
    apply_opt(
        &mut dst.disable_occluded_render,
        src.disable_occluded_render,
    );
    #[cfg(feature = "wgpu")]
    apply_opt(&mut dst.filters, src.filters.clone());
    apply_opt(&mut dst.strategy, src.strategy.clone());
}

impl Config {
    pub fn overwrite_based_on_platform(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(linux) = self.platform.linux.clone() {
            self.overwrite_with_platform_config(linux);
        }

        #[cfg(target_os = "macos")]
        if let Some(macos) = self.platform.macos.clone() {
            self.overwrite_with_platform_config(macos);
        }
    }

    fn overwrite_with_platform_config(&mut self, platform_config: PlatformConfig) {
        apply_opt(&mut self.shell, platform_config.shell);

        if let Some(window_overwrite) = &platform_config.window {
            merge_window(&mut self.window, window_overwrite);
        }

        if let Some(navigation_overwrite) = &platform_config.navigation {
            merge_navigation(&mut self.navigation, navigation_overwrite);
        }

        self.navigation.unfocused_split_opacity =
            clamp_unfocused_split_opacity(self.navigation.unfocused_split_opacity);
        self.navigation.max_tab_width =
            clamp_max_tab_width(self.navigation.max_tab_width);

        if let Some(renderer_overwrite) = &platform_config.renderer {
            merge_renderer(&mut self.renderer, renderer_overwrite);
        }

        if let Some(env_vars_overwrite) = &platform_config.env_vars {
            self.env_vars.extend(env_vars_overwrite.clone());
        }

        apply_opt(&mut self.theme, platform_config.theme);
    }
}
