use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Margin {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Margin {
    pub fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self { top, right, bottom, left }
    }

    pub fn all(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    pub fn from_css_values(values: &[f32]) -> Result<Self, String> {
        match values.len() {
            1 => Ok(Self::all(values[0])),
            2 => Ok(Self::new(values[0], values[1], values[0], values[1])),
            4 => Ok(Self::new(values[0], values[1], values[2], values[3])),
            _ => Err(format!(
                "Invalid margin format: expected 1, 2, or 4 values, got {}",
                values.len()
            )),
        }
    }
}

impl Default for Margin {
    fn default() -> Self {
        Self::all(10.0)
    }
}

impl<'de> Deserialize<'de> for Margin {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let values: Vec<f32> = Vec::deserialize(deserializer)?;
        Self::from_css_values(&values).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Config {
        margin: Margin,
    }

    #[test]
    fn test_margin_all_and_default() {
        let margin = Margin::all(10.0);
        assert_eq!(margin, Margin::new(10.0, 10.0, 10.0, 10.0));
        assert_eq!(Margin::default(), Margin::new(10.0, 10.0, 10.0, 10.0));
    }

    #[test]
    fn test_margin_from_css_values() {
        assert_eq!(Margin::from_css_values(&[10.0]).unwrap(), Margin::all(10.0));
        assert_eq!(
            Margin::from_css_values(&[10.0, 5.0]).unwrap(),
            Margin::new(10.0, 5.0, 10.0, 5.0)
        );
        assert_eq!(
            Margin::from_css_values(&[10.0, 5.0, 15.0, 20.0]).unwrap(),
            Margin::new(10.0, 5.0, 15.0, 20.0)
        );

        let err = Margin::from_css_values(&[10.0, 5.0, 15.0]).unwrap_err();
        assert_eq!(err, "Invalid margin format: expected 1, 2, or 4 values, got 3");
    }

    #[test]
    fn test_margin_deserialize() {
        let single: Config = toml::from_str("margin = [10]").unwrap();
        assert_eq!(single.margin, Margin::all(10.0));

        let two: Config = toml::from_str("margin = [10, 5]").unwrap();
        assert_eq!(two.margin, Margin::new(10.0, 5.0, 10.0, 5.0));

        let four: Config = toml::from_str("margin = [10, 5, 15, 20]").unwrap();
        assert_eq!(four.margin, Margin::new(10.0, 5.0, 15.0, 20.0));

        let invalid: Result<Config, _> = toml::from_str("margin = [10, 5, 15]");
        assert!(invalid.is_err());
    }
}
