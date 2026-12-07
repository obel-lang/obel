# Lexer Benchmarks

This document presents the performance benchmarks for the Obel lexer.

Benchmarks are conducted using [Criterion.rs](https://github.com/bheisler/criterion.rs) on an **AMD Ryzen 5 5600** processor.

## Workloads

The lexer benchmarks evaluate token recognition and source processing performance across two workload categories.

### Token Catalog

Processes all defined token categories 100 times, producing a total input size of 37,800 bytes.

This workload evaluates the lexer's ability to recognize and process a broad range of token types.

### Function Source

Processes a representative source file containing:

- Function declarations
- Variable declarations
- Arithmetic expressions
- Conditional statements
- Loops
- Function calls

The workload is repeated at three different scales to evaluate performance as input size increases.

## Results

| Benchmark             | Input Size | Mean Time |   Throughput |
| :-------------------- | ---------: | --------: | -----------: |
| `catalog/100x`        |   37,800 B | 77.672 µs | 464.12 MiB/s |
| `function/repeat/1`   |      560 B | 772.62 ns | 725.79 MiB/s |
| `function/repeat/32`  |   17,920 B | 23.922 µs | 750.12 MiB/s |
| `function/repeat/256` |  143,360 B | 193.31 µs | 742.62 MiB/s |
