# SimpleScript Syntax Specification

## File Extension
`.ss`

## Comments
```
// Single line comment only
```

## Keywords
```
let, fn, return, if, else, for, in, while, true, false, print
```

## Types
```
int       →  Rust i64
float     →  Rust f64
string    →  Rust String
bool      →  Rust bool
array     →  Rust Vec<T>
object    →  Rust HashMap<String, T>
```

## Variable Declaration
```
let <name> = <expression>
let <name>: <type> = <expression>
```
All variables are **immutable**. There is no `var` or `mut` keyword.

### Examples
```
let x = 42
let name: string = "Alice"
let scores = [90, 85, 100]
let config = { debug: true, level: 3 }
```

## Functions
```
fn <name>(<param>: <type>, ...) -> <return_type> {
    <body>
}

fn <name>(<param>: <type>, ...) {
    <body>
}
```

### Rules
- Must be defined **before** any call site (no hoisting)
- Arguments are **immutable**
- Return type is optional (defaults to void/unit)

### Examples
```
fn greet(name: string) {
    print("Hello, ${name}!")
}

fn add(a: int, b: int) -> int {
    return a + b
}

// OK — greet is defined above
greet("Alice")
let sum = add(3, 4)
```

## Expressions

### Arithmetic
```
+  -  *  /  %
```

### Comparison
```
==  !=  >  <  >=  <=
```

### Logical
```
and  or  not
```
(We use words instead of `&&`, `||`, `!` for readability)

### String Interpolation
```
let msg = "Hello, ${name}! You are ${age} years old."
```

## Control Flow

### If/Else
```
if <condition> {
    <body>
} else if <condition> {
    <body>
} else {
    <body>
}
```

### For Loop
```
for <item> in <iterable> {
    <body>
}
```
Only iterates over arrays. The loop variable is immutable.

### While Loop
```
while <condition> {
    <body>
}
```

## Arrays
```
let nums = [1, 2, 3, 4, 5]
let names = ["Alice", "Bob"]
```
- Homogeneous (all elements same type)
- Access: `nums[0]`
- Arrays are immutable (no push/pop)

## Objects
```
let person = {
    name: "Alice",
    age: 30,
    active: true
}
```
- String keys, values can be any type (but consistent per key)
- Access: `person.name` or `person["name"]`
- Objects are immutable (no adding/removing keys)

## Built-in Functions
```
print(<expression>)       // prints to stdout with newline
len(<array_or_string>)    // returns length
to_string(<expression>)   // converts to string
```

## Operator Precedence (highest to lowest)
1. `not` (unary)
2. `*`, `/`, `%`
3. `+`, `-`
4. `>`, `<`, `>=`, `<=`
5. `==`, `!=`
6. `and`
7. `or`

## Program Structure
A SimpleScript file is a sequence of:
1. Function definitions
2. Variable declarations
3. Expressions / statements

All executed **top to bottom**. No implicit `main()` — the compiler wraps top-level code in Rust's `fn main()`.

## Example Complete Program
```
// Define helper functions first
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

fn greet(name: string) {
    print("Hello, ${name}!")
}

// Main program flow
greet("World")

let numbers = [1, 2, 3, 4, 5]
for n in numbers {
    let result = factorial(n)
    print("${n}! = ${result}")
}

let config = {
    name: "SimpleScript",
    version: 1
}

print("Language: ${config.name}")
```
