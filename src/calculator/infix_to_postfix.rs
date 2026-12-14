use crate::calculator::model::{CONSTANTS, FUNCTIONS, OPERATORS};

// Convert the infix tokens to postfix for evaluation
// Uses the Shunting Yard Algorithm
// Implementation from https://en.wikipedia.org/wiki/Shunting_yard_algorithm
pub fn infix_to_postfix(input: Vec<String>) -> Vec<String> {
    let mut output = Vec::new();

    let mut operators = Vec::new();

    for token in input {
        // println!("token: {}", token);
        match token {
            // If token is number, can directly push to output
            t if t.parse::<f32>().is_ok() => {
                // println!("Detected number");
                output.push(t);
            }
            // Functions are pushed directly to operator stack
            t if FUNCTIONS.iter().any(|f| f.function == t.as_str()) => {
                operators.push(t);
            }
            // If token is operator
            t if let Some(o1) = OPERATORS.iter().find(|o| o.operator == t.as_str()) => {
                // println!("Detected operator!");

                // Unary minus operators apply to future operand so don't need to pop existing ones
                // Fixes issues like -3^2 equaling 9 instead of -9
                if o1.operator != "u-" {
                    while let Some(o2) = operators.last() {
                        // println!("Operator from list: {o2}");
                        if o2 == "(" {
                            break;
                        }

                        let o2_precedence = OPERATORS
                            .iter()
                            // Check if operator
                            .find(|o| o.operator == o2)
                            .map(|o| o.precedence)
                            // Check if function (functions all have a precedence of 1)
                            .or_else(|| FUNCTIONS.iter().any(|f| f.function == o2).then_some(1))
                            .unwrap();
                        if o2_precedence < o1.precedence
                            || (o2_precedence == o1.precedence && o1.right_associative)
                        {
                            break;
                        }

                        let a = operators.pop().expect("Invalid operator");
                        // println!("Adding operator: {:?} to output: {:?}", a, output);
                        output.push(a);
                    }
                }

                operators.push(o1.operator.to_string());
            }
            t if t == "," => {
                while operators.last().expect("Invalid function inputted") != "(" {
                    // Should be fine to unwrap here bc the expect above?
                    output.push(operators.pop().unwrap())
                }
            }
            t if t == "(" => {
                operators.push("(".to_string());
            }
            t if t == ")" => {
                while operators.last().expect("Invalid function inputed") != "(" {
                    output.push(operators.pop().unwrap())
                }
                // Should be left parentheses at top of operator stack
                // Can just discard it
                operators.pop().unwrap();

                if operators.len() > 0
                    && FUNCTIONS
                        .iter()
                        .any(|f| f.function == operators.last().unwrap().as_str())
                {
                    output.push(operators.pop().unwrap())
                }
            }
            // If token is a constant, treat it as a number, replacing it with its value
            t if let Some(c) = CONSTANTS
                .iter()
                .find(|c| c.constant.to_ascii_lowercase() == t.to_ascii_lowercase()) =>
            {
                // println!("Detected constant");
                output.push(c.value.to_string());
            }
            // Maybe change this to probably fail silently or something
            _ => {
                panic!("Invalid token!");
            }
        }
    }

    while let Some(o) = operators.last() {
        if o == "(" {
            panic!("Invalid function inputed!")
        }

        output.push(operators.pop().unwrap())
    }

    output
}
