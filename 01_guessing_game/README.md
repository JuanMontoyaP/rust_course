# Guessing the Number Game

This is a simple guessing game implemented in Rust. The program will prompt the user to guess a number, and it will provide feedback on the user's guess.

## How to Play

1. Run the program.
2. Enter your guess when prompted.
3. The program will tell you if your guess is correct or not.

## Theory

### Prelude

The Rust [prelude](https://doc.rust-lang.org/std/prelude/index.html) is a collection of commonly used items that are automatically imported into every Rust program. This includes basic types, traits, and functions that are frequently used.

If a type you want to use isn't in the prelude, you have to bring that type into scope explicitly with a `use` statement.

### Entry Point

In Rust, the entry point of a program is the `main` function. This is where the execution of the program begins. Every Rust program must have a `main` function, and it is defined using the `fn` keyword:

The `fn` syntax declares a new function; the parentheses, `()`, indicate there are no parameters; and the curly bracket, `{`, starts the body of the function.

```rust
fn main() {
    // program logic goes here
}
```

### Variables & Mutability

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

#### Declaring Constants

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

#### Shadowing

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

### References

The `&` indicates that this argument is a reference, which gives you a way to let multiple parts of your code access one piece of data without needing to copy that data into memory multiple times.

```rust
fn main() {
    let mut guess = String::new();
    std::io::stdin().read_line(&mut guess).expect("Failed to read line");
}
```

Like variables, references are immutable by default. Hence, you need to write &mut guess rather than &guess to make it mutable.

### Error Handling

In Rust, error handling is typically done using the `Result` type, which represents either a success (`Ok`) or an error (`Err`). The `expect` method is a convenient way to handle errors by causing the program to panic with a custom message if an error occurs.

For example, when reading a line from standard input, `read_line` returns a `Result`. Using `expect` allows us to handle any potential errors immediately:

```rust
use std::io;

fn main() {
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
}
```

An instance of `Result` has an expect method that you can call. If this instance of `Result` is an `Err` value, expect will cause the program to crash and display the message that you passed as an argument to expect. If the `read_line` method returns an `Err`, it would likely be the result of an error coming from the underlying operating system. If this instance of `Result` is an `Ok` value, expect will take the return value that `Ok` is holding and return just that value to you so that you can use it.

### Printing Values with `println!` Placeholders

The `println!` macro allows you to print text to the console. You can include placeholders in the text using curly braces `{}` and provide values to fill those placeholders.

```rust
fn main() {
    let apples = 5;
    println!("I have {} apples.", apples);
}
```

### Crates and Packages

In Rust, a crate is a compilation unit, and a package is a collection of crates. Crates can be either binary or library crates. The `Cargo.toml` file is used to manage dependencies and metadata for a package.

To add an external crate to your project, you include it in the `Cargo.toml` file under `[dependencies]`:

```toml
[dependencies]
rand = "0.10.1"
```

Then, in your Rust code, you can use the crate by adding an `extern crate` declaration (for older editions) or directly using `use` statements:

```rust
use rand::Rng;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is: {}", secret_number);
}
```

In this case, we specify the rand crate with the semantic version specifier `0.10.1`. Cargo understands Semantic Versioning (sometimes called SemVer), which is a standard for writing version numbers. The specifier `0.10.1` is actually shorthand for `^0.10.1`, which means any version that is at least `0.10.1` but below `0.11.0`.

When you do want to update a crate, Cargo provides the command `cargo update`, which will ignore the `Cargo.lock` file and figure out all the latest versions that fit your specifications in `Cargo.toml`. Cargo will then write those versions to the `Cargo.lock` file.


### `Match` Expression

A `match` expression is made up of arms. An arm consists of a pattern to match against, and the code that should be run if the value given to `match` fits that arm’s pattern. Rust takes the value given to `match` and looks through each arm’s pattern in turn. Patterns and the `match` construct are powerful Rust features: They let you express a variety of situations your code might encounter, and they make sure you handle them all.
