# Prelude

The Rust [prelude](https://doc.rust-lang.org/std/prelude/index.html) is a collection of commonly used items that are automatically imported into every Rust program. This includes basic types, traits, and functions that are frequently used.

If a type you want to use isn't in the prelude, you have to bring that type into scope explicitly with a `use` statement.

# Entry Point

In Rust, the entry point of a program is the `main` function. This is where the execution of the program begins. Every Rust program must have a `main` function, and it is defined using the `fn` keyword:

The `fn` syntax declares a new function; the parentheses, `()`, indicate there are no parameters; and the curly bracket, `{`, starts the body of the function.

```rust
fn main() {
    // program logic goes here
}
```

# Functions

