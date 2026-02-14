// SimpleScript Example: Basic operations
// Shows variables, arrays, objects, and control flow

// Basic variables
let name = "Alice"
let age = 30
let pi = 3.14159
let is_active = true

print("Name: ${name}")
print("Age: ${age}")

// Array operations
let fruits = ["apple", "banana", "cherry"]
print("Fruits:")
for fruit in fruits {
    print("  - ${fruit}")
}

// Comparisons and logic
let score = 85
if score >= 90 {
    print("Grade: A")
} else if score >= 80 {
    print("Grade: B")
} else if score >= 70 {
    print("Grade: C")
} else {
    print("Grade: F")
}

// Functions
fn max(a: int, b: int) -> int {
    if a > b {
        return a
    }
    return b
}

fn min(a: int, b: int) -> int {
    if a < b {
        return a
    }
    return b
}

let bigger = max(10, 20)
let smaller = min(10, 20)
print("Max of 10, 20 = ${bigger}")
print("Min of 10, 20 = ${smaller}")
