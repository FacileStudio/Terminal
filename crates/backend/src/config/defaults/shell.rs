use crate::config::Shell;

#[inline]
pub fn default_shell() -> Shell {
    Shell {
        program: None,
        args: vec![String::from("--login")],
    }
}

#[inline]
pub fn default_use_fork() -> bool {
    !cfg!(target_os = "macos")
}

#[inline]
pub fn default_working_dir() -> Option<String> {
    None
}

#[inline]
pub fn default_editor() -> Shell {
    Shell {
        program: Some(String::from("vi")),
        args: vec![],
    }
}

#[inline]
pub fn default_log_level() -> String {
    String::from("OFF")
}

#[inline]
pub fn default_theme() -> String {
    String::from("")
}

pub fn default_config_file_content() -> String {
    String::from(
        "# See the full configuration reference: https://terminal.com/docs/config\n",
    )
}
