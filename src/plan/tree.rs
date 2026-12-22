use std::collections::BTreeSet;

use super::node::Node;
use crate::{
    NodeRef,
    Variable,
};

/// An operator tree. It always has a root.
///
/// Two plans are equal when they are the same tree.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Plan<T> {
    /// In post-order, so the root is last.
    nodes: Vec<Node<T>>,
}

impl<T> Plan<T> {
    pub(super) const fn new(nodes: Vec<Node<T>>) -> Self {
        Self { nodes }
    }

    pub(super) fn node_at(&self, index: usize) -> &Node<T> {
        &self.nodes[index]
    }

    /// The topmost operator.
    #[must_use]
    pub fn root(&self) -> NodeRef<'_, T> {
        NodeRef::new(self, self.nodes.len() - 1)
    }

    /// How many operators the plan has.
    #[must_use]
    pub fn operator_count(&self) -> usize {
        self.nodes.len()
    }

    /// Every node with its inputs before it, left before right.
    pub fn bottom_up(&self) -> impl Iterator<Item = NodeRef<'_, T>> {
        (0..self.nodes.len()).map(|index| NodeRef::new(self, index))
    }

    /// Every node before its inputs, left before right.
    pub fn top_down(&self) -> impl Iterator<Item = NodeRef<'_, T>> {
        let mut pending = vec![self.root()];
        std::iter::from_fn(move || {
            let node = pending.pop()?;
            pending.extend(node.inputs().rev());
            Some(node)
        })
    }

    /// The variables the plan can bind.
    #[must_use]
    pub fn bindable_variables(&self) -> BTreeSet<Variable> {
        self.root().bindable_variables()
    }
}
