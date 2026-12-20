use std::ops::Add;

use crate::calculator::model::{FUNCTIONS, OPERATORS};
// Stores tokenization code for the calculator

// Convert input string to tokens that can be parsed by the program
pub fn tokenize(input: &str) -> Result<Vec<String>, ()> {
    let input: Vec<char> = input.trim().chars().collect();
    let mut output = Vec::new();

    // Temporary var for storing the chars of a num until it is completed created
    let mut num = Vec::new();

    // Temporary var for storing multichar operators
    let mut operators: Vec<char> = Vec::new();

    let mut prev_token: Option<char> = None;

    for char in input {
        // println!("char: {char}");
        match char {
            // See if the char is a single operator
            c if OPERATORS.iter().any(|o| o.operator == c.to_string()) => {
                // println!("Operator");
                // Number & multichar operators done now so add it to the output
                if !num.is_empty() {
                    output.push(num.iter().collect());
                } else if !operators.is_empty() {
                    output.push(operators.iter().collect());
                }

                // Reset vectors
                num.clear();
                operators.clear();

                // Check for unary minus
                // If current token is '-' and it is the start or the prev token is an operator or a left parenthesis
                if c == '-'
                    && (prev_token == None
                        || OPERATORS
                            .iter()
                            .filter(|o| o.operator.len() == 1) // filter by operators with length of 1 to not get the unary minus operator
                            .any(|o| o.operator == prev_token.unwrap().to_string())
                        || prev_token.ok_or(())?.to_string() == "(")
                {
                    // println!("Unary minus");
                    output.push("u-".to_string());
                } else {
                    output.push(char.to_string());
                }
            }
            // Number or part of number
            '0'..='9' | '.' => {
                // println!("Num");

                if !operators.is_empty() {
                    // First verify it's not part of a multichar operation
                    let full_input = operators.clone().into_iter().collect::<String>().add(&char.to_string());     
                    // Existing function contains it so user is prob typing function
                    if FUNCTIONS.iter().any(|f| f.function.starts_with(&full_input)) {
                        operators.push(char);
                        continue;
                    }               

                    // End of multichar operators
                    output.push(operators.iter().collect());

                    // Reset operators
                    operators.clear();
                }

                num.push(char);
            }
            // Send parentheses and commas directly to output
            '(' | ')' | ',' => {
                // println!("Parnetheses");
                // Finish num
                if !num.is_empty() {
                    output.push(num.iter().collect());
                    num.clear();
                }
                // End of multichar operators
                if !operators.is_empty() {
                    output.push(operators.iter().collect());

                    // Reset operators
                    operators.clear();
                }

                // If current char is '(' and previous char is num or ')', then there is an implied multiplication
                if char == '(' && (matches!(prev_token, Some('0'..='9')) || prev_token == Some(')'))
                {
                    println!("Implied multiplication");
                    output.push("*".to_string());
                }

                output.push(char.to_string());
            }
            // Ignore whitespace
            c if c.is_whitespace() => {}
            // Add other chars to just be in array
            _ => {
                println!("Other char: {}", char);
                // Finish num
                if !num.is_empty() {
                    output.push(num.iter().collect());
                    num.clear();
                }

                // Since doing a multichar function, if previous char is a number or ')', then there is an implied multiplication
                if matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
                    println!("Implied multiplcation");
                    output.push("*".to_string());
                }

                // Lowercase chars in order to correctly process capitalized functions like `SIN`
                operators.push(char.to_ascii_lowercase());
            }
        }

        prev_token = Some(char);
    }

    // Push any left-over numbers or operators to the output in case the query ends with a number or operator
    if !num.is_empty() {
        output.push(num.iter().collect());
    }

    if !operators.is_empty() {
        output.push(operators.iter().collect());
    }

    Ok(output)
}
