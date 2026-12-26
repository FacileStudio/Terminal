use super::KeyBinding;
use terminal_backend::config::keyboard::Keyboard as ConfigKeyboard;

#[cfg(all(target_os = "macos", not(test)))]
pub fn platform_key_bindings(
    use_navigation_key_bindings: bool,
    use_splits: bool,
    config_keyboard: ConfigKeyboard,
) -> Vec<KeyBinding> {
    super::platform_macos::macos_key_bindings(
        use_navigation_key_bindings,
        use_splits,
        config_keyboard,
    )
}

#[cfg(not(any(target_os = "macos", target_os = "windows", test)))]
pub fn platform_key_bindings(
    use_navigation_key_bindings: bool,
    use_splits: bool,
    _: ConfigKeyboard,
) -> Vec<KeyBinding> {
    super::platform_unix::unix_key_bindings(use_navigation_key_bindings, use_splits)
}

#[cfg(all(target_os = "windows", not(test)))]
pub fn platform_key_bindings(
    use_navigation_key_bindings: bool,
    use_splits: bool,
    _: ConfigKeyboard,
) -> Vec<KeyBinding> {
    super::platform_windows::windows_key_bindings(use_navigation_key_bindings, use_splits)
}

#[cfg(test)]
pub fn platform_key_bindings(_: bool, _: bool, _: ConfigKeyboard) -> Vec<KeyBinding> {
    vec![]
}
