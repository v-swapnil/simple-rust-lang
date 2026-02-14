# SimpleScript (ssc)

A simple scripting language that compiles to Rust. Write code with a JavaScript/Python-like feel and produce safe, idiomatic Rust output.

## Features

- **Immutable by default** — all variables and function arguments are immutable
- **Type inference** with optional type annotations
- **String interpolation** — `"Hello, ${name}!"`
- **Functions** — defined before use (no hoisting)
- **Arrays** and **objects** (dict-like)
- **Control flow** — `if`/`else if`/`else`, `for..in`, `while`
- **Compiles to Rust** — generates `.rs` files, optionally invokes `rustc`

## Quick Start

### Build the compiler

```sh
cargo build --release
```

### Write a SimpleScript program

```
// hello.ss
fn greet(name: string) {
    print("Hello, ${name}!")
}

greet("World")

let numbers = [1, 2, 3]
for n in numbers {
    print(n)
}
```

### Compile and run

```sh
# Compile to Rust source
./target/release/ssc hello.ss

# Compile to Rust and run immediately
./target/release/ssc hello.ss --run

# Print generated Rust code to stdout
./target/release/ssc hello.ss --emit-rust

# Write output to a specific file
./target/release/ssc hello.ss --output out.rs
```

## Language Overview

### Variables

```
let x = 42
let name: string = "Alice"
let scores = [90, 85, 100]
```

### Functions

```
fn add(a: int, b: int) -> int {
    return a + b
}

let result = add(3, 4)
```

### Control Flow

```
if score >= 90 {
    print("Grade: A")
} else if score >= 80 {
    print("Grade: B")
} else {
    print("Grade: F")
}

for item in items {
    print(item)
}

while condition {
    print("looping")
}
```

### String Interpolation

```
let name = "Alice"
let age = 30
print("${name} is ${age} years old")
```

### Built-in Functions

| Function                | Description                    |
|-------------------------|--------------------------------|
| `print(expr)`           | Print to stdout with newline   |
| `len(array_or_string)`  | Return length                  |
| `to_string(expr)`       | Convert value to string        |

### Type Mapping

| SimpleScript | Rust         |
|-------------|--------------|
| `int`       | `i64`        |
| `float`     | `f64`        |
| `string`    | `String`     |
| `bool`      | `bool`       |
| `[int]`     | `Vec<i64>`   |
| `object`    | `HashMap<…>` |

### Operators

| Category    | Operators                    |
|-------------|------------------------------|
| Arithmetic  | `+` `-` `*` `/` `%`         |
| Comparison  | `==` `!=` `>` `<` `>=` `<=` |
| Logical     | `and` `or` `not`             |

## Compiler Pipeline

```
Source (.ss)  →  Lexer  →  Parser  →  Semantic Analyzer  →  Code Generator  →  Rust (.rs)
```

1. **Lexer** — tokenizes source into a token stream
2. **Parser** — builds an AST from tokens
3. **Semantic Analyzer** — validates scoping, function arity, and duplicate definitions
4. **Code Generator** — emits idiomatic Rust source code

## Project Structure

```
src/
├── main.rs          # CLI entry point
├── lexer.rs         # Tokenizer
├── parser.rs        # Parser → AST
├── ast.rs           # AST node definitions
├── semantic.rs      # Semantic analysis
├── codegen.rs       # Rust code generation
└── error.rs         # Error types and reporting

examples/
├── hello.ss         # Hello world & factorial demo
└── basics.ss        # Variables, arrays, control flow

docs/
├── PLAN.md          # Project plan and design decisions
├── SYNTAX.md        # Full syntax specification
└── COMPILATION_MAPPING.md  # SimpleScript → Rust mapping reference
```

## Examples

See the [examples/](examples/) directory:

- [hello.ss](examples/hello.ss) — greeting function, factorial, loops, conditionals
- [basics.ss](examples/basics.ss) — variables, arrays, comparisons, functions

Run an example:

```sh
cargo run -- examples/hello.ss --run
```

## Running Tests

```sh
cargo test
```

## License

MIT