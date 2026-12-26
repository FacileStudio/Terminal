use log::warn;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Scroll {
    #[serde(
        default = "default_scroll_multiplier",
        deserialize_with = "deserialize_scroll_multiplier"
    )]
    pub multiplier: f64,
    #[serde(
        default = "default_scroll_divider",
        deserialize_with = "deserialize_scroll_divider"
    )]
    pub divider: f64,
}

fn default_scroll_multiplier() -> f64 {
    Scroll::default().multiplier
}

fn default_scroll_divider() -> f64 {
    Scroll::default().divider
}

fn sanitize_scroll_factor(name: &str, value: f64, default: f64) -> f64 {
    let sanitized = if value.is_nan() {
        default
    } else {
        value.clamp(0.01, 10_000.0)
    };
    if sanitized != value {
        warn!("scroll.{name} = {value} is out of range, using {sanitized}");
    }
    sanitized
}

fn deserialize_scroll_multiplier<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let multiplier = f64::deserialize(deserializer)?;
    Ok(sanitize_scroll_factor(
        "multiplier",
        multiplier,
        default_scroll_multiplier(),
    ))
}

fn deserialize_scroll_divider<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let divider = f64::deserialize(deserializer)?;
    Ok(sanitize_scroll_factor(
        "divider",
        divider,
        default_scroll_divider(),
    ))
}

impl Default for Scroll {
    fn default() -> Scroll {
        Scroll {
            multiplier: 3.0,
            divider: 1.0,
        }
    }
}
