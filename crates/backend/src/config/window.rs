mod blur;

pub use blur::WindowBlur;
use crate::config::defaults::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "renderer")]
use sugarloaf::ImageProperties;

#[derive(Default, Clone, Serialize, Deserialize, Copy, Debug, PartialEq)]
pub enum WindowMode {
    #[serde(alias = "maximized")]
    Maximized,
    #[serde(alias = "fullscreen")]
    Fullscreen,
    #[default]
    #[serde(alias = "windowed")]
    Windowed,
}

#[derive(Default, Clone, Serialize, Deserialize, Copy, Debug, PartialEq)]
pub enum Colorspace {
    #[default]
    #[serde(alias = "srgb")]
    Srgb,
    #[serde(alias = "display-p3")]
    DisplayP3,
    #[serde(alias = "rec2020")]
    Rec2020,
}

#[derive(Clone, Serialize, Deserialize, Copy, Debug, PartialEq)]
pub enum Decorations {
    #[serde(alias = "enabled")]
    Enabled,
    #[serde(alias = "disabled")]
    Disabled,
    #[serde(alias = "transparent")]
    Transparent,
    #[serde(alias = "buttonless")]
    Buttonless,
}

impl Default for Decorations {
    fn default() -> Decorations {
        if cfg!(target_os = "macos") {
            Decorations::Transparent
        } else {
            Decorations::Enabled
        }
    }
}

#[derive(PartialEq, Serialize, Deserialize, Clone, Debug)]
pub enum WindowsCornerPreference {
    #[serde(alias = "default")]
    Default = 0,
    #[serde(alias = "donotround")]
    DoNotRound = 1,
    #[serde(alias = "round")]
    Round = 2,
    #[serde(alias = "roundsmall")]
    RoundSmall = 3,
}

#[derive(PartialEq, Serialize, Deserialize, Clone, Debug)]
pub struct Window {
    #[serde(default = "default_window_width")]
    pub width: i32,
    #[serde(default = "default_window_height")]
    pub height: i32,
    #[serde(default = "WindowMode::default")]
    pub mode: WindowMode,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    /// Apply `window.opacity` to cells that paint an explicit background color too.
    #[serde(rename = "opacity-cells", default = "bool::default")]
    pub opacity_cells: bool,
    #[serde(default)]
    pub blur: WindowBlur,
    #[cfg(feature = "renderer")]
    #[serde(rename = "background-image", skip_serializing)]
    pub background_image: Option<ImageProperties>,
    #[serde(default = "Decorations::default")]
    pub decorations: Decorations,
    /// On by default on macOS, where native tabs then sit in the titlebar.
    #[serde(default = "bool::default", rename = "macos-use-unified-titlebar")]
    pub macos_use_unified_titlebar: bool,
    #[serde(rename = "macos-use-shadow", default = "default_bool_true")]
    pub macos_use_shadow: bool,
    #[serde(rename = "macos-traffic-light-position-x", default = "Option::default")]
    pub macos_traffic_light_position_x: Option<f64>,
    #[serde(rename = "macos-traffic-light-position-y", default = "Option::default")]
    pub macos_traffic_light_position_y: Option<f64>,
    #[serde(rename = "initial-title", skip_serializing)]
    pub initial_title: Option<String>,
    #[serde(rename = "windows-use-undecorated-shadow", default = "Option::default")]
    pub windows_use_undecorated_shadow: Option<bool>,
    #[serde(rename = "windows-use-no-redirection-bitmap", default = "Option::default")]
    pub windows_use_no_redirection_bitmap: Option<bool>,
    #[serde(rename = "windows-corner-preference", default = "Option::default")]
    pub windows_corner_preference: Option<WindowsCornerPreference>,
    #[serde(default = "Colorspace::default")]
    pub colorspace: Colorspace,
    #[serde(default = "Option::default")]
    pub columns: Option<u16>,
    #[serde(default = "Option::default")]
    pub rows: Option<u16>,
    /// Quake window width as a fraction of the monitor width.
    #[serde(rename = "quake-width-percentage", default = "default_quake_width_percentage")]
    pub quake_width_percentage: f32,
    /// Quake window height as a fraction of the monitor height.
    #[serde(rename = "quake-height-percentage", default = "default_quake_height_percentage")]
    pub quake_height_percentage: f32,
}

impl Default for Window {
    fn default() -> Window {
        Window {
            width: default_window_width(),
            height: default_window_height(),
            mode: WindowMode::default(),
            opacity: default_opacity(),
            opacity_cells: false,
            #[cfg(feature = "renderer")]
            background_image: None,
            decorations: Decorations::default(),
            blur: WindowBlur::default(),
            macos_use_unified_titlebar: false,
            macos_use_shadow: true,
            macos_traffic_light_position_x: None,
            macos_traffic_light_position_y: None,
            initial_title: None,
            windows_use_undecorated_shadow: None,
            windows_use_no_redirection_bitmap: None,
            windows_corner_preference: None,
            colorspace: Colorspace::default(),
            columns: None,
            rows: None,
            quake_width_percentage: default_quake_width_percentage(),
            quake_height_percentage: default_quake_height_percentage(),
        }
    }
}

fn default_quake_width_percentage() -> f32 {
    1.0
}

fn default_quake_height_percentage() -> f32 {
    0.4
}

impl Colorspace {
    #[cfg(feature = "renderer")]
    pub fn to_sugarloaf_colorspace(&self) -> sugarloaf::Colorspace {
        match self {
            Colorspace::Srgb => sugarloaf::Colorspace::Srgb,
            Colorspace::DisplayP3 => sugarloaf::Colorspace::DisplayP3,
            Colorspace::Rec2020 => sugarloaf::Colorspace::Rec2020,
        }
    }

    #[cfg(all(target_os = "macos", feature = "terminal-window"))]
    pub fn to_terminal_window_colorspace(
        &self,
    ) -> terminal_window::platform::macos::Colorspace {
        match self {
            Colorspace::Srgb => terminal_window::platform::macos::Colorspace::Srgb,
            Colorspace::DisplayP3 => terminal_window::platform::macos::Colorspace::DisplayP3,
            Colorspace::Rec2020 => terminal_window::platform::macos::Colorspace::Rec2020,
        }
    }

    #[cfg(all(not(target_os = "macos"), feature = "terminal-window"))]
    pub fn to_terminal_window_colorspace(&self) {}
}

impl Window {
    pub fn is_fullscreen(&self) -> bool {
        self.mode == WindowMode::Fullscreen
    }
}
