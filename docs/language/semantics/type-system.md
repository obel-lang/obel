# Type System Semantics

**This document are not yet final and may contain omissions.**

## Mutability as a Type Property

Obel treats mutability as an intrinsic part of type semantics rather than a property that belongs exclusively to variable bindings.

Unlike conventional type systems, where mutability is commonly expressed through variable declarations or references, Obel incorporates mutability directly into type expressions. Consequently, a type can be either immutable or mutable, and this distinction influences which operations are permitted on a value.

By default, types are immutable. The `mut` modifier explicitly declares a mutable type.

Consider the following declarations:

```obel
let x: uint = 0;
let y: mut uint = 0;
```

Here, `uint` represents an immutable type, whereas `mut uint` represents its mutable counterpart.

This distinction is enforced by the compiler. Mutability is therefore not merely a syntactic restriction on assignment; it is a semantic property that participates in type checking.

## Mutability in Composite Types

Mutability is independently determined for the individual components of a composite type.

For example, a struct can contain both mutable and immutable fields:

```obel
struct Point {
    x: mut uint,
    y: uint,
}
```

In this definition, `x` is mutable, while `y` is immutable.

The mutability of each field is determined by its declared type, not by the mutability of the variable holding the struct.

```obel
let value = Point {
    x: 10,
    y: 20,
};

value.x = 15; // Valid
value.y = 25; // Compile-time error
```

Even though `value` itself is not declared with `mut`, its `x` field remains mutable. Conversely, the immutable nature of `y` cannot be overridden by the mutability of its containing value.

This establishes an important distinction: the mutability of a composite value does not necessarily determine the mutability of its individual components.

## Independent Mutability of Container and Element Types

Obel's built-in `vec` type demonstrates how mutability can be independently expressed at different levels of a type.

The mutability of a container and the mutability of the values it contains are separate properties.

Consider the following declarations:

### Mutable elements, immutable container

```obel
let foo = vec<mut usize> = {1, 2, 3};

foo.push(4); // Compile-time error
foo[0] = 10; // Valid
```

The vector itself is immutable, so its structure cannot be modified. However, its elements are mutable, allowing their individual values to be reassigned.

### Immutable elements, mutable container

```obel
let foo = mut vec<usize> = {1, 2, 3};

foo.push(4); // Valid
foo[0] = 10; // Compile-time error
```

Here, the vector is mutable, allowing structural modifications such as inserting new elements. However, its elements remain immutable.

### Mutable container and mutable elements

```obel
let foo = mut vec<mut usize> = {1, 2, 3};

foo.push(4); // Valid
foo[0] = 10; // Valid
```

Both levels are mutable, allowing modifications to the vector's structure as well as its individual elements.

These examples demonstrate that mutability is compositional. Each layer of a type expression independently determines the modification capabilities associated with that layer.

## Scoped Mutability

Mutability can also be restricted to a specific module scope.

Instead of granting unrestricted mutable access, Obel allows a type to specify the scope within which its mutability is permitted.

The `mut` modifier accepts a scope path:

```obel
struct Point {
    x: mut(in foo::barr) uint,
    y: mut uint,
}
```

In this example:

- `x` is mutable only within the `foo::barr` module.
- `y` is mutable without this module restriction.

The scope restriction is part of the type's mutability semantics. It determines where modification is permitted, rather than changing the underlying type itself.

This provides a mechanism for controlling mutation at the module level without requiring separate types or additional access-control structures.

## Mutability Requirements in Function Parameters

Function parameters introduce another important aspect of Obel's mutability model: a function can explicitly declare whether it requires mutable access to an incoming value.

By default, a parameter declared as `&T` is read-only from the perspective of the function.

For example:

```obel
fn some(x: &uint) {
    x = 10; // Compile-time error
}
```

The function accepts a reference to `uint`, but it does not request mutable access. Consequently, it cannot modify the referenced value through that parameter.

To explicitly request mutable access, the parameter must use `mut`:

```obel
fn some(x: mut &uint) {
    x = 10; // Valid
}
```

This distinction is intentional. A function accepting `&uint` does not need to know whether the original value is mutable or immutable. It simply operates under a read-only access constraint.

By declaring `mut &uint`, the function explicitly expresses a requirement for mutable access.

In other words, the mutability of the incoming value and the mutability required by a function parameter are distinct considerations. A function can choose to accept read-only access without imposing any particular mutability requirement on the original value.

## Mutability Preservation in Generic Functions

One of the more significant consequences of Obel's approach is how mutability behaves across generic function boundaries.

A generic function does not necessarily need to know whether a type is mutable or immutable to work with values of that type.

Consider the following function:

```obel
fn map<T>(f: |&T|, v: &T) {
    f(&v)
}
```

The function operates on a generic type `T`. Its signature does not explicitly require `T` to be mutable.

Now consider its invocation:

```obel
let foo = mut 10;

map(
    |value| {
        value = 10; // Valid
    },
    &foo
);
```

Although `map` does not explicitly request mutable access to `T`, the closure can still receive mutable access when the supplied value supports it.

The important distinction is that `map` does not need to inspect, determine, or constrain the mutability of `T`. It works with the type without imposing an additional mutability requirement.

The mutability information is preserved through the generic operation rather than being discarded merely because the function does not explicitly describe it.

This means that a single generic function can accommodate both mutable and immutable values without requiring separate implementations for each case.

For example, there is no inherent need to introduce separate `map` and `map_mut` variants solely to accommodate different mutability properties.

The function remains independent of the mutability of its generic type, while the operations performed through the supplied values remain subject to their actual mutability constraints.

## Design Principle

Obel's mutability model is based on the separation of three concerns:

1. **Type mutability:** Determines whether a value or a particular component can be modified.
2. **Scope restrictions:** Determine where mutable operations are permitted.
3. **Access requirements:** Determine whether a function explicitly requests mutable access or operates with read-only access.

These concerns work together without making mutability a property that must be manually propagated through every function signature.

The result is a type system in which mutability is expressed structurally, composed across nested types, constrained by scope, and preserved across generic operations.
