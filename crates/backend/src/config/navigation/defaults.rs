#[inline]
pub fn default_unfocused_split_opacity() -> f32 {
    0.7
}

/// macOS hides the strip for a lone tab; Linux/Windows keep it as a centred title.
#[inline]
pub fn default_hide_if_single() -> bool {
    cfg!(target_os = "macos")
}

#[inline]
pub fn default_max_tab_width() -> f32 {
    240.0
}

/// Clamp `max_tab_width` to `[80.0, 280.0]`.
#[inline]
pub fn clamp_max_tab_width(v: f32) -> f32 {
    if !v.is_finite() {
        return default_max_tab_width();
    }
    v.clamp(80.0, 280.0)
}

/// Clamp `unfocused_split_opacity` to `[0.15, 1.0]`.
#[inline]
pub fn clamp_unfocused_split_opacity(v: f32) -> f32 {
    v.clamp(0.15, 1.0)
}
