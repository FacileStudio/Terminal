use super::*;

fn parse_rule(rule_body: &str) -> Result<crate::config::Config, toml::de::Error> {
    toml::from_str(&format!("[[hints.rules]]\nregex = \"x\"\n{rule_body}"))
}

#[test]
fn test_hint_action_inline_action() {
    let config = parse_rule("action = \"Copy\"").unwrap();
    assert_eq!(
        config.hints.rules[0].action,
        HintAction::Action {
            action: HintInternalAction::Copy
        }
    );
}

#[test]
fn test_hint_action_inline_command() {
    let config = parse_rule("command = \"open\"").unwrap();
    assert_eq!(
        config.hints.rules[0].action,
        HintAction::Command {
            command: HintCommand::Simple("open".to_string())
        }
    );
}

#[test]
fn test_hint_action_inline_command_with_args() {
    let config =
        parse_rule("command = { program = \"open\", args = [\"-R\"] }").unwrap();
    assert_eq!(
        config.hints.rules[0].action,
        HintAction::Command {
            command: HintCommand::WithArgs {
                program: "open".to_string(),
                args: vec!["-R".to_string()],
            }
        }
    );
}

#[test]
fn test_hint_action_documented_nested_command() {
    let config = parse_rule("[hints.rules.action]\ncommand = \"open\"").unwrap();
    assert_eq!(
        config.hints.rules[0].action,
        HintAction::Command {
            command: HintCommand::Simple("open".to_string())
        }
    );
}

#[test]
fn test_hint_action_legacy_nested_forms() {
    let action_cfg = parse_rule("[hints.rules.action]\naction = \"Paste\"").unwrap();
    assert_eq!(
        action_cfg.hints.rules[0].action,
        HintAction::Action {
            action: HintInternalAction::Paste
        }
    );

    let cmd_cfg = parse_rule("[hints.rules.command]\ncommand = \"open\"").unwrap();
    assert_eq!(
        cmd_cfg.hints.rules[0].action,
        HintAction::Command {
            command: HintCommand::Simple("open".to_string())
        }
    );
}

#[test]
fn test_hint_action_invalid_errors() {
    let missing = parse_rule("").unwrap_err().to_string();
    assert!(missing.contains("action"), "unhelpful error: {missing}");

    let both = parse_rule("action = \"Copy\"\ncommand = \"open\"")
        .unwrap_err()
        .to_string();
    assert!(both.contains("both"), "unhelpful error: {both}");
}

#[test]
fn test_hint_action_serialize_roundtrip() {
    let action = HintAction::Command {
        command: HintCommand::Simple("open".to_string()),
    };
    let hint = Hint {
        regex: Some("x".to_string()),
        hyperlinks: false,
        post_processing: true,
        persist: false,
        action,
        mouse: HintMouse {
            enabled: true,
            mods: Vec::new(),
        },
        binding: None,
    };
    let serialized = toml::to_string(&hint).unwrap();
    let parsed: Hint = toml::from_str(&serialized).unwrap();
    assert_eq!(parsed.action, hint.action);
}
