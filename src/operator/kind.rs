use std::collections::BTreeSet;

use crate::{
    BasicGraphPattern,
    Condition,
    Projection,
    Slice,
    Variable,
};

/// One operator of a plan. Its inputs are held by the plan, not by the
/// operator.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Operator<T> {
    /// Matches triple patterns against a graph. No input.
    BasicGraphPattern(BasicGraphPattern<T>),
    /// Combines compatible solutions of two inputs.
    Join,
    /// Keeps every solution of the left input, extended by compatible
    /// solutions of the right input that pass the condition, where there are
    /// any.
    LeftJoin(Option<Condition<T>>),
    /// The solutions of both inputs.
    Union,
    /// The solutions of one input that pass the condition.
    Filter(Condition<T>),
    /// One input restricted to some variables.
    Project(Projection),
    /// One input without duplicate solutions.
    Distinct,
    /// A part of one input's sequence of solutions.
    Slice(Slice),
}

impl<T> Operator<T> {
    /// How many inputs the operator takes.
    #[must_use]
    pub const fn arity(&self) -> usize {
        match self {
            Self::BasicGraphPattern(_) => 0,
            Self::Filter(_) | Self::Project(_) | Self::Distinct | Self::Slice(_) => 1,
            Self::Join | Self::LeftJoin(_) | Self::Union => 2,
        }
    }

    /// The variables this operator can bind, given what each of its inputs can
    /// bind, left to right.
    pub(crate) fn bindable(&self, mut inputs: Vec<BTreeSet<Variable>>) -> BTreeSet<Variable> {
        let right = inputs.pop().unwrap_or_default();
        let left = inputs.pop();
        match (self, left) {
            (Self::BasicGraphPattern(pattern), _) => pattern.variables().cloned().collect(),
            (Self::Project(projection), _) => projection
                .variables()
                .iter()
                .filter(|variable| right.contains(*variable))
                .cloned()
                .collect(),
            (_, None) => right,
            (_, Some(mut left)) => {
                let mut right = right;
                if left.len() < right.len() {
                    std::mem::swap(&mut left, &mut right);
                }
                left.extend(right);
                left
            }
        }
    }
}
