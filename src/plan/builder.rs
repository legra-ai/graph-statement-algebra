use super::node::Node;
use crate::{
    BasicGraphPattern,
    Condition,
    Operator,
    Plan,
    PlanError,
    Projection,
    Slice,
};

/// Builds a [`Plan`] from the bottom up.
///
/// The builder keeps a stack of finished subtrees. A basic graph pattern
/// pushes one; every other operator takes its inputs from the top of the stack
/// and pushes the result. For a binary operator, the subtree pushed first is
/// the left input.
///
/// ```
/// use graph_statement_algebra::{
///     BasicGraphPattern,
///     PlanBuilder,
/// };
///
/// let mut builder = PlanBuilder::<String>::new();
/// builder
///     .push(BasicGraphPattern::default())
///     .push(BasicGraphPattern::default())
///     .union()?
///     .distinct()?;
/// let plan = builder.finish()?;
/// assert_eq!(plan.operator_count(), 4);
/// # Ok::<(), graph_statement_algebra::PlanError>(())
/// ```
#[derive(Clone, Debug)]
pub struct PlanBuilder<T> {
    nodes: Vec<Node<T>>,
    /// The indices of the roots of the finished subtrees.
    roots: Vec<usize>,
}

impl<T> Default for PlanBuilder<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> PlanBuilder<T> {
    /// An empty builder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            roots: Vec::new(),
        }
    }

    /// Pushes a basic graph pattern.
    pub fn push(&mut self, pattern: BasicGraphPattern<T>) -> &mut Self {
        let index = self.nodes.len();
        self.nodes.push(Node {
            operator: Operator::BasicGraphPattern(pattern),
            first: index,
        });
        self.roots.push(index);
        self
    }

    /// Joins the two top subtrees.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] with fewer than two subtrees.
    pub fn join(&mut self) -> Result<&mut Self, PlanError> {
        self.apply(Operator::Join)
    }

    /// Left-joins the two top subtrees.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] with fewer than two subtrees.
    pub fn left_join(&mut self, condition: Option<Condition<T>>) -> Result<&mut Self, PlanError> {
        self.apply(Operator::LeftJoin(condition))
    }

    /// Unites the two top subtrees.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] with fewer than two subtrees.
    pub fn union(&mut self) -> Result<&mut Self, PlanError> {
        self.apply(Operator::Union)
    }

    /// Filters the top subtree.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] on an empty stack.
    pub fn filter(&mut self, condition: Condition<T>) -> Result<&mut Self, PlanError> {
        self.apply(Operator::Filter(condition))
    }

    /// Projects the top subtree.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] on an empty stack.
    pub fn project(&mut self, projection: Projection) -> Result<&mut Self, PlanError> {
        self.apply(Operator::Project(projection))
    }

    /// Removes duplicate solutions of the top subtree.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] on an empty stack.
    pub fn distinct(&mut self) -> Result<&mut Self, PlanError> {
        self.apply(Operator::Distinct)
    }

    /// Slices the top subtree.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::MissingInput`] on an empty stack.
    pub fn slice(&mut self, slice: Slice) -> Result<&mut Self, PlanError> {
        self.apply(Operator::Slice(slice))
    }

    /// The plan, when exactly one tree has been built.
    ///
    /// # Errors
    ///
    /// Returns [`PlanError::NotOneTree`] otherwise.
    pub fn finish(self) -> Result<Plan<T>, PlanError> {
        match self.roots.len() {
            1 => Ok(Plan::new(self.nodes)),
            roots => Err(PlanError::NotOneTree { roots }),
        }
    }

    /// Adds an operator over the top subtrees. A refused operator leaves the
    /// builder as it was.
    fn apply(&mut self, operator: Operator<T>) -> Result<&mut Self, PlanError> {
        let needed = operator.arity();
        let available = self.roots.len();
        let missing = PlanError::MissingInput { needed, available };
        let kept = available.checked_sub(needed).ok_or(missing)?;
        let leftmost = *self.roots.get(kept).ok_or(missing)?;
        let first = self.nodes[leftmost].first;
        self.roots.truncate(kept);
        self.roots.push(self.nodes.len());
        self.nodes.push(Node { operator, first });
        Ok(self)
    }
}
