use super::create_temporary_config;
#[cfg(target_os = "macos")]
use crate::config::{navigation, renderer, window};

#[test]
#[cfg(target_os = "macos")]
fn test_platform_specific_env_vars() {
    let mut result = create_temporary_config(
        "platform-env-vars",
        r#"
            env-vars = ["GLOBAL=value", "FOO=bar"]
            [platform]
            macos.env-vars = ["MACOS_ONLY=yes", "PLATFORM_VAR=macos"]
        "#,
    );
    result.overwrite_based_on_platform();
    assert_eq!(result.env_vars.len(), 4);
    assert!(result.env_vars.contains(&String::from("GLOBAL=value")));
    assert!(result.env_vars.contains(&String::from("FOO=bar")));
    assert!(result.env_vars.contains(&String::from("MACOS_ONLY=yes")));
    assert!(result.env_vars.contains(&String::from("PLATFORM_VAR=macos")));
}

#[test]
#[cfg(target_os = "linux")]
fn test_platform_specific_env_vars_linux() {
    let mut result = create_temporary_config(
        "platform-env-vars-linux",
        "env-vars = [\"GLOBAL=value\"]\n[platform]\nlinux.env-vars = [\"LINUX_ONLY=yes\"]",
    );
    result.overwrite_based_on_platform();
    assert_eq!(result.env_vars.len(), 2);
    assert!(result.env_vars.contains(&String::from("GLOBAL=value")));
    assert!(result.env_vars.contains(&String::from("LINUX_ONLY=yes")));
}

#[test]
#[cfg(target_os = "macos")]
fn test_platform_window_and_shell_merge() {
    let mut win = create_temporary_config(
        "platform-window-merge",
        "[window]\nwidth = 800\nheight = 600\nopacity = 0.75\nblur = true\n[platform]\nmacos.window.mode = \"Maximized\"",
    );
    win.overwrite_based_on_platform();
    assert_eq!(win.window.mode, window::WindowMode::Maximized);
    assert_eq!((win.window.width, win.window.height, win.window.opacity), (800, 600, 0.75));
    assert!(win.window.blur.is_enabled());

    let mut sh = create_temporary_config(
        "platform-shell-replace",
        "shell = { program = \"/bin/bash\", args = [\"--login\"] }\n[platform]\nmacos.shell = { program = \"/bin/zsh\", args = [\"-l\"] }",
    );
    sh.overwrite_based_on_platform();
    assert_eq!(sh.shell.program.as_deref(), Some("/bin/zsh"));
    assert_eq!(sh.shell.args, vec!["-l"]);
}

#[test]
#[cfg(target_os = "macos")]
fn test_platform_renderer_navigation_and_theme_merge() {
    let mut ren = create_temporary_config(
        "platform-renderer-merge",
        "[renderer]\nperformance = \"High\"\ndisable-unfocused-render = true\n[platform]\nmacos.renderer.backend = \"Metal\"",
    );
    ren.overwrite_based_on_platform();
    assert_eq!(ren.renderer.backend, renderer::Backend::Metal);
    assert!(ren.renderer.disable_unfocused_render);

    let mut nav = create_temporary_config(
        "platform-navigation-merge",
        "[navigation]\nmode = \"Tab\"\nclickable = true\n[platform]\nmacos.navigation.mode = \"NativeTab\"",
    );
    nav.overwrite_based_on_platform();
    assert_eq!(nav.navigation.mode, navigation::NavigationMode::NativeTab);
    assert!(nav.navigation.clickable);

    let mut theme = create_temporary_config(
        "platform-theme-override",
        "theme = \"default-theme\"\n[platform]\nmacos.theme = \"macos-specific-theme\"",
    );
    theme.overwrite_based_on_platform();
    assert_eq!(theme.theme, "macos-specific-theme");
}

#[cfg(target_os = "macos")]
const COMPLEX_PLATFORM_TOML: &str = r#"
env-vars = ["GLOBAL=1"]
theme = "default"
[window]
width = 1024
height = 768
opacity = 0.9
blur = false
[renderer]
performance = "Low"
disable-unfocused-render = false
[navigation]
mode = "Tab"
clickable = false
shell = { program = "/bin/sh", args = ["-c"] }
[platform]
macos.env-vars = ["MACOS=1"]
macos.theme = "macos-theme"
macos.window.opacity = 1.0
macos.window.blur = true
macos.renderer.performance = "High"
macos.navigation.clickable = true
macos.shell = { program = "/bin/zsh", args = ["--login"] }
"#;

#[test]
#[cfg(target_os = "macos")]
fn test_platform_complex_merge() {
    let mut result = create_temporary_config("platform-complex-merge", COMPLEX_PLATFORM_TOML);
    result.overwrite_based_on_platform();
    assert!(result.env_vars.contains(&String::from("GLOBAL=1")));
    assert!(result.env_vars.contains(&String::from("MACOS=1")));
    assert_eq!(result.theme, "macos-theme");
    assert_eq!((result.window.opacity, result.window.width, result.window.height), (1.0, 1024, 768));
    assert!(result.window.blur.is_enabled());
    assert!(!result.renderer.disable_unfocused_render);
    assert!(result.navigation.clickable);
    assert_eq!(result.navigation.mode, navigation::NavigationMode::Tab);
    assert_eq!(result.shell.program.as_deref(), Some("/bin/zsh"));
    assert_eq!(result.shell.args, vec!["--login"]);
}

#[test]
fn test_multiple_platform_configs_dont_interfere() {
    let result = create_temporary_config(
        "multi-platform",
        "env-vars = [\"GLOBAL=1\"]\n[platform]\nlinux.env-vars = [\"LINUX=1\"]\nwindows.env-vars = [\"WINDOWS=1\"]\nmacos.env-vars = [\"MACOS=1\"]",
    );
    assert_eq!(result.env_vars.len(), 1);
    assert!(result.env_vars.contains(&String::from("GLOBAL=1")));
}
