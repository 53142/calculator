use std::ops::Add;

use crate::calculator::model::{FUNCTIONS, OPERATORS, UNITS};
// Stores tokenization code for the calculator

// Convert input string to tokens that can be parsed by the program
pub fn tokenize(input: &str) -> Result<Vec<String>, &'static str> {
    let input: Vec<char> = input.trim().chars().collect();
    let mut output = Vec::new();

    // Temporary var for storing the chars of a num until it is completed created
    let mut num = Vec::new();

    // Temporary var for storing multichar operators
    let mut operators: Vec<char> = Vec::new();

    let mut prev_token: Option<char> = None;

    let mut prev_num = false;
    let mut units_cache: Vec<char> = Vec::new();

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
                        || prev_token
                            .ok_or("Unable to get previous token")?
                            .to_string()
                            == "(")
                {
                    // println!("Unary minus");
                    output.push("u-".to_string());
                } else {
                    output.push(char.to_string());
                }
                units_cache.clear();
            }
            // Number or part of number
            '0'..='9' | '.' => {
                // println!("Num");

                if !operators.is_empty() {
                    // First verify it's not part of a multichar operation
                    let full_input = operators
                        .clone()
                        .into_iter()
                        .collect::<String>()
                        .add(&char.to_string());
                    // Existing function contains it so user is prob typing function
                    if FUNCTIONS
                        .iter()
                        .any(|f| f.function.starts_with(&full_input))
                    {
                        operators.push(char);
                        continue;
                    }

                    // End of multichar operators
                    output.push(operators.iter().collect());

                    // Reset operators
                    operators.clear();
                }

                num.push(char);
                prev_num = true;
                units_cache.clear();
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
                    // println!("Implied multiplication");
                    output.push("*".to_string());
                }

                output.push(char.to_string());
                units_cache.clear();
            }
            // Ignore whitespace
            c if c.is_whitespace() => {}
            // Add other chars to just be in array
            _ => {
                // TODO: VALIDATE ALL THIS LOGIC
                // println!("Other char: {}", char);

                // If char is part of a unit, then it needs to be cached
                // and if the char finishes the unit, combined with the num

                // Number just typed before this char or char sequence
                if prev_num {
                    // println!("Prev num");
                    units_cache.push(char);
                    // println!("Units cache: {:?}", units_cache);
                    // Check if char or char sequence is part of num
                    if UNITS
                        .iter()
                        .any(|u| u.unit.starts_with(&units_cache.iter().collect::<String>()))
                    {
                        // If units cache entirely matches the unit, then the user typed a unit so add it to the nums
                        if UNITS
                            .iter()
                            .any(|u| u.unit == &units_cache.iter().collect::<String>())
                        {
                            num.append(&mut units_cache);
                        }
                        continue;
                    } else {
                        // Finish num
                        if !num.is_empty() {
                            output.push(num.iter().collect());
                            num.clear();
                        }

                        // Re-evaluate items in unit cache bc they weren't actually a unit
                        for char in &units_cache {
                            // Since doing a multichar function, if previous char is a number or ')', then there is an implied multiplication
                            if matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
                                // println!("Implied multiplcation");
                                output.push("*".to_string());
                            }

                            // Lowercase chars in order to correctly process capitalized functions like `SIN`
                            operators.push(char.to_ascii_lowercase());
                        }

                        units_cache.clear();
                    }
                } else {
                    // Finish num
                    if !num.is_empty() {
                        output.push(num.iter().collect());
                        num.clear();
                    }
                    // Since doing a multichar function, if previous char is a number or ')', then there is an implied multiplication
                    if matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
                        // println!("Implied multiplcation");
                        output.push("*".to_string());
                    }

                    // Lowercase chars in order to correctly process capitalized functions like `SIN`
                    operators.push(char.to_ascii_lowercase());

                    units_cache.clear();
                }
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
