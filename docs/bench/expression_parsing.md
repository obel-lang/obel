# Expression Parsing Benchmark

This document presents the performance benchmarks for expression parsing in the Obel parser.

Benchmarks are conducted using [Criterion.rs](https://github.com/bheisler/criterion.rs) on an **AMD Ryzen 5 5600** processor.

## Scope

These benchmarks exclusively measure expression parsing through `Expr::parse`.

They do not include statement parsing, semantic analysis, or other compilation stages.

## Workloads

The benchmarks evaluate three categories of workloads.

### Mixed Corpus

A collection of 12 expressions covering different language constructs:

- Literals and identifiers
- Unary and binary operators
- Value range and casting
- Operator precedence
- Field access and indexing
- Function calls
- Nested expressions

This workload is evaluated using both warm and cold bump arenas to measure the impact of arena allocation behavior.

### Stress Profiles

Larger expressions designed to exercise specific parser behaviors:

- **Precedence Chain:** Evaluates operator precedence handling across a sequence of binary expressions.
- **Postfix Chain:** Exercises chained postfix operations.
- **Deep Nesting:** Evaluates parsing behavior with nested expressions.

### Scaling

Precedence chains containing 16, 128, 512, and 2,048 terms are used to evaluate how parsing performance scales with increasing expression complexity.

## Results

| Benchmark                 | Mean Time |  Throughput |
| :------------------------ | --------: | ----------: |
| `mixed_corpus/warm_arena` | 3.2427 µs | 64.99 MiB/s |
| `mixed_corpus/cold_arena` | 8.5768 µs | 24.57 MiB/s |
| `precedence_chain_256`    | 11.859 µs | 88.77 MiB/s |
| `postfix_chain_64`        | 5.1388 µs | 77.32 MiB/s |
| `deep_nesting_32`         | 2.1857 µs | 40.57 MiB/s |
| `precedence_terms/16`     | 0.7447 µs | 84.52 MiB/s |
| `precedence_terms/128`    | 5.9146 µs | 88.84 MiB/s |
| `precedence_terms/512`    | 23.669 µs | 89.24 MiB/s |
| `precedence_terms/2048`   | 97.733 µs | 86.56 MiB/s |
