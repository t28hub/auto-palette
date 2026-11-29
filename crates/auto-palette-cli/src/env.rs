use std::env;

/// The environment variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Env {
    pub colorterm: Option<String>,
    pub no_color: Option<String>,
}

impl Env {
    /// Initializes the environment variables.
    ///
    /// # Returns
    /// The environment variables.
    #[must_use]
    pub fn init() -> Self {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Reads the environment variables through a lookup.
    ///
    /// # Arguments
    /// * `lookup` - The value of a variable by name, or `None` if it is not set.
    ///
    /// # Returns
    /// The environment variables.
    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            colorterm: lookup("COLORTERM"),
            no_color: lookup("NO_COLOR"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_lookup() {
        // Arrange
        let lookup = |name: &str| match name {
            "COLORTERM" => Some("truecolor".to_string()),
            "NO_COLOR" => Some("1".to_string()),
            _ => None,
        };

        // Act
        let actual = Env::from_lookup(lookup);

        // Assert
        assert_eq!(
            actual,
            Env {
                colorterm: Some("truecolor".to_string()),
                no_color: Some("1".to_string()),
            }
        );
    }
}
