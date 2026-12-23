use std::cmp::Ordering;
use std::io; // io input/output library

fn main() {
    // fn main() is the entry point of the program
    // println! is a macro that prints text to the console
    println!("Guess the number!");
    let secret_number = rand::random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new(); // line has created a mutable variable that is currently bound to a new, empty instance of a String.

        // println!("The guess variable is currently: {}", guess); // print the current value of guess

        io::stdin()
            .read_line(&mut guess) // The full job of read_line is to take whatever the user types into standard input and append that into a string (without overwriting its contents), so we therefore pass that string as an argument. The string argument needs to be mutable so that the method can change the string’s content.
            .expect("Failed to read line"); // If read_line fails, the program will panic and display this message.

        // The & indicates that this argument is a reference, which gives you a way to let multiple parts of your code access one piece of data without needing to copy that data into memory multiple times.

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
