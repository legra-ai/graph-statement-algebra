use std::collections::BTreeSet;

use crate::{
    Operator,
    Plan,
    Variable,
};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Node<T> {
    pub(super) operator: Operator<T>,
    /// The index of the first node of this subtree.
    pub(super) first: usize,
}

/// A node of a plan: an operator together with its inputs.
#[derive(Debug)]
pub struct NodeRef<'a, T> {
    plan: &'a Plan<T>,
    index: usize,
}

impl<T> Clone for NodeRef<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for NodeRef<'_, T> {}

impl<'a, T> NodeRef<'a, T> {
    pub(super) const fn new(plan: &'a Plan<T>, index: usize) -> Self {
        Self { plan, index }
    }

    /// The operator of this node.
    #[must_use]
    pub fn operator(self) -> &'a Operator<T> {
        &self.plan.node_at(self.index).operator
    }

    /// The inputs, left to right.
    #[must_use]
    pub fn inputs(self) -> impl DoubleEndedIterator<Item = Self> {
        // The right input ends just before its parent, and the left input ends
        // just before the right input starts.
        let arity = self.operator().arity();
        let right = (arity > 0).then(|| Self::new(self.plan, self.index - 1));
        let left = right
            .filter(|_| arity > 1)
            .map(|right| Self::new(self.plan, self.plan.node_at(right.index).first - 1));
        left.into_iter().chain(right)
    }

    /// The variables this node can bind.
    ///
    /// A variable in the result is bound by some solutions of the node for some
    /// data; one outside it is never bound. The rule looks at the shape of the
    /// plan only, so a condition that can never hold does not shrink the set.
    /// Each call walks the whole subtree.
    #[must_use]
    pub fn bindable_variables(self) -> BTreeSet<Variable> {
        let mut finished: Vec<BTreeSet<Variable>> = Vec::new();
        for index in self.plan.node_at(self.index).first..=self.index {
            let operator = &self.plan.node_at(index).operator;
            let inputs = finished.split_off(finished.len() - operator.arity());
            finished.push(operator.bindable(inputs));
        }
        finished.pop().unwrap_or_default()
    }
}
