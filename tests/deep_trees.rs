//! Very deep trees are built, copied, compared, printed, walked and dropped on
//! a small stack.

use std::thread;

use graph_statement_algebra::{
    BasicGraphPattern,
    PatternTerm,
    Plan,
    PlanBuilder,
    PlanError,
    TriplePattern,
    Variable,
};

const DEPTH: usize = 200_000;

/// A stack far too small for one frame per level of the tree.
const STACK: usize = 128 * 1024;

fn leaf() -> BasicGraphPattern<u8> {
    let Ok(variable) = Variable::try_new("x") else {
        return BasicGraphPattern::default();
    };
    BasicGraphPattern::new(vec![TriplePattern::new(
        variable.into(),
        PatternTerm::Term(0),
        PatternTerm::Term(1),
    )])
}

fn left_deep() -> Result<Plan<u8>, PlanError> {
    let mut builder = PlanBuilder::new();
    builder.push(leaf());
    for _ in 0..DEPTH {
        builder.push(leaf()).join()?.distinct()?;
    }
    builder.finish()
}

fn right_deep() -> Result<Plan<u8>, PlanError> {
    let mut builder = PlanBuilder::new();
    for _ in 0..=DEPTH {
        builder.push(leaf());
    }
    for _ in 0..DEPTH {
        builder.union()?;
    }
    builder.finish()
}

fn exercise(plan: &Plan<u8>) {
    let copy = plan.clone();
    assert_eq!(&copy, plan);
    assert!(!format!("{copy:?}").is_empty());
    assert_eq!(plan.bottom_up().count(), plan.operator_count());
    assert_eq!(plan.top_down().count(), plan.operator_count());
    assert_eq!(plan.bindable_variables().len(), 1);
}

#[test]
fn deep_trees_need_no_recursion() -> std::io::Result<()> {
    let worker = thread::Builder::new()
        .stack_size(STACK)
        .spawn(|| -> Result<(), PlanError> {
            exercise(&left_deep()?);
            exercise(&right_deep()?);
            Ok(())
        })?;
    assert!(matches!(worker.join(), Ok(Ok(()))));
    Ok(())
}
