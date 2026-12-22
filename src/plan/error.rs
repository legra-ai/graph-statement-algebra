/// Why a plan could not be built.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum PlanError {
    /// An operator was added before the inputs it takes.
    #[error("the operator takes {needed} inputs, but {available} are available")]
    MissingInput {
        /// How many inputs the operator takes.
        needed: usize,
        /// How many finished subtrees were waiting.
        available: usize,
    },
    /// Finishing needs exactly one tree.
    #[error("a plan is one tree, but {roots} are waiting")]
    NotOneTree {
        /// How many unconnected trees there are; zero for an empty builder.
        roots: usize,
    },
}
