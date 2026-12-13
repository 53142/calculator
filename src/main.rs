mod calculator;

// Main function to handle user input and interfacing with calculator
fn main() {
    println!("Enter an expression to evaluate:");

    // // Tokenization test
    // println!(
    //     "{:?}",
    //     calculator::tokenize("122222222221.032+31.123/2*x.4sin*4-^3".to_string())
    // );

    println!(
        "{:?}",
        calculator::calculator::infix_to_postfix(vec![
            "(".to_string(),
            "2".to_string(),
            "+".to_string(),
            "2".to_string(),
            ")".to_string(),
            "-".to_string(),
            "3".to_string(),
            "/".to_string(),
            "1".to_string(),
            "-".to_string(),
            "sin".to_string(),
            "(".to_string(),
            "3".to_string(),
            ")".to_string(),
        ])
    );

    // Should evaluate to 3
    println!(
        "{:?}",
        calculator::evaluate::evaluate(vec![
            "2".to_string(),
            "2".to_string(),
            "+".to_string(),
            "3".to_string(),
            "1".to_string(),
            "/".to_string(),
            "-".to_string(),
            "3".to_string(),
            "sin".to_string(),
            "-".to_string(),
        ])
    )
}
