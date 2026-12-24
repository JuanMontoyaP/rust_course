# Control Flow

## Table of Contents
1. [If Expressions](#if-expressions)
    1. [Handling Multiple Conditions with else if](#handling-multiple-conditions-with-else-if)
    1. [Using if in a let Statement](#using-if-in-a-let-statement)
1. [Repetition with Loops](#repetition-with-loops)
    1. [Repeating Code with `loop`](#repeating-code-with-loop)
        1. [Returning Values from Loops](#returning-values-from-loops)
        1. [Disambiguating with Loop Labels](#disambiguating-with-loop-labels)
    1. [Streamlining Conditional Loops with while](#streamlining-conditional-loops-with-while)
    1. [Looping Through a Collection with for](#looping-through-a-collection-with-for)

## If Expressions

An `if` expression allows you to branch your code depending on conditions.

```rust
fn main() {
    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}
```

Blocks of code associated with the conditions in `if` expressions are sometimes called *arms*, similar to the arms in a `match` expression.

It’s also worth noting that the condition in this code **must** be a bool. If the condition isn’t a bool, we’ll get an error.

```rust
fn main() {
    let number = 3;

    if number { // Error: Won't compile because the condition is not a bool
        println!("number was three");
    }
}
```

You must be explicit and always provide if with a Boolean as its condition. If we want the if code block to run only when a number is not equal to 0, for example, we can change the if expression to the following:

```rust
fn main() {
    let number = 3;

    if number != 0 {
        println!("number was something other than zero");
    }
}
```

### Handling Multiple Conditions with else if

You can use multiple conditions by combining `if` and `else` in an `else if` expression.

```rust
fn main() {
    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}
```

Rust only executes the block for the first true condition, and once it finds one, it doesn’t even check the rest.

Using too many else if expressions can clutter your code, so if you have more than one, you might want to refactor your code. Chapter 6 describes a powerful Rust branching construct called match for these cases.

### Using if in a let Statement

Because `if` is an expression, we can use it on the right side of a `let` statement to assign the outcome to a variable.

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");
}
```

Remember that blocks of code evaluate to the last expression in them, and numbers by themselves are also expressions. In this case, the value of the whole if expression depends on which block of code executes. This means the values that have the potential to be results from each arm of the if must be the same type. Otherwise, the compiler will produce an error.

```rust
fn main() {
    let condition = true;

    let number = if condition { 5 } else { "six" }; // error: could not compile `branches` (bin "branches") due to 1 previous error

    println!("The value of number is: {number}");
}
```

## Repetition with Loops

Rust has three kinds of loops: `loop`, `while`, and `for`.

### Repeating Code with `loop`

The `loop` keyword tells Rust to execute a block of code over and over again either forever or until you explicitly tell it to stop.

```rust
fn main() {
    loop {
        println!("again!");
    }
}
```

You can place the `break` keyword within the loop to tell the program when to stop executing the loop. We also use `continue`, which in a loop tells the program to skip over any remaining code in this iteration of the loop and go to the next iteration.

#### Returning Values from Loops

One of the uses of a loop is to retry an operation you know might fail, such as checking whether a thread has completed its job. You might also need to pass the result of that operation out of the loop to the rest of your code. To do this, you can add the value you want returned after the `break` expression you use to stop the loop; that value will be returned out of the loop so that you can use it.

```rust
fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}"); // The result is 20
}
```

You can also `return` from inside a loop. While `break` only exits the current loop, `return` always exits the current function.

#### Disambiguating with Loop Labels

If you have loops within loops, break and continue apply to the innermost loop at that point. You can optionally specify a loop label on a loop that you can then use with break or continue to specify that those keywords apply to the labeled loop instead of the innermost loop. Loop labels must begin with a single quote.

```rust
fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}
```

### Streamlining Conditional Loops with while

A program will often need to evaluate a condition within a loop. While the condition is true, the loop runs. When the condition ceases to be true, the program calls break, stopping the loop. It’s possible to implement behavior like this using a combination of `loop`, `if`, `else`, and `break`; you could try that now in a program, if you’d like. However, this pattern is so common that Rust has a built-in language construct for it, called a while loop.

```rust
fn main() {
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}
```

### Looping Through a Collection with for

You can use a for loop and execute some code for each item in a collection.

```rust
fn main() {
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }
}
```

The `for` can be more efficient than the while loop because it avoids the need to manually manage the loop variable and the condition.

```rust
fn main() {
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}
```
