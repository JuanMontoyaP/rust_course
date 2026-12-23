# Variables & Mutability

We use the let statement to create the variable. Here’s an example:

```rust
let apple = 5;
```

This line creates a new variable named `apple` and binds it to the value `5`. In Rust, variables are immutable by default, meaning once we give the variable a value, the value won’t change.

To make a variable mutable, we add mut before the variable name:

```rust
let apples = 5; // immutable
let mut bananas = 5; // mutable
```

When a variable is immutable, once a value is bound to a name, you can’t change that value.

```rust
fn main() {
    let x = 5;
    println!("The value of x is: {x}");
    x = 6; // error: cannot assign twice to immutable variable `x`
    println!("The value of x is: {x}");
}
```

Although variables are immutable by default, you can make them mutable by adding `mut` in front of the variable name.

```rust
fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}
```

## Declaring Constants

Like immutable variables, constants are values that are bound to a name and are not allowed to change, but there are a few differences between constants and variables.

- First, you aren’t allowed to use mut with constants. Constants aren’t just immutable by default—they’re always immutable.

- You declare constants using the `const` keyword instead of the `let` keyword, and the type of the value must be annotated.

- Constants can be declared in any scope, including the global scope, which makes them useful for values that many parts of code need to know about.

- The last difference is that constants may be set only to a constant expression, not the result of a value that could only be computed at runtime.

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```

Rust’s naming convention for constants is to use all uppercase with underscores between words. The compiler is able to evaluate a limited set of operations at compile time, which lets us choose to write out this value in a way that’s easier to understand and verify, rather than setting this constant to the value 10,800.

Constants are valid for the entire time a program runs, within the scope in which they were declared.

## Shadowing

You can declare a new variable with the same name as a previous variable. Rustaceans say that the first variable is shadowed by the second, which means that the second variable is what the compiler will see when you use the name of the variable.

In effect, the second variable overshadows the first, taking any uses of the variable name to itself until either it itself is shadowed or the scope ends. We can shadow a variable by using the same variable’s name and repeating the use of the let keyword as follows:

```rust
fn main() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}"); // x = 12
        // The value of x here is the one declared in the inner scope, which shadows the outer x.
    }

    println!("The value of x is: {x}"); // x = 6
    // The value of x here is the one declared in the outer scope, which was shadowed by the inner x temporarily.
}
```

Shadowing is different from marking a variable as `mut` because we’ll get a compile-time error if we accidentally try to reassign to this variable without using the `let` keyword. By using `let`, we can perform a few transformations on a value but have the variable be immutable after those transformations have completed.

The other difference between `mut` and shadowing is that because we’re effectively creating a new variable when we use the `let` keyword again, we can change the type of the value but reuse the same name.
