use crate::config::colors::{hex_to_color_arr, hex_to_color_wgpu, Colors};
use crate::config::theme::Theme;
use std::path::PathBuf;

pub fn palette_file_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PALETTE_FILE") {
        if !path.is_empty() {
            return Some(PathBuf::from(path));
        }
    }
    let home = dirs::home_dir()?;
    let xdg_base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    let primary = xdg_base.join("palette").join("config.yml");
    if primary.exists() {
        return Some(primary);
    }
    Some(home.join(".palette.yml"))
}

fn strip_quotes(raw: &str) -> &str {
    raw.trim().trim_matches('\'').trim_matches('"').trim()
}

fn apply_scalar_color(colors: &mut Colors, key: &str, val: &str) -> bool {
    if key == "palette" {
        return true;
    }
    if !val.starts_with('#') {
        return false;
    }
    match key {
        "background" => {
            colors.background = (hex_to_color_arr(val), hex_to_color_wgpu(val))
        }
        "foreground" => colors.foreground = hex_to_color_arr(val),
        "cursor" | "cursor-color" => colors.cursor = hex_to_color_arr(val),
        _ => {}
    }
    false
}

fn apply_palette_entry(colors: &mut Colors, idx: usize, hex: &str) {
    let arr = hex_to_color_arr(hex);
    match idx {
        0 => colors.black = arr,
        1 => colors.red = arr,
        2 => colors.green = arr,
        3 => colors.yellow = arr,
        4 => colors.blue = arr,
        5 => colors.magenta = arr,
        6 => colors.cyan = arr,
        7 => colors.white = arr,
        8 => colors.light_black = arr,
        9 => colors.light_red = arr,
        10 => colors.light_green = arr,
        11 => colors.light_yellow = arr,
        12 => colors.light_blue = arr,
        13 => colors.light_magenta = arr,
        14 => colors.light_cyan = arr,
        15 => colors.light_white = arr,
        _ => {}
    }
}

fn parse_palette_line<'a>(
    line: &'a str,
    colors: &mut Colors,
    entries: &mut Vec<&'a str>,
    in_palette: &mut bool,
) {
    if let Some(rest) = line.strip_prefix('-') {
        let hex = strip_quotes(rest);
        if *in_palette && hex.starts_with('#') {
            entries.push(hex);
        }
        return;
    }
    *in_palette = line
        .split_once(':')
        .map(|(k, v)| apply_scalar_color(colors, k.trim(), strip_quotes(v)))
        .unwrap_or(false);
}

pub fn parse_palette_yaml(content: &str) -> Result<Theme, String> {
    let mut colors = Colors::default();
    let mut palette_entries: Vec<&str> = Vec::with_capacity(16);
    let mut in_palette = false;

    for line in content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        parse_palette_line(line, &mut colors, &mut palette_entries, &mut in_palette);
    }

    if palette_entries.is_empty() {
        return Err(String::from("palette file contains no palette entries"));
    }

    for (idx, hex) in palette_entries.iter().take(16).enumerate() {
        apply_palette_entry(&mut colors, idx, hex);
    }

    Ok(Theme { colors })
}

pub fn load_palette_theme() -> Result<Theme, String> {
    let path = palette_file_path()
        .ok_or_else(|| String::from("could not resolve home directory for palette"))?;
    let content = std::fs::read_to_string(&path)
        .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
    parse_palette_yaml(&content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_palette_yaml() {
        let sample = "\
background: '#101418'
foreground: '#e3e2e3'
cursor: '#6ab8b8'
palette:
    - '#1c2026'
    - '#7ab2d5'
    - '#6ab8b8'
    - '#86afdc'
    - '#95abe0'
    - '#c0aa5a'
    - '#aaa5df'
    - '#c7c6c7'
    - '#696d74'
    - '#acdeff'
    - '#96e5e4'
    - '#bbdaff'
    - '#c8d7ff'
    - '#eed681'
    - '#d8d2ff'
    - '#f9f6f5'
";
        let theme = parse_palette_yaml(sample).expect("valid palette yaml");
        assert_eq!(theme.colors.background.0, hex_to_color_arr("#101418"));
        assert_eq!(theme.colors.foreground, hex_to_color_arr("#e3e2e3"));
        assert_eq!(theme.colors.cursor, hex_to_color_arr("#6ab8b8"));
        assert_eq!(theme.colors.black, hex_to_color_arr("#1c2026"));
        assert_eq!(theme.colors.light_white, hex_to_color_arr("#f9f6f5"));
    }
}
