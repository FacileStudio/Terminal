mod scripts;

#[cfg(test)]
mod tests;
#[cfg(all(test, unix))]
mod zsh_pty_tests;
#[cfg(all(test, unix))]
mod zsh_tests;

use std::path::Path;

#[derive(Default)]
pub struct SpawnIntegration {
    pub env: Vec<(String, String)>,
    pub command: Option<(Option<String>, Vec<String>)>,
}

pub fn prepare(shell_program: Option<&str>, args: &[String]) -> SpawnIntegration {
    let program = resolved_shell(shell_program);
    let shell_name = shell_display_name(&program);
    let Some(dir) = scripts::integration_dir() else {
        return SpawnIntegration::default();
    };
    let mut env = env_pairs(
        &shell_name,
        dir,
        std::env::var("ZDOTDIR").ok(),
        std::env::var("XDG_DATA_DIRS").ok(),
    );
    env.push((
        "TERMINAL_SHELL_INTEGRATION".to_string(),
        dir.to_string_lossy().to_string(),
    ));
    let command = powershell_command(&shell_name, shell_program, &program, args);
    SpawnIntegration { env, command }
}

fn resolved_shell(shell_program: Option<&str>) -> String {
    match shell_program {
        Some(program) if !program.is_empty() => program.to_string(),
        #[cfg(not(target_os = "windows"))]
        _ => teletypewriter::default_shell_program(),
        #[cfg(target_os = "windows")]
        _ => String::from("powershell"),
    }
}

fn shell_display_name(program: &str) -> String {
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = name.to_ascii_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

fn env_pairs(
    shell_name: &str,
    dir: &Path,
    current_zdotdir: Option<String>,
    current_xdg_data_dirs: Option<String>,
) -> Vec<(String, String)> {
    match shell_name {
        "zsh" => {
            let mut envs = Vec::new();
            if let Some(old) = current_zdotdir {
                envs.push(("TERMINAL_ZSH_ZDOTDIR".to_string(), old));
            }
            envs.push((
                "ZDOTDIR".to_string(),
                dir.join("zsh").to_string_lossy().to_string(),
            ));
            envs
        }
        "fish" => fish_env_pairs(dir, current_xdg_data_dirs),
        _ => Vec::new(),
    }
}

fn fish_env_pairs(
    dir: &Path,
    current_xdg_data_dirs: Option<String>,
) -> Vec<(String, String)> {
    let data_dir = dir.join("data").to_string_lossy().to_string();
    let (restore, dirs) = match current_xdg_data_dirs {
        Some(existing) if !existing.is_empty() => {
            let dirs = format!("{data_dir}:{existing}");
            (existing, dirs)
        }
        _ => (
            String::new(),
            format!("{data_dir}:/usr/local/share:/usr/share"),
        ),
    };
    vec![
        ("TERMINAL_FISH_XDG_DATA_DIRS".to_string(), restore),
        ("XDG_DATA_DIRS".to_string(), dirs),
    ]
}

fn powershell_command(
    shell_name: &str,
    configured_program: Option<&str>,
    resolved_program: &str,
    args: &[String],
) -> Option<(Option<String>, Vec<String>)> {
    if shell_name != "powershell" && shell_name != "pwsh" {
        return None;
    }
    if !args.is_empty() {
        log::info!("shell integration skipped: PowerShell spawn has configured args");
        return None;
    }
    #[cfg(target_os = "windows")]
    let program = Some(resolved_program.to_string());
    #[cfg(not(target_os = "windows"))]
    let program = {
        let _ = resolved_program;
        configured_program.map(str::to_string)
    };
    Some((program, powershell_args()))
}

fn powershell_args() -> Vec<String> {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine as _;
    let utf16le: Vec<u8> = scripts::POWERSHELL_INTEGRATION
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    vec![
        "-NoExit".to_string(),
        "-EncodedCommand".to_string(),
        B64.encode(utf16le),
    ]
}
