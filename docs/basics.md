# Basics of Rust

## Table of Contents

1. [Prelude](#prelude)
1. [Entry Point](#entry-point)
1. [Functions](#functions)
    1. [Statements and Expressions](#statements-and-expressions)
    1. [Functions with Return Values](#functions-with-return-values)

## Prelude

The Rust [prelude](https://doc.rust-lang.org/std/prelude/index.html) is a collection of commonly used items that are automatically imported into every Rust program. This includes basic types, traits, and functions that are frequently used.

If a type you want to use isn't in the prelude, you have to bring that type into scope explicitly with a `use` statement.

## Entry Point

In Rust, the entry point of a program is the `main` function. This is where the execution of the program begins. Every Rust program must have a `main` function, and it is defined using the `fn` keyword:

The `fn` syntax declares a new function; the parentheses, `()`, indicate there are no parameters; and the curly bracket, `{`, starts the body of the function.

```rust
fn main() {
    // program logic goes here
}
```

## Functions

Functions in Rust are declared using the `fn` keyword, followed by the function name, a list of parameters in parentheses, and a body enclosed in curly braces. Here is an example of a simple function:

```rust
fn main() {
    greet();
}

fn greet() {
    println!("Hello, world!");
}
```

Rust code uses snake case as the conventional style for function and variable names, in which all letters are lowercase and underscores separate words.

We can define functions to have parameters, which are special variables that are part of a function’s signature. When a function has parameters, you can provide it with concrete values for those parameters. Technically, the concrete values are called arguments, but in casual conversation, people tend to use the words parameter and argument interchangeably for either the variables in a function’s definition or the concrete values passed in when you call a function.

In function signatures, you must declare the type of each parameter.

```rust
fn main() {
    print_labeled_measurement(5, 'h');
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}
```

### Statements and Expressions

Function bodies are made up of a series of statements optionally ending in an expression. So far, the functions we’ve covered haven’t included an ending expression, but you have seen an expression as part of a statement.

- Statements are instructions that perform some action and do not return a value.
- Expressions evaluate to a resultant value.

Let’s look at some examples. We’ve actually already used statements and expressions. Creating a variable and assigning a value to it with the let keyword is a statement. In Listing 3-1, let y = 6; is a statement.

```rust
fn main() {
    let y = 6;
}
```

Statements do not return values. Therefore, you can’t assign a let statement to another variable, as the following code tries to do; you’ll get an error:

```rust
fn main() {
    let x = (let y = 6);
}
```

Expressions evaluate to a value and make up most of the rest of the code that you’ll write in Rust. Consider a math operation, such as 5 + 6, which is an expression that evaluates to the value 11. Expressions can be part of statements: In Listing 3-1, the 6 in the statement `let y = 6`; is an expression that evaluates to the value 6. Calling a function is an expression. Calling a macro is an expression. A new scope block created with curly brackets is an expression, for example:

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");
}
```

This expression:
```rust
{
    let x = 3;
    x + 1
}
```
is a block that, in this case, evaluates to 4. That value gets bound to y as part of the let statement

Expressions do not include ending semicolons. If you add a semicolon to the end of an expression, you turn it into a statement, and it will then not return a value.

### Functions with Return Values

Functions can return values to the code that calls them. We don’t name return values, but we must declare their type after an arrow (->). In Rust, the return value of the function is synonymous with the value of the final expression in the block of the body of a function. You can return early from a function by using the return keyword and specifying a value, but most functions return the last expression implicitly. Here’s an example of a function that returns a value:

```rust
fn five() -> i32 {
    5
}

fn main() {
    let x = five();

    println!("The value of x is: {x}");
}
```
