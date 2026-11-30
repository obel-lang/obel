# Operators

## Copy Semantics

Obel uses the `&copy` operator to explicitly express value copying. Unlike languages that provide cloning through methods such as `.clone()`, Obel incorporates copying into its type and parameter semantics.

The `&copy T` expression indicates that a value of type `T` is copied rather than transferred or accessed through an ordinary reference.

This operator can also be used in function parameters:

```obel
fn some<T>(v: &copy T) {
    // v receives a copy of the supplied value.
}
```

When called, the argument is copied before being passed to the function. This makes copying an explicit part of the function signature rather than an operation that must be performed manually inside the function.

The `&copy` operator provides a consistent mechanism for expressing copy semantics across the language.
