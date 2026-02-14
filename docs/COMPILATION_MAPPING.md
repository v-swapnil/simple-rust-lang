# Compilation Mapping: SimpleScript → Rust

This document details how each SimpleScript construct maps to Rust code.

## Variables

### SimpleScript
```
let x = 42
let name = "hello"
```

### Rust Output
```rust
let x: i64 = 42;
let name: String = String::from("hello");
```

## Functions

### SimpleScript
```
fn add(a: int, b: int) -> int {
    return a + b
}
```

### Rust Output
```rust
fn add(a: i64, b: i64) -> i64 {
    return a + b;
}
```

## Print

### SimpleScript
```
print("Hello world")
print(x)
print("Value is ${x}")
```

### Rust Output
```rust
println!("Hello world");
println!("{}", x);
println!("Value is {}", x);
```

## Arrays

### SimpleScript
```
let nums = [1, 2, 3]
let val = nums[0]
```

### Rust Output
```rust
let nums: Vec<i64> = vec![1, 2, 3];
let val: i64 = nums[0];
```

## Objects

### SimpleScript
```
let person = { name: "Alice", age: 30 }
let n = person.name
```

### Rust Output (using struct or HashMap)
```rust
// Option 1: HashMap
use std::collections::HashMap;
let mut person_map: HashMap<String, String> = HashMap::new();
person_map.insert(String::from("name"), String::from("Alice"));
// ... this gets complex with mixed types

// Option 2: Generate a struct (better)
// We'll use serde_json::Value for simplicity in v1
// or generate anonymous structs
```

**Decision for v1**: Use `serde_json::Value` or a simple enum-based value type for objects.
For v2, we can generate proper Rust structs.

## Control Flow

### If/Else
```
// SimpleScript
if x > 10 {
    print("big")
} else {
    print("small")
}
```
```rust
// Rust
if x > 10 {
    println!("big");
} else {
    println!("small");
}
```

### For Loop
```
// SimpleScript
for item in nums {
    print(item)
}
```
```rust
// Rust
for item in &nums {
    println!("{}", item);
}
```

### While Loop
```
// SimpleScript
while condition {
    print("looping")
}
```
```rust
// Rust
while condition {
    println!("looping");
}
```

## Logical Operators

| SimpleScript | Rust   |
|-------------|--------|
| `and`       | `&&`   |
| `or`        | `\|\|` |
| `not`       | `!`    |

## Type Mapping

| SimpleScript | Rust           |
|-------------|----------------|
| `int`       | `i64`          |
| `float`     | `f64`          |
| `string`    | `String`       |
| `bool`      | `bool`         |
| `[int]`     | `Vec<i64>`     |
| `[string]`  | `Vec<String>`  |
| `object`    | `HashMap<...>` |

## Program Wrapping

All top-level SimpleScript code gets wrapped in `fn main()`:

```
// SimpleScript
let x = 42
print(x)
```

```rust
// Rust output
fn main() {
    let x: i64 = 42;
    println!("{}", x);
}
```

Functions defined at top level stay at top level in Rust:

```
// SimpleScript
fn add(a: int, b: int) -> int {
    return a + b
}
let result = add(1, 2)
print(result)
```

```rust
// Rust output
fn add(a: i64, b: i64) -> i64 {
    return a + b;
}

fn main() {
    let result: i64 = add(1, 2);
    println!("{}", result);
}
```
