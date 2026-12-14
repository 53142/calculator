use crate::calculator::model::OPERATORS;
// Stores tokenization code for the calculator

// Convert input string to tokens that can be parsed by the program
pub fn tokenize(input: String) -> Vec<String> {
    let input: Vec<char> = input.trim().chars().collect();
    let mut output = Vec::new();

    // Temporary var for storing the chars of a num until it is completed created
    let mut num = Vec::new();

    // Temporary var for storing multichar operators
    let mut operators: Vec<char> = Vec::new();

    let mut prev_token: Option<char> = None;

    for char in input {
        match char {
            // See if the char is a single operator
            c if OPERATORS
                .iter()
                .filter(|o| o.operator.len() == 1)
                .any(|o| o.operator == c.to_string()) =>
            {
                // Number & multichar operators done now so add it to the output
                if !num.is_empty() {
                    output.push(num.iter().collect());
                } else if !operators.is_empty() {
                    output.push(operators.iter().collect());
                }

                // Reset vectors
                num.clear();
                operators.clear();

                output.push(char.to_string());
            }
            // Number or part of number
            '0'..='9' | '.' => {
                // End of multichar operators
                if !operators.is_empty() {
                    output.push(operators.iter().collect());

                    // Reset operators
                    operators.clear();
                }

                num.push(char);
            }
            // Send parentheses directly to output
            '(' | ')' => {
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
                if char == '(' && matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
                    output.push("*".to_string());
                }

                output.push(char.to_string());
            }

            // Add other chars to just be in array
            // Todo: prob deal with chars that shouldn't be here
            // I guess this could prob be done tho when the multichar operator is pushed to the output
            _ => {
                // println!("prob operator: {char}");
                // Finish num
                if !num.is_empty() {
                    output.push(num.iter().collect());
                    num.clear();
                }

                // Since doing a multichar function, if previous char is num or ')', then there is an implied multiplication
                if matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
                    output.push("*".to_string());
                }

                operators.push(char);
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

    output
}