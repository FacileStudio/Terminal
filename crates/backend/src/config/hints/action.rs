use serde::{Deserialize, Serialize};

/// Actions that can be performed with hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HintAction {
    Action { action: HintInternalAction },
    Command { command: HintCommand },
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ActionValue {
    Inline(HintInternalAction),
    Nested { action: HintInternalAction },
    NestedCommand { command: HintCommand },
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CommandValue {
    Inline(HintCommand),
    Nested { command: HintCommand },
}

#[derive(Deserialize)]
struct RawHintAction {
    #[serde(default)]
    action: Option<ActionValue>,
    #[serde(default)]
    command: Option<CommandValue>,
}

impl<'de> Deserialize<'de> for HintAction {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = RawHintAction::deserialize(deserializer)?;
        match (raw.action, raw.command) {
            (Some(ActionValue::Inline(action)), None)
            | (Some(ActionValue::Nested { action }), None) => {
                Ok(HintAction::Action { action })
            }
            (Some(ActionValue::NestedCommand { command }), None)
            | (None, Some(CommandValue::Inline(command)))
            | (None, Some(CommandValue::Nested { command })) => {
                Ok(HintAction::Command { command })
            }
            (Some(_), Some(_)) => Err(serde::de::Error::custom(
                "hint rule has both `action` and `command`; use one",
            )),
            (None, None) => Err(serde::de::Error::custom(
                "hint rule needs an `action` (e.g. \"Copy\") or a `command`",
            )),
        }
    }
}

/// Built-in hint actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum HintInternalAction {
    Copy,
    Paste,
    Select,
    MoveViModeCursor,
    Open,
}

/// Custom command configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HintCommand {
    Simple(String),
    WithArgs {
        program: String,
        #[serde(default)]
        args: Vec<String>,
    },
}
