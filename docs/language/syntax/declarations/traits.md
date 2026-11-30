# Trait Declarations

The `trait` keyword is used to declare traits in Obel.

Traits define a set of requirements and behaviors that can be shared by types.

A trait can specify required function signatures, constants, and default behaviors. Types implementing a trait are expected to fulfill its requirements.

## Declaration

A trait is declared using the `trait` keyword, followed by its name and declaration body.

```obel
trait IsMail {
    // Required declarations.
}
```

## Requirements

Traits can declare requirements that implementing types must provide.

These requirements can include function signatures and constants.

```obel
trait IsMail {
    fn send(&self),
    fn receive(&self),

    const address: str,
}
```

These declarations define requirements rather than providing implementations or values.

## Default Behaviors and Values

Traits can provide default implementations and constant values using the `=>` syntax.

```obel
trait IsMail => {
    send(&self) {
        // Final behavior.
    }

    default receive(&self) {
        // Overridable behavior.
    }

    default const enabled: bool = true;
}
```

The `=>` section is optional in terms of its contents. It is not necessary to provide a default implementation or value for every requirement.

Only the declarations for which a default behavior or value is desired need to be included.

### Final by Default

All behaviors and values defined in the `=>` section are final by default.

A declaration cannot be overridden unless it is explicitly marked with the `default` keyword.

The `default` keyword applies to both functions and constants.

- `const enabled: bool = true` defines a final constant value.
- `default const enabled: bool = true` defines a default value that can be replaced by an implementing type.
- A function without `default` cannot be overridden.
- A function marked with `default` can be overridden.

This makes overriding an explicit design decision.

## Implementing Traits

Traits are implemented through a separate declaration using the `=>` syntax.

An implementation specifies the target type followed by the trait and its generic arguments, if any.

For example, consider a generic trait:

```obel
trait Serializer<T> {
    fn serialize(&self) T,
}
```

A type can implement this trait for a specific type parameter:

```obel
fn JsonSerializer => Serializer<str> {
    serialize(&self) str {
        // Serialization implementation.
    }
}
```

In this example, `JsonSerializer` implements `Serializer` with `str` as its generic argument.

### Implementation Requirements

When implementing a trait, all required declarations must be provided.

Declarations that already have default implementations or values do not need to be explicitly implemented unless the implementing type intends to override them and the declaration permits overriding.

This means an implementation only needs to provide the missing required declarations and any optional overrides it wants to define.

### Supported Types

Traits can be implemented for the following declaration types:

| Declaration | Supported |
| ----------- | --------- |
| `struct`    | Yes       |
| `enum`      | Yes       |
| `node`      | Yes       |
| `window`    | Yes       |
| `mem`       | Yes       |

Trait implementations are declared separately from the original type definitions.

## Generic Trait Implementations

Traits can declare generic parameters, allowing them to be implemented for different types.

The generic arguments are specified when declaring the implementation.

```obel
trait Converter<T> {
    fn convert(&self) T,
}

fn StringConverter => Converter<str> {
    convert(&self) str {
        // Convert to string.
    }
}

fn NumberConverter => Converter<uint> {
    convert(&self) uint {
        // Convert to an unsigned integer.
    }
}
```

Each implementation targets a specific generic specialization of the trait.

## Resolving Name Conflicts

A type may implement multiple traits that contain declarations with the same name.

When a name conflict occurs, the intended trait can be explicitly specified at the call site using `as`.

This qualification identifies which trait's declaration should be accessed.

For example:

```obel
trait A => {
    run(&self) {
        // Behavior provided by A.
    }
}

trait B => {
    run(&self) {
        // Behavior provided by B.
    }
}
```

If a type implements both traits, calling `run` requires specifying the intended trait:

```obel
T::run() as A
T::run() as B
```

In this example, each call explicitly selects the corresponding trait declaration.

This mechanism allows multiple traits to expose declarations with identical names without introducing ambiguity at the call site.

## Design Rules

Obel's trait system follows these principles:

- Traits define requirements and optional default implementations.
- Default behaviors and values are final unless marked with `default`.
- The `default` keyword permits overriding for both functions and constants.
- The `=>` section does not require every trait declaration to be specified.
- Trait implementations are declared separately from the target type.
- Generic traits can be implemented with specific type arguments.
- Required declarations must be implemented.
- Conflicting declaration names can be resolved explicitly using `as`.
