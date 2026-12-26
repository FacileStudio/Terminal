use std::path::Path;

use super::scripts::{
    materialize, FISH_INTEGRATION, POWERSHELL_INTEGRATION, ZSH_ZSHENV,
};
use super::{env_pairs, powershell_args, powershell_command, shell_display_name};

#[test]
fn env_pairs_zsh_and_fish() {
    let dir = Path::new("/cache/rio/shell-integration-1.0.0");
    let zsh_dir = dir.join("zsh").to_string_lossy().to_string();
    let data_dir = dir.join("data").to_string_lossy().to_string();

    let zsh = env_pairs("zsh", dir, None, None);
    assert_eq!(zsh, vec![("ZDOTDIR".to_string(), zsh_dir.clone())]);

    let zsh = env_pairs("zsh", dir, Some("/home/u/.config/zsh".into()), None);
    assert_eq!(
        zsh[0],
        ("TERMINAL_ZSH_ZDOTDIR".to_string(), "/home/u/.config/zsh".to_string())
    );
    assert_eq!(zsh[1], ("ZDOTDIR".to_string(), zsh_dir));

    let fish = env_pairs("fish", dir, None, Some("/usr/share".into()));
    assert_eq!(
        fish,
        vec![
            ("TERMINAL_FISH_XDG_DATA_DIRS".to_string(), "/usr/share".to_string()),
            ("XDG_DATA_DIRS".to_string(), format!("{data_dir}:/usr/share")),
        ]
    );
}

#[test]
fn env_pairs_defaults_and_unsupported_shells() {
    let dir = Path::new("/cache/rio/shell-integration-1.0.0");
    let fish = env_pairs("fish", dir, None, None);
    assert_eq!(
        fish[0],
        ("TERMINAL_FISH_XDG_DATA_DIRS".to_string(), String::new())
    );
    assert!(fish[1].1.ends_with(":/usr/local/share:/usr/share"));

    assert!(env_pairs("bash", dir, None, None).is_empty());
    assert!(env_pairs("powershell", dir, None, None).is_empty());
    assert!(env_pairs("nu", dir, None, None).is_empty());
    assert!(env_pairs("", dir, None, None).is_empty());
}

#[test]
fn shell_names_normalize_across_platforms() {
    assert_eq!(shell_display_name("/usr/local/bin/fish"), "fish");
    assert_eq!(shell_display_name("zsh"), "zsh");
    assert_eq!(
        shell_display_name("C:\\Program Files\\PowerShell\\7\\pwsh.exe"),
        "pwsh"
    );
    assert_eq!(
        shell_display_name(
            "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe"
        ),
        "powershell"
    );
    assert_eq!(shell_display_name("PWSH.EXE"), "pwsh");
}

#[test]
fn powershell_invocation_carries_the_script_inline() {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine as _;

    let args = powershell_args();
    assert_eq!(args[0], "-NoExit");
    assert_eq!(args[1], "-EncodedCommand");

    let bytes = B64.decode(&args[2]).unwrap();
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    assert_eq!(String::from_utf16(&units).unwrap(), POWERSHELL_INTEGRATION);
}

#[test]
fn powershell_command_scope() {
    assert!(
        powershell_command("pwsh", Some("pwsh"), "pwsh", &["-NoLogo".into()]).is_none()
    );
    assert!(powershell_command("zsh", Some("zsh"), "zsh", &[]).is_none());

    let (program, args) =
        powershell_command("pwsh", Some("pwsh"), "pwsh", &[]).unwrap();
    assert_eq!(program.as_deref(), Some("pwsh"));
    assert_eq!(args[1], "-EncodedCommand");
}

#[cfg(unix)]
#[test]
fn fish_integration_emits_a_cwd_report_and_restores_env() {
    let base =
        std::env::temp_dir().join(format!("rio-si-fish-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    materialize(&base).unwrap();
    let config_home = base.join("empty-config-home");
    std::fs::create_dir_all(&config_home).unwrap();

    let Ok(output) = std::process::Command::new("fish")
        .args(["-ic", "echo TERMINAL_XDG=$XDG_DATA_DIRS"])
        .env("XDG_DATA_DIRS", base.join("data"))
        .env("TERMINAL_FISH_XDG_DATA_DIRS", "/usr/share")
        .env("XDG_CONFIG_HOME", &config_home)
        .output()
    else {
        return;
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("\x1b]7;kitty-shell-cwd://"),
        "no OSC 7 in fish output; stdout: {stdout:?}, stderr: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("TERMINAL_XDG=/usr/share"),
        "XDG_DATA_DIRS not restored; stdout: {stdout:?}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn materialize_writes_scripts_idempotently() {
    let base = std::env::temp_dir()
        .join(format!("rio-shell-integration-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);

    materialize(&base).unwrap();
    let zshenv = base.join("zsh").join(".zshenv");
    let fish = base
        .join("data")
        .join("fish")
        .join("vendor_conf.d")
        .join("rio.fish");
    assert_eq!(std::fs::read_to_string(&zshenv).unwrap(), ZSH_ZSHENV);
    assert!(base.join("zsh").join("rio-integration.zsh").exists());
    assert_eq!(std::fs::read_to_string(&fish).unwrap(), FISH_INTEGRATION);
    assert!(base.join("powershell").join("rio.ps1").exists());

    materialize(&base).unwrap();
    assert_eq!(std::fs::read_to_string(&zshenv).unwrap(), ZSH_ZSHENV);

    let _ = std::fs::remove_dir_all(&base);
}
