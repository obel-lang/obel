# Memory Model

**This document are not yet final and may contain omissions.**

## 1. Overview

Obel uses a scope-based ownership model in which the lifetime of a value is determined by the scope in which it is created.

Unlike systems that allow references to extend the lifetime of their underlying data, Obel follows a strict lifetime rule: values are dropped at the end of their owning scope unless ownership is explicitly transferred.

The primary objective of this memory model is **memory safety and predictable resource management**, not memory efficiency.

Obel aims to prevent potential memory leaks, dangling references, invalid memory access, and other memory-related problems through compile-time ownership rules and deterministic destruction.

Memory efficiency, however, remains the developer's responsibility. Obel does not attempt to automatically optimize every allocation or minimize memory consumption at the expense of a simpler and safer ownership model.

The memory model is built around three fundamental concepts:

- Scope-bound lifetimes.
- Downward-only references.
- Explicit ownership recovery.

## 2. Scope-Bound Lifetimes

Every value is associated with the scope in which it is created. When that scope ends, all values still owned by it are dropped.

A value's lifetime cannot be extended merely by referencing it or accessing it from another scope. Its lifetime changes only when ownership is transferred.

For example:

```obel
fn process {
    {
        let buffer = allocate_buffer();
        use_buffer(&buffer);
    } // buffer is dropped here
}
```

The buffer is destroyed when its owning scope ends, regardless of whether it was accessed by nested scopes.

This establishes a deterministic destruction order based on scope boundaries.

## 3. Reference Rules

### 3.1. Downward-Only References

References can only be passed from an outer scope into a nested scope.

A reference cannot escape the scope that owns the underlying value. In particular, a reference cannot be returned from an inner scope to an outer scope unless it originates from an eligible function parameter.

For example:

```obel
fn process {
    let resource = create_resource();

    {
        inspect(&resource);
    }
}
```

The nested scope can access the resource through a reference, but it cannot transfer that reference outside the resource's owning scope.

This restriction prevents references from outliving the values they point to.

### 3.2. No Self-Referential Ownership

A value cannot be initialized using a reference to itself.

The underlying value must exist before another value can hold a reference to it. This prevents a value from depending on its own initialization or ownership.

### 3.3. References as Independent Values

A reference is itself a value and occupies memory independently of the data it references.

Creating a reference does not transfer ownership of the underlying value. The referenced value remains owned by its original scope and follows its original lifetime rules.

For example:

```obel
fn process {
    let data = create_data();
    let reference = &data;

    inspect(reference);
}
```

Here, `reference` and `data` are distinct values. The reference does not own the underlying data.

Consequently, dropping a reference does not drop the value it points to.

## 4. Function Reference Returns

Functions may return references, but only when those references originate from their parameters.

A function cannot return a reference to a locally created value because that value belongs to the function's own scope and is destroyed when execution leaves that scope.

For example:

```obel
fn select(first: &Data, second: &Data) &Data {
    if first.is_valid() {
        return first;
    }

    return second;
}
```

The returned reference originates from one of the function's parameters.

This restriction ensures that returned references always originate from values whose ownership exists outside the function.

## 5. Ownership Recovery

Obel provides an explicit mechanism for recovering ownership through the `own` binding modifier.

Normally, a function receives references and may return a reference to one of its parameters. This allows the caller to continue using the original values.

However, when ownership recovery is requested, the compiler generates an alternative version of the function that operates on owned values rather than references.

The alternative version receives ownership directly and returns an owned value.

### 5.1. Compiler-Generated Ownership Variants

Consider a function that accepts references and returns one of them:

```obel
fn select(first: &Data, second: &Data) &Data {
    if first.is_valid() {
        return first;
    }

    return second;
}
```

The compiler can generate an ownership-oriented variant conceptually equivalent to:

```obel
fn select(first: Data, second: Data) Data {
    if first.is_valid() {
        drop(second);
        return first;
    }

    drop(first);
    return second;
}
```

The generated variant has the following characteristics:

- Parameters are received as owned values instead of references.
- The returned value is transferred as an owned value.
- Parameters that are not returned are dropped inside the generated function.
- The returned value is no longer a reference.

Both versions implement the same logical operation but have different ownership contracts.

The compiler handles the generation and selection of the appropriate variant.

### 5.2. Ownership Transfer at the Call Site

When a function is called through an `own` binding, ownership is transferred to the ownership-oriented variant.

For example:

