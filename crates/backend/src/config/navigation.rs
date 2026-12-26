mod defaults;
mod mode;
#[cfg(test)]
mod tests;

pub use defaults::*;
pub use mode::{modes_as_vec_string, NavigationMode, ParseNavigationModeError};

use crate::config::colors::{deserialize_to_arr, deserialize_to_arr_opt, ColorArray};
use crate::config::default_bool_true;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct ColorAutomation {
    #[serde(default = "String::new")]
    pub program: String,
    #[serde(default = "String::new")]
    pub path: String,
    #[serde(deserialize_with = "deserialize_to_arr", default = "crate::config::colors::defaults::tabs")]
    pub color: ColorArray,
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Navigation {
    #[serde(default = "NavigationMode::default")]
    pub mode: NavigationMode,
    #[serde(default = "Vec::default", rename = "color-automation", skip_serializing)]
    pub color_automation: Vec<ColorAutomation>,
    #[serde(default = "bool::default", skip_serializing)]
    pub clickable: bool,
    #[serde(default = "default_bool_true", rename = "current-working-directory", alias = "cwd")]
    pub current_working_directory: bool,
    #[serde(default = "bool::default", rename = "use-terminal-title")]
    pub use_terminal_title: bool,
    #[serde(default = "default_hide_if_single", rename = "hide-if-single")]
    pub hide_if_single: bool,
    #[serde(default = "default_bool_true", rename = "use-split")]
    pub use_split: bool,
    #[serde(default = "default_bool_true", rename = "open-config-with-split")]
    pub open_config_with_split: bool,
    /// The opacity level of an unfocused split, clamped to `[0.15, 1.0]` at load time.
    #[serde(default = "default_unfocused_split_opacity", rename = "unfocused-split-opacity")]
    pub unfocused_split_opacity: f32,
    /// RGB tint used to dim an unfocused split; defaults to the terminal background color.
    #[serde(
        default = "Option::default",
        deserialize_with = "deserialize_to_arr_opt",
        rename = "unfocused-split-fill"
    )]
    pub unfocused_split_fill: Option<ColorArray>,
    /// Maximum width of a tab in logical pixels, clamped to `[80.0, 280.0]` at load time.
    #[serde(default = "default_max_tab_width", rename = "max-tab-width")]
    pub max_tab_width: f32,
}

impl Default for Navigation {
    fn default() -> Navigation {
        Navigation {
            mode: NavigationMode::default(),
            color_automation: Vec::default(),
            clickable: false,
            current_working_directory: true,
            use_terminal_title: false,
            hide_if_single: default_hide_if_single(),
            use_split: true,
            unfocused_split_opacity: default_unfocused_split_opacity(),
            unfocused_split_fill: None,
            open_config_with_split: true,
            max_tab_width: default_max_tab_width(),
        }
    }
}

impl Navigation {
    #[inline]
    pub fn is_native(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.mode == NavigationMode::NativeTab
        }

        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    #[inline]
    pub fn has_navigation_key_bindings(&self) -> bool {
        self.mode != NavigationMode::Plain
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.mode == NavigationMode::Tab
    }

    /// Whether the rio-rendered tab strip ("island") is actually painted this frame.
    #[inline]
    pub fn island_visible(&self, num_tabs: usize) -> bool {
        self.is_enabled() && !(self.hide_if_single && num_tabs == 1)
    }

    /// Whether the top band is reserved as custom window chrome this frame.
    #[inline]
    pub fn chrome_band_reserved(&self, num_tabs: usize) -> bool {
        if cfg!(target_os = "macos") {
            self.is_enabled()
        } else {
            self.island_visible(num_tabs)
        }
    }
}
