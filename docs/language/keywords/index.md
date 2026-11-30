# Keyword Index

This document provides an index of keywords recognized or reserved by the Obel programming language.

Keywords are grouped by their primary purpose. Their presence in this index does not necessarily indicate that their syntax or behavior has been finalized.

## Keyword Status

| Status       | Description                                                  |
| ------------ | ------------------------------------------------------------ |
| Stable       | Established language feature.                                |
| Experimental | Implemented or partially implemented, but subject to change. |
| Proposed     | Under consideration and not yet finalized.                   |
| Reserved     | Reserved for language use, but not necessarily implemented.  |
| Deprecated   | No longer recommended for use.                               |

## Declarations

Keywords related to defining program elements.

See the [Declarations Reference](../syntax/declarations/index.md) for detailed syntax and usage information.

| Keyword   | Description                                                                                       | Status        |
| --------- | ------------------------------------------------------------------------------------------------- | ------------- |
| `fn`      | Declares a function.                                                                              | Stable        |
| `let`     | Introduces a variable declaration.                                                                | Stable        |
| `const`   | Declares a constant binding that cannot be reassigned.                                            | Stable        |
| `type`    | Introduces a type referance declaration.                                                          | Stable        |
| `enum`    | Declares an enumeration.                                                                          | Stable        |
| `use`     | Imports or references external declarations.                                                      | Stable        |
| `pub`     | Controls declaration visibility.                                                                  | Stable        |
| `mod`     | Activates the defined module.                                                                     | Stable        |
| `node`    | Defines the geometric component node.                                                             | Experimental  |
| `window`  | Declares and initializes a graphical application window.                                          | Experimental  |
| `native`  | Specifies native ABI and FFI imports when used with `use`.                                        | Stable        |
| `default` | Marks a `trait` declaration as overridable by implementing types.                                 | Stable        |
| `async`   | Marks a function or expression for asynchronous execution.                                        | Experimentals |
| `detach`  | Detaches an asynchronous operation from its current scope, allowing it to continue independently. | Experimental  |
| `as`      | Performs an explicit type conversion or declares an alias.                                        | Stable        |

## Mutability and Memory

Keywords related to mutability, ownership, and memory management.

| Keyword | Description                                                       | Status   |
| ------- | ----------------------------------------------------------------- | -------- |
| `mut`   | Indicates mutable access or mutability.                           | Stable   |
| `unmut` | Prevents reassignment of a variable after its initial assignment. | Proposed |
| `mem`   | Controls memory lifetimes for `window` and `node` declarations.   | Stable   |

## Control Flow

Keywords related to program execution and control flow.

| Keyword    | Description                                                                | Status |
| ---------- | -------------------------------------------------------------------------- | ------ |
| `if`       | Introduces a conditional expression or statement.                          | Stable |
| `else`     | Defines an alternative conditional branch.                                 | Stable |
| `loop`     | Introduces a looping construct.                                            | Stable |
| `in`       | Separates a loop variable from its iterable expression.                    | Stable |
| `break`    | Terminates the current loop.                                               | Stable |
| `continue` | Skips the remainder of the current iteration and proceeds to the next one. | Stable |
| `match`    | Introduces a pattern matching expression.                                  | Stable |
| `return`   | Exits the current function and optionally returns a value.                 | Stable |

## Reserved Keywords

Table of all reserved keywords.

| Keyword    | Description                                                                                        | Status   |
| ---------- | -------------------------------------------------------------------------------------------------- | -------- |
| `test`     | Marks a declaration or code block for testing purposes.                                            | Reserved |
| `defer`    | Schedules an expression for execution when the current scope exits.                                | Reserved |
| `jump`     | Controls execution flow through explicit jumps.                                                    | Reserved |
| `skip`     | Controls execution flow by skipping a scope.                                                       | Reserved |
| `for`      | Reserved for potential future language constructs.                                                 | Reserved |
| `move`     | Reserved for potential future language constructs.                                                 | Reserved |
| `do`       | Reserved for potential future language constructs.                                                 | Reserved |
| `try`      | Reserved for potential future language constructs.                                                 | Reserved |
| `union`    | Reserved for potential future language constructs.                                                 | Reserved |
| `extern`   | Declares externally provided functions and interfaces for foreign function interoperability (FFI). | Reserved |
| `required` | Declares a trait dependency that must be satisfied by an implementing type.                        | Reserved |
| `own`      | Transfers ownership of a value back to the current scope.                                          | Reserved |
| `isolate`  | Marks a node for isolation from its containing node.                                               | Reserved |
| `drop`     | Explicitly releases a value and triggers its destruction.                                          | Reserved |

## Keyword Details

Detailed descriptions, syntax rules, and behavioral specifications should be documented separately when necessary.

## Notes

- A keyword's implementation status and language design status are separate concerns.
- Experimental and proposed keywords may change or be removed without compatibility guarantees.
- This index should be updated whenever a keyword is introduced, modified, or removed.

## Reservation Rules

Obel keywords follow these general rules:

- Keywords are case-sensitive.
- Keywords are written in lowercase unless explicitly specified otherwise.
- Reserved keywords cannot be used as ordinary identifiers.
- Keyword reservation is independent of feature implementation status.
- Future language features may introduce additional reserved keywords.

### Identifier Restrictions

Reserved keywords cannot be used as identifiers.

For example:

```obel
// Reserved keyword used as an identifier.
// Invalid:
let fn = 10;

// Ordinary identifiers.
// Valid:
let function_name = 10;
let value = 20;
let Let = 10;
let _let = 10;
let let_ = 10;
```

Keyword recognition takes precedence over ordinary identifier recognition.

### Implementation Status

Keyword reservation and feature implementation are separate concepts.

A reserved keyword may exist before its corresponding language feature is implemented.

Likewise, an experimental feature may use a reserved keyword while its syntax and semantics are still subject to change.
