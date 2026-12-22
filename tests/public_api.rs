//! Building plans, walking them and asking what they can bind.

use std::error::Error;

use graph_statement_algebra::{
    BasicGraphPattern,
    Condition,
    ConditionAtom,
    EmptyCondition,
    Operator,
    PatternTerm,
    Plan,
    PlanBuilder,
    PlanError,
    Projection,
    Slice,
    Test,
    TriplePattern,
    Variable,
    VariableError,
};

type Term = &'static str;

fn pattern(names: [&str; 2]) -> Result<BasicGraphPattern<Term>, VariableError> {
    let [subject, object] = names;
    Ok(BasicGraphPattern::new(vec![TriplePattern::new(
        Variable::try_new(subject)?.into(),
        PatternTerm::Term("p"),
        Variable::try_new(object)?.into(),
    )]))
}

fn bound(name: &str) -> Result<Condition<Term>, Box<dyn Error>> {
    Ok(Condition::try_new(vec![ConditionAtom::holds(
        Test::Bound(Variable::try_new(name)?),
    )])?)
}

fn names(plan: &Plan<Term>) -> Vec<String> {
    plan.bindable_variables()
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn label(operator: &Operator<Term>) -> String {
    match operator {
        Operator::BasicGraphPattern(pattern) => pattern
            .variables()
            .map(Variable::as_str)
            .collect::<Vec<_>>()
            .join(""),
        Operator::Join => "join".to_owned(),
        Operator::LeftJoin(_) => "leftjoin".to_owned(),
        Operator::Union => "union".to_owned(),
        Operator::Filter(_) => "filter".to_owned(),
        Operator::Project(_) => "project".to_owned(),
        Operator::Distinct => "distinct".to_owned(),
        Operator::Slice(_) => "slice".to_owned(),
    }
}

/// `slice(distinct(project(filter(leftjoin(join(ab, bc), union(cd, de))))))`
fn every_operator() -> Result<Plan<Term>, Box<dyn Error>> {
    let mut builder = PlanBuilder::new();
    builder
        .push(pattern(["a", "b"])?)
        .push(pattern(["b", "c"])?)
        .join()?
        .push(pattern(["c", "d"])?)
        .push(pattern(["d", "e"])?)
        .union()?
        .left_join(Some(bound("a")?))?
        .filter(bound("b")?)?
        .project(Projection::new([
            "e".parse()?,
            "a".parse()?,
            "e".parse()?,
            "z".parse()?,
        ]))?
        .distinct()?
        .slice(Slice::new(1, Some(10)))?;
    Ok(builder.finish()?)
}

#[test]
fn both_walks_keep_left_before_right() -> Result<(), Box<dyn Error>> {
    let plan = every_operator()?;
    let up: Vec<String> = plan
        .bottom_up()
        .map(|node| label(node.operator()))
        .collect();
    let down: Vec<String> = plan.top_down().map(|node| label(node.operator())).collect();
    assert_eq!(
        up,
        [
            "ab", "bc", "join", "cd", "de", "union", "leftjoin", "filter", "project", "distinct",
            "slice"
        ]
    );
    assert_eq!(
        down,
        [
            "slice", "distinct", "project", "filter", "leftjoin", "join", "ab", "bc", "union",
            "cd", "de"
        ]
    );
    Ok(())
}

#[test]
fn every_node_reports_what_it_can_bind() -> Result<(), Box<dyn Error>> {
    let plan = every_operator()?;
    let sets: Vec<String> = plan
        .bottom_up()
        .map(|node| {
            node.bindable_variables()
                .iter()
                .map(Variable::as_str)
                .collect()
        })
        .collect();
    assert_eq!(
        sets,
        [
            "ab", "bc", "abc", "cd", "de", "cde", "abcde", "abcde", "ae", "ae", "ae"
        ]
    );
    assert_eq!(names(&plan), ["a", "e"]);
    Ok(())
}

#[test]
fn a_projection_keeps_order_without_repeats() -> Result<(), VariableError> {
    let projection = Projection::new(["b".parse()?, "a".parse()?, "b".parse()?]);
    let kept: Vec<&str> = projection
        .variables()
        .iter()
        .map(Variable::as_str)
        .collect();
    assert_eq!(kept, ["b", "a"]);
    Ok(())
}

#[test]
fn the_builder_refuses_what_is_not_a_tree() -> Result<(), Box<dyn Error>> {
    let mut builder = PlanBuilder::<Term>::new();
    assert_eq!(
        builder.distinct().err(),
        Some(PlanError::MissingInput {
            needed: 1,
            available: 0
        })
    );
    assert_eq!(
        builder.clone().finish(),
        Err(PlanError::NotOneTree { roots: 0 })
    );
    builder.push(pattern(["a", "b"])?);
    assert_eq!(
        builder.join().err(),
        Some(PlanError::MissingInput {
            needed: 2,
            available: 1
        })
    );
    builder.push(pattern(["c", "d"])?);
    assert_eq!(
        builder.clone().finish(),
        Err(PlanError::NotOneTree { roots: 2 })
    );
    builder.join()?;
    assert_eq!(builder.finish()?.operator_count(), 3);
    Ok(())
}

#[test]
fn invalid_parts_are_refused() {
    assert_eq!(Condition::<Term>::try_new(Vec::new()), Err(EmptyCondition));
    assert_eq!(Variable::try_new(""), Err(VariableError::Empty));
    assert_eq!(
        Variable::try_new("a b"),
        Err(VariableError::Character { character: ' ' })
    );
}
