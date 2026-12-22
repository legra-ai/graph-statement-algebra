use std::fmt;
use std::str::FromStr;

/// The name of a variable, without any sigil of a source language.
///
/// The algebra only asks that a name is not empty and holds no white space or
/// control characters. Stricter rules belong to the language a plan is
/// translated from.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Variable(String);

/// Why a text cannot name a variable.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum VariableError {
    /// The name is empty.
    #[error("a variable name cannot be empty")]
    Empty,
    /// The name holds white space or a control character.
    #[error("{character:?} cannot be part of a variable name")]
    Character {
        /// The rejected character.
        character: char,
    },
}

impl Variable {
    /// Validates `name`.
    ///
    /// # Errors
    ///
    /// Returns [`VariableError`] when the name is empty or holds white space or
    /// a control character.
    pub fn try_new(name: impl Into<String>) -> Result<Self, VariableError> {
        let name = name.into();
        if name.is_empty() {
            return Err(VariableError::Empty);
        }
        if let Some(character) = name
            .chars()
            .find(|character| character.is_whitespace() || character.is_control())
        {
            return Err(VariableError::Character { character });
        }
        Ok(Self(name))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Variable {
    type Err = VariableError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::try_new(name)
    }
}

impl fmt::Display for Variable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
