use std::io::{self, Write};

mod calculator;

// Main function to handle user input and interfacing with calculator
fn main() {
    print!("Enter an expression to evaluate: ");
    // Immediately display print output
    std::io::stdout().flush().expect("Could not flush stdout!");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line!");

    // Print answer
    println!(
        "{:?}",
        calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
            calculator::tokenize::tokenize(input)
        ))
    );
}
