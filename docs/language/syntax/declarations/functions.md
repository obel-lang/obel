# Function Declarations

The `fn` keyword is used to declare functions in Obel.

Function declarations support optional generic parameters, parameter lists, and return types. Functions can be declared without parentheses when they do not require parameters.

Obel also supports modular function declarations. A modular function acts as a container for related nested functions, allowing them to be accessed through a shared parent path.

Modular functions provide parameter expansion, a syntax feature that allows parameters declared by the parent function to be automatically included in the parameter lists of its directly nested functions.

## Syntax

### Basic Function Declaration

A function can be declared using its name and body.

```obel
fn main {
    print("Hello, world!");
}
```

Parentheses are optional when a function does not declare parameters.

### Generic Functions

Generic parameters can be specified directly after the function name.

```obel
fn identity<T>(value: T) T {
    value
}
```

Generic functions can accept different types while preserving their type information.

### Generic Constraints

Generic parameters can specify constraints using the `:` operator. Multiple constraints can be combined using `+`.

```obel
fn execute<T: Read + Write> {
    T::read();
    T::write();
}
```

In this example, `T` must satisfy both `Read` and `Write` constraints.

Associated functions and instance functions can be accessed through constrained generic types.

#### Constraint Method Access

Generic constraints support two forms of function access: type-level access using `::` and instance-level access using `.`.

**Type-Level Access (`::`)**

The `::` operator accesses functions associated with `Self`.

```obel
fn execute<T: Barr + Bazz> {
    T::barr();
}
```

These functions are associated with the constrained type rather than an instance.

**Instance-Level Access (`.`)**

The `.` operator accesses functions defined with an `&self` parameter.

```obel
fn execute<T: Barr>(value: T) {
    value.foo();
}
```

Here, `foo` is an instance function provided through the `Barr` constraint and accessed through `value`.

The distinction is:

- `T::foo()` accesses functions associated with `Self`.
- `value.foo()` accesses instance functions defined with `&self`.

### Function Parameters and Return Types

Parameters are declared using the `name: Type` syntax.

Return types are specified directly after the parameter list, without requiring an arrow (`->`).

```obel
fn add(a: uint, b: uint) uint {
    a + b
}
```

Both parameter lists and return types are optional.

When a function does not declare parameters, parentheses can be omitted.

## Modular Functions

### Modular Function Declarations

The `=>` syntax declares a modular function.

A modular function provides a shared parent path for its nested function declarations. Nested functions are declared directly inside its body without requiring the `fn` keyword.

```obel
fn calculate => {
    add(a: uint, b: uint) uint {
        a + b
    }

    multiply(a: uint, b: uint) uint {
        a * b
    }
}
```

In this example, `add` and `multiply` are nested functions belonging to `calculate`.

Their declarations are associated with the modular function and can be accessed through its name using the `::` operator.

A modular function can also declare parameters and generic parameters.

### Parameter Expansion

Parameter expansion allows parameters declared by a modular function to be automatically included in the parameter lists of its directly nested functions.

Instead of repeatedly declaring the same parameters in every nested function, they can be declared once in the parent modular function.

For example:

```obel
fn process(value: uint) => {
    display {
        print(value);
    }
}
```

This declaration is equivalent to explicitly declaring the parameter in the nested function:

```obel
fn process => {
    display(value: uint) {
        print(value);
    }
}
```

The `value` parameter is therefore part of the `display` function's parameter list.

Parameter expansion is a syntactic convenience. It does not introduce implicit variable capture or access to an enclosing function's local variables.

#### Parameter Ordering

Parameters declared by the modular function are placed before parameters explicitly declared by its nested functions.

For example:

```obel
fn foo(a: uint, b: uint) => {
    bazz(c: uint) {
        // Parameters: a, b, c
    }
}
```

The effective parameter list of `bazz` is:

```obel
bazz(a: uint, b: uint, c: uint)
```

The original declaration remains unchanged; parameter expansion determines the effective parameter list.

This allows nested functions to share common parameters while still declaring their own additional parameters.

#### Expansion Scope

Parameter expansion applies to functions directly declared inside the modular function.

It does not automatically propagate through additional nested function levels.

Each modular function defines its own parameter expansion context.

## Calling Modular Functions

Nested functions are accessed through their modular parent using the `::` operator.

The parent modular function name acts as the access path for its nested functions.

Consider the following declaration:

```obel
fn calculate(a: uint, b: uint) => {
    add uint {
        a + b
    }

    multiply uint {
        a * b
    }

    read {
        print("a is {}", a);
        print("b is {}", b);
    }
}
```

Because of parameter expansion, the effective parameter lists are:

| Nested function | Effective parameters |
| --------------- | -------------------- |
| `add`           | `(a: uint, b: uint)` |
| `multiply`      | `(a: uint, b: uint)` |
| `read`          | `(a: uint, b: uint)` |

These functions can be accessed through the modular parent:

```obel
fn main {
    let result = calculate::add(10, 20);
    // result: 30

    let product = calculate::multiply(10, 20);
    // product: 200

    calculate::read(10, 20);
}
```

