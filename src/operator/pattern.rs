use crate::Variable;

/// One position of a triple pattern: a variable, or a constant term of type
/// `T` chosen by the caller.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum PatternTerm<T> {
    /// A variable to be bound.
    Variable(Variable),
    /// A term that must match as it is.
    Term(T),
}

impl<T> PatternTerm<T> {
    /// The variable, if this position holds one.
    #[must_use]
    pub const fn variable(&self) -> Option<&Variable> {
        match self {
            Self::Variable(variable) => Some(variable),
            Self::Term(_) => None,
        }
    }
}

impl<T> From<Variable> for PatternTerm<T> {
    fn from(variable: Variable) -> Self {
        Self::Variable(variable)
    }
}

/// A triple in which any position may be a variable.
///
/// A blank node in a source pattern acts as a variable, so a translation
/// should give it a [`PatternTerm::Variable`] with a fresh name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TriplePattern<T> {
    subject: PatternTerm<T>,
    predicate: PatternTerm<T>,
    object: PatternTerm<T>,
}

impl<T> TriplePattern<T> {
    /// A pattern over the three positions.
    #[must_use]
    pub const fn new(
        subject: PatternTerm<T>,
        predicate: PatternTerm<T>,
        object: PatternTerm<T>,
    ) -> Self {
        Self {
            subject,
            predicate,
            object,
        }
    }

    /// The subject position.
    #[must_use]
    pub const fn subject(&self) -> &PatternTerm<T> {
        &self.subject
    }

    /// The predicate position.
    #[must_use]
    pub const fn predicate(&self) -> &PatternTerm<T> {
        &self.predicate
    }

    /// The object position.
    #[must_use]
    pub const fn object(&self) -> &PatternTerm<T> {
        &self.object
    }

    /// The variables of the pattern, in position order. A variable used twice
    /// appears twice.
    pub fn variables(&self) -> impl Iterator<Item = &Variable> {
        [&self.subject, &self.predicate, &self.object]
            .into_iter()
            .filter_map(PatternTerm::variable)
    }
}

/// A basic graph pattern: triple patterns that must all match.
///
/// The empty pattern matches once and binds nothing.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BasicGraphPattern<T> {
    triples: Vec<TriplePattern<T>>,
}

impl<T> BasicGraphPattern<T> {
    /// A pattern of the given triples.
    #[must_use]
    pub const fn new(triples: Vec<TriplePattern<T>>) -> Self {
        Self { triples }
    }

    /// The triple patterns.
    #[must_use]
    pub fn triples(&self) -> &[TriplePattern<T>] {
        &self.triples
    }

    /// The variables of all triple patterns, repeats included.
    pub fn variables(&self) -> impl Iterator<Item = &Variable> {
        self.triples.iter().flat_map(TriplePattern::variables)
    }
}

impl<T> Default for BasicGraphPattern<T> {
    /// The empty pattern.
    fn default() -> Self {
        Self::new(Vec::new())
    }
}
