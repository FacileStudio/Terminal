use crate::config::defaults::default_log_level;
use serde::{Deserialize, Serialize};

/// Shell configuration; `program` of `None` uses the user's default shell.
#[derive(Default, Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Shell {
    #[serde(
        default,
        deserialize_with = "deserialize_program",
        skip_serializing_if = "Option::is_none"
    )]
    pub program: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
}

fn deserialize_program<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let program = Option::<String>::deserialize(deserializer)?;
    Ok(program.filter(|program| !program.is_empty()))
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Developer {
    #[serde(default = "bool::default", rename = "enable-fps-counter")]
    pub enable_fps_counter: bool,
    #[serde(default = "default_log_level", rename = "log-level")]
    pub log_level: String,
    #[serde(rename = "enable-log-file", default)]
    pub enable_log_file: bool,
}

impl Default for Developer {
    fn default() -> Developer {
        Developer {
            log_level: default_log_level(),
            enable_log_file: false,
            enable_fps_counter: false,
        }
    }
}
