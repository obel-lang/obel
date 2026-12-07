# Variable Parser Benchmarks

This document presents the performance benchmarks for variable parsing and destructuring in the Obel parser.

Benchmarks are conducted using [Criterion.rs](https://github.com/bheisler/criterion.rs) on an **AMD Ryzen 5 5600** processor.

## Scope

These benchmarks measure variable parsing through `Variable::parse`.

The workloads cover named variables, path-based names, enum destructuring, struct destructuring, nested patterns, and destructuring structures with varying depths and widths.

## Workloads

Three categories of workloads are evaluated.

### Syntax Patterns

A collection of representative variable patterns designed to evaluate different parsing paths and syntax structures.

| Benchmark       | Description                                                   |
| :-------------- | :------------------------------------------------------------ |
| `ident`         | Parses a simple identifier.                                   |
| `path_4`        | Parses a path containing four identifiers.                    |
| `enum_tuple`    | Parses enum destructuring with multiple tuple fields.         |
| `struct_rename` | Parses struct destructuring with renamed fields.              |
| `nested_mixed`  | Parses nested struct, enum, and tuple destructuring patterns. |

### Depth Scaling

Evaluates parsing performance as destructuring structures become increasingly nested.

The benchmark generates nested tuple patterns around a single identifier, using three different nesting depths.

| Benchmark  | Nesting Depth |
| :--------- | ------------: |
| `depth/4`  |             4 |
| `depth/16` |            16 |
| `depth/64` |            64 |

### Width Scaling

Evaluates parsing performance as the number of elements in destructuring structures increases.

Two different structures are tested:

- **Wide Tuple:** A tuple containing multiple fields.
- **Wide Struct:** A struct destructuring pattern containing multiple fields.

Both workloads are evaluated with 4, 16, and 64 fields.

| Benchmark        | Field Count |
| :--------------- | ----------: |
| `wide_tuple/4`   |           4 |
| `wide_tuple/16`  |          16 |
| `wide_tuple/64`  |          64 |
| `wide_struct/4`  |           4 |
| `wide_struct/16` |          16 |
| `wide_struct/64` |          64 |

## Results

| Benchmark        | Mean Time |
| ---------------- | --------- |
| `ident`          | 0.024 µs  |
| `path_4`         | 0.111 µs  |
| `enum_tuple`     | 0.190 µs  |
| `struct_rename`  | 0.315 µs  |
| `nested_mixed`   | 0.398 µs  |
| `depth/4`        | 0.242 µs  |
| `depth/16`       | 0.682 µs  |
| `depth/64`       | 2.171 µs  |
| `wide_tuple/4`   | 0.228 µs  |
| `wide_struct/4`  | 0.252 µs  |
| `wide_tuple/16`  | 0.624 µs  |
| `wide_struct/16` | 0.639 µs  |
| `wide_tuple/64`  | 2.116 µs  |
| `wide_struct/64` | 2.126 µs  |
