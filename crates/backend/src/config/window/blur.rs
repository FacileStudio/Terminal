use serde::{Deserialize, Serialize};

/// Background blur / liquid-glass behaviour for the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowBlur {
    #[default]
    Off,
    System,
    MacosGlassRegular,
    MacosGlassClear,
}

impl WindowBlur {
    /// True for any non-`Off` variant.
    #[inline]
    pub fn is_enabled(self) -> bool {
        !matches!(self, WindowBlur::Off)
    }

    /// True for the macOS liquid-glass variants.
    #[inline]
    pub fn is_glass(self) -> bool {
        matches!(self, WindowBlur::MacosGlassRegular | WindowBlur::MacosGlassClear)
    }
}

#[cfg(feature = "terminal-window")]
impl From<WindowBlur> for terminal_window::window::BlurStyle {
    fn from(b: WindowBlur) -> Self {
        match b {
            WindowBlur::Off => terminal_window::window::BlurStyle::Off,
            WindowBlur::System => terminal_window::window::BlurStyle::System,
            WindowBlur::MacosGlassRegular => {
                terminal_window::window::BlurStyle::MacosGlassRegular
            }
            WindowBlur::MacosGlassClear => {
                terminal_window::window::BlurStyle::MacosGlassClear
            }
        }
    }
}

impl Serialize for WindowBlur {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            WindowBlur::Off => s.serialize_bool(false),
            WindowBlur::System => s.serialize_bool(true),
            WindowBlur::MacosGlassRegular => s.serialize_str("macos-glass-regular"),
            WindowBlur::MacosGlassClear => s.serialize_str("macos-glass-clear"),
        }
    }
}

impl<'de> Deserialize<'de> for WindowBlur {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Bool(bool),
            Str(String),
        }

        match Raw::deserialize(d)? {
            Raw::Bool(false) => Ok(WindowBlur::Off),
            Raw::Bool(true) => Ok(WindowBlur::System),
            Raw::Str(s) => match s.as_str() {
                "macos-glass-regular" => Ok(WindowBlur::MacosGlassRegular),
                "macos-glass-clear" => Ok(WindowBlur::MacosGlassClear),
                other => Err(serde::de::Error::custom(format!(
                    "unknown window.blur value `{other}`; expected a bool or one of \
                     \"macos-glass-regular\", \"macos-glass-clear\""
                ))),
            },
        }
    }
}
