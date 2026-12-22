# graph-statement-algebra

[![Crates.io](https://img.shields.io/crates/v/graph-statement-algebra.svg)](https://crates.io/crates/graph-statement-algebra)
[![Documentation](https://docs.rs/graph-statement-algebra/badge.svg)](https://docs.rs/graph-statement-algebra)
[![CI](https://github.com/legra-ai/graph-statement-algebra/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/graph-statement-algebra/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/legra-ai/graph-statement-algebra#license)

A logical algebra, or logical plan, for graph statements: a tree of operators
that says what a statement computes, independent of the text it was written in.

The operators and their meaning follow the
[SPARQL 1.2 algebra](https://www.w3.org/TR/sparql12-query/#sparqlDefinition).

This is an early version and the API will change. It has a core of the
operators that read data. Operators that update data are not here yet, and
neither is a translation from SPARQL text.

## What is here today

| Operator | Inputs | Meaning |
| -------- | ------ | ------- |
| Basic graph pattern | 0 | Match triple patterns. |
| Join | 2 | Combine compatible solutions. |
| Left join | 2 | Keep the left side, extended where the right side matches. |
| Union | 2 | Solutions of both sides. |
| Filter | 1 | Keep solutions that pass a condition. |
| Project | 1 | Keep some variables. |
| Distinct | 1 | Remove duplicates. |
| Slice | 1 | Skip some solutions and limit the rest. |

A condition is a conjunction of `bound` and `sameTerm` tests, each possibly
negated. It has no other expressions yet.

The type of constant terms is yours: `Plan<T>` works with any `T`.

```rust
use graph_statement_algebra::{
    BasicGraphPattern, PatternTerm, PlanBuilder, Projection, TriplePattern, Variable,
};

let person = Variable::try_new("person")?;
let name = Variable::try_new("name")?;
let names = BasicGraphPattern::new(vec![TriplePattern::new(
    person.into(),
    PatternTerm::Term("http://xmlns.com/foaf/0.1/name"),
    name.clone().into(),
)]);

let mut builder = PlanBuilder::new();
builder.push(names).project(Projection::new([name.clone()]))?;
let plan = builder.finish()?;

assert_eq!(plan.bindable_variables().into_iter().collect::<Vec<_>>(), [name]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Every node can report the variables it can bind.

## Deep trees

A plan stores its nodes in one list, not as boxes inside boxes. Building,
dropping, cloning, comparing, printing and walking a plan are loops, so a very
deep tree does not overflow the stack. (This covers the plan itself; a term
type `T` that nests is up to its owner.)

## Planned

More of the SPARQL algebra (graph, extend, minus, grouping, ordering, property
paths and richer expressions), update operators, triple term patterns that
contain variables, and a translation from SPARQL as an optional feature.

## Minimum Rust version

Rust 1.89.

## License

Licensed under either of the Apache License, Version 2.0
(`LICENSE-APACHE`) or the MIT License (`LICENSE-MIT`), at your option.

Made by the makers of Legra.