```obel
fn main {
    let primary = create_data();
    let secondary = create_data();

    let own selected = select(primary, secondary);

    // primary and secondary are no longer accessible.
    // selected now owns the returned data.
}
```

The original variables are no longer accessible to the caller after the transfer.

The returned value becomes owned by the scope receiving it. Consequently, it can be transferred again, including into an outer scope.

This allows ownership to move through function calls without extending the lifetime of borrowed data.

### 5.3. Ownership Requirements

Ownership recovery requires the calling scope to own the values whose ownership is being transferred.

A reference alone does not grant ownership, and the compiler cannot recover ownership from a value owned by an unrelated outer scope.

For example:

```obel
fn process(external: &Data) {
    let local = create_data();

    let own result = select(local, external);
    // Compilation error:
    // The current scope does not own external.
}
```

If the calling scope does not own the required value, the ownership-oriented call is invalid and results in a compilation error.

## 6. Memory Efficiency and Safety

Obel distinguishes memory safety from memory efficiency.

The memory model is designed to prevent memory-related errors rather than automatically optimize memory consumption.

### 6.1. Memory Safety as a Language Responsibility

Obel's ownership rules aim to prevent:

- Memory leaks caused by uncontrolled ownership.
- Dangling references.
- Use-after-free errors.
- Invalid ownership transfers.
- References outliving their underlying data.
- Unpredictable destruction behavior.

These guarantees are enforced through the language's ownership and scope rules.

### 6.2. Memory Efficiency as a Developer Responsibility

Obel does not guarantee that every program will use the minimum possible amount of memory.

Developers remain responsible for choosing appropriate data structures, avoiding unnecessary allocations, and managing memory usage according to their application's requirements.

The language prioritizes safety and predictable behavior over automatic memory optimization.

### 6.3. Reference and Pointer Overhead

References and pointers passed as function parameters generally do not require additional memory allocations.

A function can receive a pointer or reference to an existing value without creating another copy of the underlying data.

For example:

```obel
fn inspect(data: &LargeData) {
    // Accesses the existing data through a reference.
}

fn main() {
    let data = create_large_data();

    inspect(&data);
}
```

In this case, the function accesses the existing data rather than receiving a duplicate of the entire structure.

However, references stored as independent variables may occupy additional memory because they represent separate values.

The actual memory cost depends on the target architecture and pointer representation.

## 7. Memory Management Guarantees

Obel's memory model establishes the following guarantees:

1. **Deterministic destruction:** Values are dropped at the end of their owning scope unless ownership has been transferred.
2. **No implicit lifetime extension:** References cannot extend the lifetime of their underlying values.
3. **Reference safety:** References cannot escape their permitted scope boundaries.
4. **No self-referential initialization:** A value cannot own a reference to itself during its initialization.
5. **Controlled reference returns:** Functions can only return references originating from their parameters.
6. **Explicit ownership recovery:** Ownership can be recovered through `own`, using compiler-generated ownership-oriented function variants.
7. **Ownership exclusivity:** Once ownership is transferred, the previous owner can no longer access the transferred value.

## 8. Design Philosophy

Obel's memory model prioritizes predictable lifetimes, memory safety, and explicit ownership transitions.

Rather than allowing references to influence the lifetime of their underlying values, Obel keeps destruction tied to scope boundaries.

Ownership recovery provides an additional mechanism for transferring values through function calls without requiring the caller to manually reconstruct ownership relationships.

Memory efficiency is intentionally left to the developer. Obel focuses on preventing memory-related errors while providing a predictable foundation for resource management.

The result is a memory model centered on deterministic scope-based destruction, restricted references, and explicit ownership transfer.

## 9. Recommended Ownership Pattern

Obel encourages developers to keep data ownership within the main scope whenever possible.

Instead of transferring ownership between functions, developers are encouraged to pass references to functions and perform data-related operations within those functions.

```obel
fn validate(user: &User) {
    // Validate user data.
}

fn update(user: mut &User) {
    // Modify user data.
}

fn save(user: mut &User) {
    // Save user data.
}

fn main() {
    let mut user = create_user();

    validate(&user);
    update(&user);
    save(&user);

} // user is dropped here.
```

In this pattern, `main` retains ownership of the data throughout its lifetime. Functions receive references and perform their respective operations without taking ownership.

The main scope remains responsible for the lifetime of the data, while functions primarily act as processors that operate on references.

This is a design recommendation rather than a language requirement. It promotes predictable resource lifetimes and centralized ownership management.
