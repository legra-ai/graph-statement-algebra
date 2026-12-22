use std::collections::HashSet;

use crate::Variable;

/// The variables a projection keeps, in order and without repeats.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct Projection {
    variables: Vec<Variable>,
}

impl Projection {
    /// Keeps the first occurrence of each variable.
    #[must_use]
    pub fn new(variables: impl IntoIterator<Item = Variable>) -> Self {
        let mut seen = HashSet::new();
        Self {
            variables: variables
                .into_iter()
                .filter(|variable| seen.insert(variable.clone()))
                .collect(),
        }
    }

    /// The kept variables, in order.
    #[must_use]
    pub fn variables(&self) -> &[Variable] {
        &self.variables
    }
}
