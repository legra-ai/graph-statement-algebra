//! The operators of the algebra and what they are made of.

mod condition;
mod kind;
mod pattern;
mod projection;
mod slice;

pub use condition::{
    Condition,
    ConditionAtom,
    EmptyCondition,
    Test,
};
pub use kind::Operator;
pub use pattern::{
    BasicGraphPattern,
    PatternTerm,
    TriplePattern,
};
pub use projection::Projection;
pub use slice::Slice;
