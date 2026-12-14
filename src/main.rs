use std::{
    env,
    io::{self, Write},
};

mod calculator;
mod test;

// Main function to handle user input and interfacing with calculator
fn main() {
    let args: Vec<String> = env::args().collect();

    let mut input = String::new();
    // If there are args that are passed in (first one is the program path)
    if args.len() > 1 {
        input = <String as Clone>::clone(&args[1]);
    } else {
        print!("Enter an expression to evaluate: ");
        // Immediately display print output
        std::io::stdout().flush().expect("Could not flush stdout!");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line!");
    }

    // Print final answer
    println!(
        "{}",
        calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
            calculator::tokenize::tokenize(input)
        ))
    );
}
