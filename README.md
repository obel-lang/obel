# Obel

**The lexer, parser, and abstract syntax tree infrastructure for the Obel programming language.**

Obel AST is a Rust-based project providing the lexical analysis, parsing, and abstract syntax tree infrastructure for the [Obel programming language](https://github.com/obel-lang).

The project is designed to provide a structured foundation for analyzing and processing Obel source code.

## Project Status

Obel AST is under active development. Its current implementation focuses on lexical analysis and expression parsing.

| Component           | Status          |
| ------------------- | --------------- |
| Lexer               | Stable          |
| Expression Parser   | Stable          |
| AST                 | In Development  |
| Declaration Parsing | Not Implemented |
| Statement Parsing   | Not Implemented |
| Tests               | Available       |
| Benchmarks          | Available       |

**Note:** The parser currently supports expressions and related constructs. Full language parsing is not yet implemented.

## Features

### Lexer

- Tokenization of Obel source code.
- Recognition of identifiers, keywords, primitive types, and built-in types.
- Numeric literal support, including digit separators.
- Operator and punctuation recognition.
- Comment and whitespace handling.
- Structured lexical errors.

### Expression Parser

- Binary and unary expressions.
- Operator precedence and associativity.
- Function calls.
- Index access.
- Field access.
- Early return expressions.
- Literals (bool, integer, float, string).
- Tuple and group.

## Documentation

Project documentation is available in the [`docs/`](docs/) directory.

## Benchmark Results

Benchmarks are conducted using [Criterion.rs](https://github.com/bheisler/criterion.rs) on an **AMD Ryzen 5 5600** processor.

### Lexer

The lexer benchmarks evaluate token recognition and source processing performance across two scenarios:

- **Token Catalog:** All defined token categories are processed 100 times, producing a 37,800-byte input.
- **Function Source:** A representative source file containing function declarations, variables, arithmetic expressions, conditionals, loops, and function calls is processed at three different scales.

| Benchmark | Input Size | Mean Time | Throughput |
|---|---:|---:|---:|
| `catalog/100x` | 37,800 B | 77.672 µs | 464.12 MiB/s |
| `function/repeat/1` | 560 B | 772.62 ns | 725.79 MiB/s |
| `function/repeat/32` | 17,920 B | 23.922 µs | 750.12 MiB/s |
| `function/repeat/256` | 143,360 B | 193.31 µs | 742.62 MiB/s |

### Parser (Expression Parsing)

Parser benchmarks exclusively measure expression parsing through `Expr::parse`. They do not include statement parsing, semantic analysis, or other compilation stages.

Three categories of workloads are evaluated:

- **Mixed Corpus:** A collection of 12 expressions covering literals, identifiers, unary and binary operators, precedence, field access, indexing, function calls, and nested expressions. Tested with both warm and cold bump arenas.
- **Stress Profiles:** Larger expressions designed to exercise operator precedence, postfix operation chains, and nested expressions.
- **Scaling:** Precedence chains containing 16, 128, 512, and 2,048 terms to evaluate parsing performance as expression size increases.

| Benchmark | Mean Time | Throughput |
|---|---:|---:|
| `mixed_corpus/warm_arena` | 4.315 µs | 48.85 MiB/s |
| `mixed_corpus/cold_arena` | 9.368 µs | 22.50 MiB/s |
| `precedence_chain_256` | 16.344 µs | 64.54 MiB/s |
| `postfix_chain_64` | 7.134 µs | 55.75 MiB/s |
| `deep_nesting_32` | 2.320 µs | 38.24 MiB/s |
| `precedence_terms/16` | 1.020 µs | 61.73 MiB/s |
| `precedence_terms/128` | 8.145 µs | 64.52 MiB/s |
| `precedence_terms/512` | 32.477 µs | 65.04 MiB/s |
| `precedence_terms/2048` | 131.22 µs | 64.47 MiB/s |

## License

Obel AST is licensed under the Apache License, Version 2.0.

See the [LICENSE](LICENSE) file for the full license text.

---

**Obel Language Contributors**
