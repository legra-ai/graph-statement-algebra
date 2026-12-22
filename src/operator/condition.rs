use crate::{
    PatternTerm,
    Variable,
};

/// A test a condition can make.
///
/// These are the tests whose meaning needs no expression language. Both come
/// from SPARQL: `bound` and `sameTerm`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Test<T> {
    /// The variable has a value.
    Bound(Variable),
    /// The two sides are the same term. Testing an unbound variable is an
    /// error.
    SameTerm(PatternTerm<T>, PatternTerm<T>),
}

/// A test, or its negation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ConditionAtom<T> {
    test: Test<T>,
    negated: bool,
}

impl<T> ConditionAtom<T> {
    /// Holds when the test is true.
    #[must_use]
    pub const fn holds(test: Test<T>) -> Self {
        Self {
            test,
            negated: false,
        }
    }

    /// Holds when the test is false. An error stays an error under negation, so
    /// a negated `sameTerm` of an unbound variable does not hold either.
    #[must_use]
    pub const fn fails(test: Test<T>) -> Self {
        Self {
            test,
            negated: true,
        }
    }

    /// The test.
    #[must_use]
    pub const fn test(&self) -> &Test<T> {
        &self.test
    }

    /// Whether the test is negated.
    #[must_use]
    pub const fn is_negated(&self) -> bool {
        self.negated
    }

    /// The variables the atom reads.
    pub fn variables(&self) -> impl Iterator<Item = &Variable> {
        let (first, second) = match &self.test {
            Test::Bound(variable) => (Some(variable), None),
            Test::SameTerm(left, right) => (left.variable(), right.variable()),
        };
        first.into_iter().chain(second)
    }
}

/// A condition needs at least one atom.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("a condition needs at least one atom")]
pub struct EmptyCondition;

/// A conjunction of atoms: a solution passes when every atom holds.
///
/// A condition is a flat list, so it cannot nest.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Condition<T> {
    atoms: Vec<ConditionAtom<T>>,
}

impl<T> Condition<T> {
    /// The conjunction of `atoms`.
    ///
    /// # Errors
    ///
    /// Returns [`EmptyCondition`] when `atoms` is empty.
    pub fn try_new(atoms: Vec<ConditionAtom<T>>) -> Result<Self, EmptyCondition> {
        if atoms.is_empty() {
            return Err(EmptyCondition);
        }
        Ok(Self { atoms })
    }

    /// The atoms.
    #[must_use]
    pub fn atoms(&self) -> &[ConditionAtom<T>] {
        &self.atoms
    }

    /// The variables the condition reads, repeats included.
    pub fn variables(&self) -> impl Iterator<Item = &Variable> {
        self.atoms.iter().flat_map(ConditionAtom::variables)
    }
}
