use crate::ansi::CursorShape;

#[inline]
pub fn default_bool_true() -> bool {
    true
}

#[inline]
pub fn default_cursor() -> CursorShape {
    CursorShape::default()
}

#[inline]
pub fn default_cursor_interval() -> u64 {
    800
}

#[inline]
pub fn default_scrollback_history_limit() -> usize {
    10_000
}

#[inline]
pub fn default_option_as_alt() -> String {
    String::from("none")
}

#[inline]
pub fn default_disable_ctlseqs_alt() -> bool {
    cfg!(target_os = "macos")
}

#[inline]
pub fn default_ime_cursor_positioning() -> bool {
    true
}

#[inline]
pub fn default_forward_to_ime_modifier_mask() -> Vec<String> {
    vec![
        String::from("shift"),
        String::from("ctrl"),
        String::from("alt"),
        String::from("super"),
    ]
}
