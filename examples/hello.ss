// SimpleScript Example: Hello World
// A simple program to demonstrate basic syntax

// Define a greeting function
fn greet(name: string) {
    print("Hello, ${name}!")
}

// Define factorial
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

// Main program
greet("World")
greet("SimpleScript")

// Arrays
let numbers = [1, 2, 3, 4, 5]
for n in numbers {
    let result = factorial(n)
    print("${n}! = ${result}")
}

// Arithmetic
let x = 10
let y = 20
let sum = x + y
print("${x} + ${y} = ${sum}")

// Conditionals
if sum > 25 {
    print("Sum is large")
} else {
    print("Sum is small")
}
