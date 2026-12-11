mod calculator;

// Main function to handle user input and interfacing with calculator
fn main() {
    println!("Enter an expression to evaluate:");

    // Tokenization test
    println!(
        "{:?}",
        calculator::tokenize("122222222221.032+31.123/2*x.4sin*4-^3".to_string())
    );
}
