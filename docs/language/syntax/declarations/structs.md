# Struct Declarations

The `struct` keyword is used to declare structs in Obel.

Obel provides three forms of struct declarations: named structs, tuple structs, and contracted structs.

Each form serves a different purpose, offering flexibility in how data is represented, constructed, and processed.

## Named Structs

Named structs define a collection of fields, each associated with a name and a type.

```obel
struct Player {
    name: str,
    health: uint,
    level: uint
}
```

### Construction

Named structs can be instantiated by explicitly specifying their fields:

```obel
let player = Player {
    name: "Aria",
    health: 100,
    level: 5
};
```

When local variables share the same names as the struct fields, field shorthand can be used:

```obel
let name = "Aria";
let health = 100;
let level = 5;

let player = Player { name, health, level };
```

### Field Access

Fields are accessed using dot notation:

```obel
let current_health = player.health;
let player_name = player.name;
```

## Tuple Structs

Tuple structs define fields without assigning them individual names. Instead, fields are identified by their position.

```obel
struct RGB(uint, uint, uint)
```

### Construction

Tuple structs are instantiated by passing their values in declaration order:

```obel
let color = RGB(255, 128, 64);
```

The order of the arguments determines which value belongs to each field.

### Field Access

Fields are accessed using their zero-based index:

```obel
let red = color.0;
let green = color.1;
let blue = color.2;
```

## Contracted Structs

Contracted structs introduce a distinct form of struct declaration in Obel.

Unlike ordinary structs, a contracted struct defines a single underlying type and a body containing operations that are executed whenever a value of that contracted type is constructed.

A contracted struct is declared using the `:` operator:

```obel
struct Percentage: uint {
    if self > 100 {
        return 100
    }

    self
}
```

The type specified after `:` represents the underlying type of the contracted struct.

A contracted struct must declare exactly one underlying type and must contain a body.

For example, generic and user-defined types can also be used as underlying types:

```obel
struct Container<T>: T {
    // do something here ...
    self
}
```

```obel
struct User {
    name: str
}

struct UserWrapper: User {
    // do something here ...
    self
}
```

### Construction

Contracted structs are always constructed using the `TypeName(value)` syntax.

They accept exactly one value, corresponding to their underlying type.

```obel
let discount = Percentage(75);
let excessive_discount = Percentage(150);
```

Every construction executes the contracted struct's body.

In this example, `Percentage(150)` evaluates to `100` because the body limits values greater than `100`.

### The `self` Value

Inside a contracted struct's body, `self` represents the value being initialized.

Unlike borrowed references such as `&self`, contracted structs receive `self` with full ownership.

The body operates directly on the owned value. Consequently, the resulting value must be returned.

The body supports statements just like a regular function body, and its final result must be compatible with the underlying type.

For example:

```obel
struct Positive: int {
    if self < 0 {
        return 0
    }

    self
}
```

The value passes through the body before construction is completed.

### Chained Contracted Structs

Contracted structs can be built on top of other contracted structs.

When one contracted struct uses another as its underlying type, the inner contracted struct is processed first.

Each subsequent layer receives the value produced by the previous layer.

```obel
struct Lowercase: str {
    self.to_lower()
}

struct Uppercase: Lowercase {
    self.to_upper()
}
```

Consider the following construction:

```obel
let text = Uppercase("Hello World");
```

The processing sequence is:

1. `Lowercase` receives the original string.
2. Its body converts the string to lowercase.
3. `Uppercase` receives the resulting lowercase string.
4. Its body converts that string to uppercase.

The final result is `"HELLO WORLD"`.

Chaining does not necessarily introduce new underlying data types at each layer. Multiple contracted structs can process the same underlying type through successive transformations.

### Unlayering

Obel supports automatic unlayering for contracted structs.

When a context expects an underlying type, a contracted struct can be used directly. Its underlying value is made available automatically.

This behavior is not limited to function arguments; it is a general type compatibility rule.

For example:

```obel
struct UserId: uint {
    // do something here ...
    self
}

fn find_user(id: uint) {
    // ...
}

let id = UserId(42);

find_user(id);
```

The function expects a `uint`, so the `UserId` value can be passed directly.

However, unlayering does not work in the opposite direction.

A value of the underlying type cannot automatically become a contracted struct.

```obel
let id: UserId = 42;       // Invalid
let id = UserId(42);       // Valid
```

The contracted type must always be constructed explicitly.

### Type Conversion

Contracted structs can convert their underlying type into a different type.

This behavior is declared using the `->` operator after the underlying type:

```obel
struct Hex: str -> RGB {
    // Process the hexadecimal string.
    // Return an RGB value.
}
```

In this declaration, `str` represents the underlying type accepted during construction, while `RGB` represents the resulting type.

The body receives the original value through `self` and is responsible for producing a value compatible with the declared conversion type.

For example, a hexadecimal color string can be converted into an RGB tuple struct:

```obel
struct RGB(uint, uint, uint)

struct Hex: str -> RGB {
    // Convert the hexadecimal string into its RGB components.
    RGB(255, 255, 255)
}
```

### Construction

Type-converting contracted structs retain the same construction syntax as ordinary contracted structs.

```obel
let white = Hex("#ffffff");
```

During construction, the following process takes place:

1. The input value is received as the declared underlying type.
2. The contracted struct's body processes the value.
3. The resulting value is produced using the declared conversion type.

In this example, `Hex` accepts a `str` and produces an `RGB` value.

Consequently, the resulting value is compatible with `RGB`, rather than the original underlying type `str`.

### Runtime Cost

Contracted structs can have no runtime overhead when their operations can be resolved entirely at compile time.

If the compiler can determine the result during compilation, the corresponding operations do not need to execute at runtime.

However, when the value originates from runtime data, the contracted struct's operations introduce runtime cost because the body must be executed.

This allows contracted structs to provide validation and transformation while avoiding unnecessary runtime work whenever compile-time evaluation is possible.

## Summary

Obel's three struct forms provide different ways to represent and process data:

| Struct Form       | Main Purpose                                                            |
| ----------------- | ----------------------------------------------------------------------- |
| Named Struct      | Organizing data through named fields                                    |
| Tuple Struct      | Organizing data through positional fields                               |
| Contracted Struct | Defining an underlying type with mandatory construction-time processing |

Contracted structs additionally support ownership-based processing, chained transformations, and automatic unlayering.
