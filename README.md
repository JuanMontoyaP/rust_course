# Rust Course

This repository represents the notes and exercises for the Rust course.

## Theory
1. [Prelude](./docs/basics.md#prelude)
1. [Entry Point](./docs/basics.md#entry-point)
1. [Variables & Mutability](./docs/variables.md)
    1. [Declaring Constants](./docs/variables.md#declaring-constants)
    1. [Shadowing](./docs/variables.md#shadowing)
    1. [Data Types](./docs/variables.md#data-types)
        1. [Scalar Types](./docs/variables.md#scalar-types)
        1. [Compound Types](./docs/variables.md#compound-types)
1. [Functions](./docs/basics.md#functions)
1. [Control Flow](./docs/control_flow.md)
    1. [If Expressions](./docs/control_flow.md#if-expressions)
        1. [Handling Multiple Conditions with else if](./docs/control_flow.md#handling-multiple-conditions-with-else-if)
        1. [Using if in a let Statement](./docs/control_flow.md#using-if-in-a-let-statement)
    1. [Repetition with Loops](./docs/control_flow.md#repetition-with-loops)
        1. [Repeating Code with `loop`](./docs/control_flow.md#repeating-code-with-loop)
        1. [Streamlining Conditional Loops with while](./docs/control_flow.md#streamlining-conditional-loops-with-while)
        1. [Looping Through a Collection with for](./docs/control_flow.md#looping-through-a-collection-with-for)

1. [References](./01_guessing_game/README.md#references)
1. [Error Handling](./01_guessing_game/README.md#error-handling)
1. [Printing Values with `println!` Placeholders](./01_guessing_game/README.md#printing-values-with-println-placeholders)
1. [Crates and Packages](./01_guessing_game/README.md#crates-and-packages)
1. [`Match` Expression](./01_guessing_game/README.md#match-expression)
1. [References and Borrowing](./references_and_borrowing/README.md)
1. [Structs](./structs/README.md)
1. [Enums](./enums/README.md)
1. [Pattern Matching](./pattern_matching/README.md)
1. [Modules](./modules/README.md)
1. [Crates and Packages](./crates_and_packages/README.md)
1. [Error Handling](./error_handling/README.md)
1. [Generics](./generics/README.md)
1. [Traits](./traits/README.md)
1. [Macros](./macros/README.md)
1. [Concurrency](./concurrency/README.md)
1. [Async Programming](./async_programming/README.md)


## Exercises

1. [Guessing Game](./01_guessing_game/README.md)
1. [Fibonacci](./02_fibonacci/README.md)

## Cargo Commands

- `cargo build` - Compiles the current project.
- `cargo run` - Compiles and runs the current project.
- `cargo check` - Checks the project for errors without producing an executable.
- `cargo test` - Runs the tests for the project.
- `cargo update` - Updates dependencies as specified in `Cargo.toml`.
- `cargo clean` - Removes the target directory with compiled artifacts.
- `cargo doc --open` - Generates documentation for the project.

## Bibliography

- [The Rust Programming Language](https://doc.rust-lang.org/book/title-page.html)
- [Comprehensive Rust 🦀](https://google.github.io/comprehensive-rust/index.html)
