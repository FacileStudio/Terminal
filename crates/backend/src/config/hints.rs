mod action;

#[cfg(test)]
mod tests_action;
#[cfg(test)]
mod tests_defaults;
#[cfg(test)]
mod tests_regex;

pub use action::{HintAction, HintCommand, HintInternalAction};
use serde::{Deserialize, Serialize};

/// Default alphabet for hint labels.
pub const DEFAULT_HINTS_ALPHABET: &str = "jfkdls;ahgurieowpq";

/// Default URL/path regex pattern (requires lookbehind support via `onig`).
pub const DEFAULT_URL_REGEX: &str = concat!(
    "(?:https?://|mailto:|ftp://|file:|ssh:|git://|ssh://|tel:|magnet:|ipfs://|ipns://|gemini://|gopher://|news:)",
    "(?:",
    r"(?:\[[:0-9a-fA-F]+(?:[:0-9a-fA-F]*)+\](?::[0-9]+)?)",
    "|",
    r"[\w\-.~:/?#@!$&*+,;=%]+(?:[\(\[]\w*[\)\]])?",
    ")+",
    r"(?<![,.])",
    "|",
    r"(?:\.\./|\./|(?<!\w)~/|(?:[\w][\w\-.]*/)*(?<!\w)\$[A-Za-z_]\w*/|\.[\w][\w\-.]*/|(?<![\w~/])/(?!/))",
    "(?:",
    r"(?=[\w\-.~:/?#@!$&*+;=%]*\.)",
    r"[\w\-.~:/?#@!$&*+;=%]+",
    r"(?:(?<!:) (?!\w+://)(?!\.{0,2}/)(?!~/)[\w\-.~:/?#@!$&*+;=%]*[/.])*",
    r"(?<!:)",
    r"(?: +(?= *$))?",
    "|",
    r"(?![\w\-.~:/?#@!$&*+;=%]*\.)",
    r"[\w\-.~:/?#@!$&*+;=%]+",
    r"(?:(?<!:) (?!\w+://)(?!\.{0,2}/)(?!~/)[\w\-.~:/?#@!$&*+;=%]+)*",
    r"(?<!:)",
    r"(?: +(?= *$))?",
    ")",
    "|",
    r"(?=[\w\-.~:/?#@!$&*+;=%]*\.)",
    r"(?<!\$\d*)(?<!\w)[\w][\w\-.]*/",
    r"[\w\-.~:/?#@!$&*+;=%]+",
    r"(?<!:)",
    r"(?: +(?= *$))?",
);

/// Hints configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hints {
    #[serde(default = "default_hints_alphabet")]
    pub alphabet: String,

    #[serde(default = "default_hints_enabled")]
    pub rules: Vec<Hint>,
}

impl Default for Hints {
    fn default() -> Self {
        Self {
            alphabet: default_hints_alphabet(),
            rules: default_hints_enabled(),
        }
    }
}

/// Individual hint configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hint {
    #[serde(default)]
    pub regex: Option<String>,

    #[serde(default = "default_bool_false")]
    pub hyperlinks: bool,

    #[serde(default = "default_bool_true", rename = "post-processing")]
    pub post_processing: bool,

    #[serde(default = "default_bool_false")]
    pub persist: bool,

    #[serde(flatten)]
    pub action: HintAction,

    #[serde(default)]
    pub mouse: HintMouse,

    #[serde(default)]
    pub binding: Option<HintBinding>,
}

/// Mouse configuration for hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HintMouse {
    #[serde(default = "default_bool_true")]
    pub enabled: bool,

    #[serde(default)]
    pub mods: Vec<String>,
}

impl Default for HintMouse {
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        let default_mods = vec!["Super".to_string()];

        #[cfg(not(target_os = "macos"))]
        let default_mods = vec!["Alt".to_string()];

        Self {
            enabled: true,
            mods: default_mods,
        }
    }
}

/// Keyboard binding for hint activation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HintBinding {
    pub key: String,

    #[serde(default)]
    pub mods: Vec<String>,

    #[serde(default)]
    pub mode: Vec<String>,
}

fn default_hints_alphabet() -> String {
    DEFAULT_HINTS_ALPHABET.to_string()
}

fn default_hints_enabled() -> Vec<Hint> {
    vec![Hint {
        regex: Some(DEFAULT_URL_REGEX.to_string()),
        hyperlinks: true,
        post_processing: true,
        persist: false,
        action: HintAction::Action {
            action: HintInternalAction::Open,
        },
        mouse: HintMouse::default(),
        binding: Some(HintBinding {
            key: "O".to_string(),
            mods: vec!["Control".to_string(), "Shift".to_string()],
            mode: Vec::new(),
        }),
    }]
}

fn default_bool_true() -> bool {
    true
}

fn default_bool_false() -> bool {
    false
}
