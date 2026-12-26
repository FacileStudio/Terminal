use crate::config::colors::hex_to_color_arr;
use crate::config::navigation::{Navigation, NavigationMode};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq)]
struct Root {
    #[serde(default = "Navigation::default")]
    navigation: Navigation,
}

#[test]
fn chrome_band_follows_padding_contract() {
    let mut nav = Navigation {
        mode: NavigationMode::Tab,
        hide_if_single: true,
        ..Navigation::default()
    };

    assert!(nav.island_visible(2));
    assert!(nav.chrome_band_reserved(2));
    assert!(!nav.island_visible(1));
    assert_eq!(nav.chrome_band_reserved(1), cfg!(target_os = "macos"));

    nav.mode = NavigationMode::Plain;
    assert!(!nav.island_visible(1));
    assert!(!nav.chrome_band_reserved(1));
    assert!(!nav.chrome_band_reserved(2));

    #[cfg(target_os = "macos")]
    {
        nav.mode = NavigationMode::NativeTab;
        assert!(!nav.chrome_band_reserved(1));
        assert!(!nav.chrome_band_reserved(2));
    }
}

#[test]
fn hide_if_single_platform_default() {
    let decoded = toml::from_str::<Root>("[navigation]\nmode = 'Tab'\n").unwrap();
    assert_eq!(decoded.navigation.hide_if_single, cfg!(target_os = "macos"));
    assert_eq!(decoded.navigation.island_visible(1), !cfg!(target_os = "macos"));
    assert_eq!(Navigation::default().island_visible(1), !cfg!(target_os = "macos"));
    assert!(decoded.navigation.island_visible(2));
}

#[test]
fn hide_if_single_explicit_override() {
    let on = toml::from_str::<Root>("[navigation]\nmode = 'Tab'\nhide-if-single = true\n").unwrap();
    assert!(on.navigation.hide_if_single);
    assert!(!on.navigation.island_visible(1));
    assert!(on.navigation.island_visible(2));

    let off =
        toml::from_str::<Root>("[navigation]\nmode = 'Tab'\nhide-if-single = false\n").unwrap();
    assert!(!off.navigation.hide_if_single);
    assert!(off.navigation.island_visible(1));
}

#[test]
fn test_plain() {
    let content = r#"
        [navigation]
        mode = 'Plain'
    "#;

    let decoded = toml::from_str::<Root>(content).unwrap();
    assert_eq!(decoded.navigation.mode, NavigationMode::Plain);
    assert!(!decoded.navigation.clickable);
    assert!(decoded.navigation.color_automation.is_empty());
}

#[test]
fn test_tab() {
    let content = r#"
        [navigation]
        mode = 'Tab'
    "#;

    let decoded = toml::from_str::<Root>(content).unwrap();
    assert_eq!(decoded.navigation.mode, NavigationMode::Tab);
    assert!(!decoded.navigation.clickable);
    assert!(decoded.navigation.color_automation.is_empty());
}

#[test]
fn test_color_automation() {
    let content = r#"
        [navigation]
        mode = 'Tab'
        color-automation = [
            { program = 'vim', color = '#333333' }
        ]
    "#;

    let decoded = toml::from_str::<Root>(content).unwrap();
    assert_eq!(decoded.navigation.mode, NavigationMode::Tab);
    assert!(!decoded.navigation.clickable);
    assert_eq!(decoded.navigation.color_automation[0].program, "vim");
    assert_eq!(decoded.navigation.color_automation[0].path, "");
    assert_eq!(decoded.navigation.color_automation[0].color, hex_to_color_arr("#333333"));
}

#[test]
fn test_color_automation_arr() {
    let content = r#"
        [navigation]
        mode = 'Tab'
        color-automation = [
            { program = 'ssh', color = '#F1F1F1' },
            { program = 'tmux', color = '#333333' },
            { path = '/home', color = '#ffffff' },
            { program = 'nvim', path = '/usr', color = '#00b952' },
        ]
    "#;

    let decoded = toml::from_str::<Root>(content).unwrap();
    assert_eq!(decoded.navigation.mode, NavigationMode::Tab);
    assert!(!decoded.navigation.clickable);

    let expected = [
        ("ssh", "", "#F1F1F1"),
        ("tmux", "", "#333333"),
        ("", "/home", "#ffffff"),
        ("nvim", "/usr", "#00b952"),
    ];
    for (entry, (program, path, color)) in
        decoded.navigation.color_automation.iter().zip(expected)
    {
        assert_eq!(entry.program, program);
        assert_eq!(entry.path, path);
        assert_eq!(entry.color, hex_to_color_arr(color));
    }
}