Arguments supplied to a nested function follow its effective parameter list, including parameters introduced through parameter expansion.

The `::` operator resolves the nested function through its modular parent rather than treating it as an independent top-level function.

## Self Parameters in Modular Functions

Modular functions support `&self` parameters, allowing nested functions to operate in the context of an instance of a matching type.

The presence or absence of `&self` determines how a nested function is accessed.

- Functions without `&self` are accessed using the type-level access operator (`::`).
- Functions with `&self` are accessed using the instance-level access operator (`.`).

This distinction allows a single modular function to contain both type-level and instance-level functions.

### Declaration and Access

Consider the following example:

```obel
struct User {
    // ...
}

fn User(&self) => {
    // Functions belonging to an instance context.
}

fn User => {
    foo {
        // Type-level function.
    }

    bazz(&self) {
        // Instance-level function.
    }
}
```

In this example, `foo` and `bazz` have different access requirements.

`foo` does not declare `&self`, so it is accessed through the type-level path:

```obel
User::foo();
```

`bazz` declares `&self`, so it requires an instance and must be accessed using the `.` operator:

```obel
let user = User::new();

user.bazz();
```

The `&self` parameter is supplied through the instance access and does not need to be explicitly passed as an argument.

### Parent-Level Self Parameter

A modular function can declare `&self` directly.

```obel
struct User {
    // ...
}

fn User(&self) => {
    validate {
        // ...
    }

    update {
        // ...
    }
}
```

In this form, the nested functions receive the parent modular function's `&self` parameter through parameter expansion.

Consequently, both functions require an instance:

```obel
let user = User::new();

user.validate();
user.update();
```

They cannot be accessed through `User::validate()` or `User::update()` because their effective parameter lists include `&self`.

### Nested-Level Self Parameter

Alternatively, `&self` can be declared on individual nested functions.

```obel
struct User {
    // ...
}

fn User => {
    create {
        // Type-level function.
    }

    validate(&self) {
        // Instance-level function.
    }

    update(&self, name: str) {
        // Instance-level function with an additional parameter.
    }
}
```

The resulting access patterns are:

```obel
User::create();

let user = User::new();

user.validate();
user.update("Obel");
```

Here, `create` is accessed through the type, while `validate` and `update` require an instance.

### Combining Parent-Level and Nested-Level Self Parameters

A modular function can also declare `&self` while containing nested functions.

In this case, the parent's `&self` parameter is expanded into its directly nested functions. Those functions therefore use instance-level access.

```obel
struct User {
    // ...
}

fn User(&self) => {
    validate {
        // Inherits &self from User.
    }

    update(name: str) {
        // Inherits &self and receives name.
    }
}
```

Their effective parameter lists are conceptually equivalent to:

```obel
validate(&self)

update(&self, name: str)
```

Both functions require an instance:

```obel
let user = User::new();

user.validate();
user.update("Obel");
```

### Type Requirements

The use of `&self` requires a matching type declaration to exist.

The type must have the same name as the modular function.

The following declaration kinds can provide the required type:

| Declaration | Supported |
| ----------- | --------- |
| `struct`    | Yes       |
| `enum`      | Yes       |
| `node`      | Yes       |
| `window`    | Yes       |
| `mem`       | Yes       |

For example, the following declaration is invalid because no matching type named `User` exists:

```obel
fn User(&self) => {
    validate {
        // ...
    }
}
```

Declaring a matching type makes it valid:

```obel
struct User {
    // ...
}

fn User(&self) => {
    validate {
        // ...
    }
}
```

### Access Rules

The access operator is determined by the effective parameter list of the nested function.

| Function declaration                                                    | Effective receiver | Access operator |
| ----------------------------------------------------------------------- | ------------------ | --------------- |
| `foo { ... }`                                                           | None               | `::`            |
| `foo(&self) { ... }`                                                    | `&self`            | `.`             |
| Parent provides `&self`                                                 | Inherited `&self`  | `.`             |
| Parent provides `&self`, nested function declares additional parameters | Inherited `&self`  | `.`             |

The general rule is:

- `Type::function()` accesses functions that do not require an instance.
- `instance.function()` accesses functions whose effective parameter list includes `&self`.

The presence of `&self`, whether declared directly or introduced through parameter expansion, determines instance-level access.

## Restrictions

- Function names must be valid identifiers.
- Generic parameters must follow the generic declaration rules.
- Parameters must follow the function parameter syntax.
- Return types are optional and are specified without an arrow (`->`).
- Parentheses are optional when no parameters are declared.
- Modular function declarations use the `=>` syntax.
- Nested functions are declared without the `fn` keyword.
- Nested functions are accessed through their modular parent using `::`.
- Parameters declared by a modular function are expanded into the parameter lists of its directly nested functions.
- Expanded parameters precede explicitly declared nested function parameters.
- Parameter expansion does not automatically propagate through additional nested function levels.
- The use of `&self` requires a matching type declaration.
