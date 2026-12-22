//! The operator tree and how it is built.
//!
//! Nodes are stored in one list in post-order: the inputs of a node come before
//! it, and a subtree is one contiguous run. Building, dropping, cloning,
//! comparing and walking a plan are therefore loops, however deep the tree is.

mod builder;
mod error;
mod node;
mod tree;

pub use builder::PlanBuilder;
pub use error::PlanError;
pub use node::NodeRef;
pub use tree::Plan;
