# SimpleScript — A Simple Language that Compiles to Rust

## Vision
A scripting-language-style syntax that compiles to safe, idiomatic Rust code.
Think "JavaScript/Python feel" but produces Rust output.

## Core Language Principles
1. **All variables are immutable** — no `mut` anywhere
2. **No classes** — only functions for code reuse
3. **Function arguments are immutable**
4. **No pointers** — no references, no borrowing exposed to user
5. **No indentation-based scoping** — use `{ }` braces
6. **No hoisting** — functions must be defined before they are used
7. **Sequential execution** — code runs top to bottom

## Type System
- **Primitives**: `int`, `float`, `string`, `bool`
- **Compound**: `array` (homogeneous), `object` (string-keyed dict)
- **Type inference** with optional annotations

## Syntax Overview

```
// Variables (always immutable)
let x = 42
let name = "hello"
let pi = 3.14
let flag = true

// Arrays
let nums = [1, 2, 3]

// Objects (dict-like)
let person = { name: "Alice", age: 30 }

// Functions (must be defined before use)
fn add(a: int, b: int) -> int {
    return a + b
}

// Function calls
let result = add(1, 2)

// Print (built-in)
print("Hello, world!")
print(result)

// If/else
if x > 10 {
    print("big")
} else {
    print("small")
}

// For loops (iterate over arrays)
for item in nums {
    print(item)
}

// While loops
let counter = 0
while counter < 10 {
    print(counter)
    // Note: since everything is immutable, while loops
    // will use a functional-style internally
}

// String interpolation
let greeting = "Hello, ${name}!"
```

## Compiler Pipeline

```
Source Code (.ss)
    │
    ▼
[1. Lexer/Tokenizer]  →  Token Stream
    │
    ▼
[2. Parser]            →  AST (Abstract Syntax Tree)
    │
    ▼
[3. Semantic Analyzer] →  Validated AST (type-checked, no-hoist enforced)
    │
    ▼
[4. Code Generator]    →  Rust Source Code (.rs)
    │
    ▼
[5. Rust Compiler]     →  Binary (via `rustc` or `cargo`)
```

## Project Structure

```
src/
├── main.rs          # CLI entry point
├── lexer.rs         # Tokenizer
├── parser.rs        # Parser → AST
├── ast.rs           # AST node definitions
├── semantic.rs      # Semantic analysis (types, scoping, no-hoist)
├── codegen.rs       # Rust code generation
└── error.rs         # Error types and reporting
```

## Implementation Tasks (Ordered)

### Phase 1: Foundation
- [x] Create plan document
- [ ] Define token types (lexer.rs)
- [ ] Define AST node types (ast.rs)
- [ ] Define error types (error.rs)

### Phase 2: Lexer
- [ ] Implement tokenizer for all syntax elements
- [ ] Handle string literals, numbers, identifiers, keywords
- [ ] Handle operators and punctuation
- [ ] Line/column tracking for error messages

### Phase 3: Parser
- [ ] Parse variable declarations (`let`)
- [ ] Parse function definitions (`fn`)
- [ ] Parse expressions (arithmetic, comparison, logical)
- [ ] Parse control flow (if/else, for, while)
- [ ] Parse function calls
- [ ] Parse arrays and objects
- [ ] Operator precedence

### Phase 4: Semantic Analysis
- [ ] Scope tracking (no hoisting enforcement)
- [ ] Type inference and checking
- [ ] Ensure all variables are used immutably
- [ ] Function signature validation

### Phase 5: Code Generation
- [ ] Generate Rust `let` bindings (all immutable)
- [ ] Generate Rust functions
- [ ] Map SimpleScript types → Rust types
- [ ] Generate `HashMap` for objects, `Vec` for arrays
- [ ] Generate `main()` wrapper
- [ ] Handle `print` → `println!`

### Phase 6: CLI & Integration
- [ ] File reading
- [ ] Error display with line numbers
- [ ] Optional: invoke `rustc` to compile output
