#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod operator;
mod plan;
mod variable;

pub use operator::{
    BasicGraphPattern,
    Condition,
    ConditionAtom,
    EmptyCondition,
    Operator,
    PatternTerm,
    Projection,
    Slice,
    Test,
    TriplePattern,
};
pub use plan::{
    NodeRef,
    Plan,
    PlanBuilder,
    PlanError,
};
pub use variable::{
    Variable,
    VariableError,
};
