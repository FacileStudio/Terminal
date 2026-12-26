mod margin;

pub use margin::Margin;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Panel {
    #[serde(default = "default_panel_margin")]
    pub margin: Margin,
    #[serde(default = "default_panel_padding")]
    pub padding: Margin,
    #[serde(default, rename = "row-gap")]
    pub row_gap: f32,
    #[serde(default, rename = "column-gap")]
    pub column_gap: f32,
    #[serde(default = "default_border_width", rename = "border-width")]
    pub border_width: f32,
    #[serde(default, rename = "border-radius")]
    pub border_radius: f32,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            margin: default_panel_margin(),
            padding: default_panel_padding(),
            row_gap: 0.0,
            column_gap: 0.0,
            border_width: default_border_width(),
            border_radius: 0.0,
        }
    }
}

#[inline]
fn default_panel_margin() -> Margin {
    Margin::all(2.0)
}

#[inline]
fn default_panel_padding() -> Margin {
    Margin::all(5.0)
}

#[inline]
fn default_border_width() -> f32 {
    2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Config {
        panel: Panel,
    }

    #[test]
    fn test_panel_default() {
        let panel = Panel::default();
        assert_eq!(panel.margin, Margin::all(2.0));
        assert_eq!(panel.row_gap, 0.0);
        assert_eq!(panel.column_gap, 0.0);
        assert_eq!(panel.border_width, 2.0);
        assert_eq!(panel.border_radius, 0.0);
    }

    #[test]
    fn test_panel_deserialize_full() {
        let toml_str = r#"
            [panel]
            margin = [8]
            row-gap = 2
            column-gap = 3
        "#;

        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.panel.margin, Margin::all(8.0));
        assert_eq!(config.panel.row_gap, 2.0);
        assert_eq!(config.panel.column_gap, 3.0);
    }

    #[test]
    fn test_panel_margin_is_inner_spacing() {
        let toml_str = r#"
            [panel]
            margin = [10, 5]
            row-gap = 0
            column-gap = 0
        "#;

        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.panel.margin, Margin::new(10.0, 5.0, 10.0, 5.0));
        assert_eq!(config.panel.row_gap, 0.0);
        assert_eq!(config.panel.column_gap, 0.0);
    }

    #[test]
    fn test_panel_with_gaps() {
        let toml_str = r#"
            [panel]
            margin = [5]
            row-gap = 10
            column-gap = 15
        "#;

        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.panel.margin, Margin::all(5.0));
        assert_eq!(config.panel.row_gap, 10.0);
        assert_eq!(config.panel.column_gap, 15.0);
    }
}
