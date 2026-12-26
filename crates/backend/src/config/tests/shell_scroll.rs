use super::create_temporary_config;
use crate::config::{Config, Scroll};

fn scroll_config(prefix: &str, scroll: &str) -> Scroll {
    create_temporary_config(prefix, &format!("[scroll]\n{scroll}")).scroll
}

#[test]
fn cursor_blinking_is_unset_unless_configured() {
    assert_eq!(Config::default().cursor.blinking, None);
    let unset: Config = toml::from_str("[cursor]\nshape = 'beam'\n").unwrap();
    assert_eq!(unset.cursor.blinking, None);
    let steady: Config = toml::from_str("[cursor]\nblinking = false\n").unwrap();
    assert_eq!(steady.cursor.blinking, Some(false));
    let blinking: Config = toml::from_str("[cursor]\nblinking = true\n").unwrap();
    assert_eq!(blinking.cursor.blinking, Some(true));
}

#[test]
fn paste_protection_is_on_unless_turned_off() {
    let config = Config::default();
    assert!(config.paste_protection);
    assert!(config.paste_bracketed_safe);
    let off: Config =
        toml::from_str("paste-protection = false\npaste-bracketed-safe = false\n")
            .unwrap();
    assert!(!off.paste_protection);
    assert!(!off.paste_bracketed_safe);
}

#[test]
fn test_shell_variants() {
    let with_args = create_temporary_config(
        "change-shell-and-editor",
        "shell = { program = \"/bin/fish\", args = [\"--hello\"] }",
    );
    assert_eq!(with_args.shell.program.as_deref(), Some("/bin/fish"));
    assert_eq!(with_args.shell.args, ["--hello"]);

    let empty = create_temporary_config(
        "change-shell-empty-program",
        "shell = { program = \"\", args = [\"--login\"] }",
    );
    assert_eq!(empty.shell.program, None);
    assert_eq!(empty.shell.args, ["--login"]);

    let no_args = create_temporary_config(
        "change-shell-and-editor-no-args",
        "shell = { program = \"/bin/fish\" }",
    );
    assert_eq!(no_args.shell.program.as_deref(), Some("/bin/fish"));
    assert!(no_args.shell.args.is_empty());
}

#[test]
fn test_scroll_values_are_kept_when_valid() {
    let scroll = scroll_config("scroll-valid", "multiplier = 5.0\ndivider = 2.0");
    assert_eq!((scroll.multiplier, scroll.divider), (5.0, 2.0));
}

#[test]
fn test_scroll_values_are_clamped() {
    let zero = scroll_config("scroll-zero", "multiplier = 0.0\ndivider = 0.0");
    assert_eq!((zero.multiplier, zero.divider), (0.01, 0.01));

    let neg = scroll_config("scroll-negative", "multiplier = -3.0\ndivider = -1.0");
    assert_eq!((neg.multiplier, neg.divider), (0.01, 0.01));

    let ext = scroll_config("scroll-extreme", "multiplier = 1e300\ndivider = 1e-320");
    assert_eq!((ext.multiplier, ext.divider), (10_000.0, 0.01));

    let inf = scroll_config("scroll-inf", "multiplier = inf\ndivider = -inf");
    assert_eq!((inf.multiplier, inf.divider), (10_000.0, 0.01));
}

#[test]
fn test_scroll_nan_falls_back_to_default() {
    let scroll = scroll_config("scroll-nan", "multiplier = nan\ndivider = nan");
    assert_eq!(scroll, Scroll::default());
}

#[test]
fn test_scroll_partial_table_keeps_other_default() {
    let div = scroll_config("scroll-partial-divider", "divider = 2.0");
    assert_eq!((div.multiplier, div.divider), (3.0, 2.0));

    let mul = scroll_config("scroll-partial-multiplier", "multiplier = 5.0");
    assert_eq!((mul.multiplier, mul.divider), (5.0, 1.0));
}
