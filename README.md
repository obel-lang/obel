# Obel

A Geometry-Focused, LLVM-Compiled Programming Language for Native 2D Interfaces. 

## Documentation

Language's syntax, type system, and memory model is available in the [`docs/`](docs/) directory.

## Benchmark Results

Benchmark results available in the [`docs/bench/`](docs/bench/) directory.

## Project Status

Obel is currently in **early development**, and only the AST [`crates/ast`](crates/ast/) is actively being worked on.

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

### Features

#### Lexer

- Tokenization of Obel source code.
- Recognition of identifiers, keywords, primitive types, and built-in types.
- Numeric literal support, including digit separators.
- Operator and punctuation recognition.
- Comment and whitespace handling.
- Structured lexical errors.

#### Expression Parser

- Binary and unary expressions.
- Operator precedence and associativity.
- Function calls.
- Index access.
- Field access.
- Early return expressions.
- Literals (string, integer, float, boolean).
- Tuple and group.

#### Variable Parser

- Single and pathed variable names.
- Tuple destructuring.
- Struct destructuring.
- Enum variant destructuring.
- Field renaming.
- Nested destructuring.
 
## License

Obel AST is licensed under the Apache License, Version 2.0.

See the [LICENSE](LICENSE) file for the full license text.

---

**Obel Language Contributors**
