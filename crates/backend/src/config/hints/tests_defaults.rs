use super::*;

#[test]
fn test_hints_default() {
    let hints = Hints::default();
    assert_eq!(hints.alphabet, DEFAULT_HINTS_ALPHABET);
    assert_eq!(hints.rules.len(), 1);

    let default_hint = &hints.rules[0];
    assert!(default_hint.regex.is_some());
    assert!(default_hint.hyperlinks);
    assert!(default_hint.post_processing);
    assert!(!default_hint.persist);
}

#[test]
fn test_default_hint_does_not_go_through_a_shell() {
    let hints = Hints::default();
    assert_eq!(
        hints.rules[0].action,
        HintAction::Action {
            action: HintInternalAction::Open
        },
    );

    let serialized = toml::to_string(&hints).unwrap();
    assert!(
        !serialized.contains("program") && !serialized.contains("cmd"),
        "defaults must name no launcher program: {serialized}"
    );
}

#[test]
fn test_open_action_roundtrips_through_toml() {
    let hint = Hint {
        regex: None,
        hyperlinks: true,
        post_processing: true,
        persist: false,
        action: HintAction::Action {
            action: HintInternalAction::Open,
        },
        mouse: HintMouse::default(),
        binding: None,
    };

    let serialized = toml::to_string(&hint).unwrap();
    let deserialized: Hint = toml::from_str(&serialized).unwrap();
    assert_eq!(hint, deserialized);
}

#[test]
fn test_hint_serialization() {
    let hint = Hint {
        regex: Some("test.*pattern".to_string()),
        hyperlinks: false,
        post_processing: true,
        persist: false,
        action: HintAction::Action {
            action: HintInternalAction::Copy,
        },
        mouse: HintMouse::default(),
        binding: None,
    };

    let serialized = toml::to_string(&hint).unwrap();
    let deserialized: Hint = toml::from_str(&serialized).unwrap();
    assert_eq!(hint, deserialized);
}

#[test]
fn test_config_with_hints() {
    use crate::config::Config;

    let config_toml = r#"
[hints]
alphabet = "abcdef"

[[hints.rules]]
regex = "test.*pattern"
hyperlinks = false
post-processing = true
persist = false

[hints.rules.action]
action = "Copy"

[hints.rules.binding]
key = "T"
mods = ["Control"]
"#;

    let config: Config = toml::from_str(config_toml).unwrap();
    assert_eq!(config.hints.alphabet, "abcdef");
    assert_eq!(config.hints.rules.len(), 1);

    let hint = &config.hints.rules[0];
    assert_eq!(hint.regex, Some("test.*pattern".to_string()));
    assert!(!hint.hyperlinks);
    assert!(hint.post_processing);
    assert!(!hint.persist);
}
