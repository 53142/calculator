use crate::calculator::{
    model::{CONSTANTS, FUNCTIONS, OPERATORS},
    units,
};

// Convert the infix tokens to postfix for evaluation
// Uses the Shunting Yard Algorithm
// Implementation from https://en.wikipedia.org/wiki/Shunting_yard_algorithm
pub fn infix_to_postfix(input: Vec<String>) -> Result<Vec<String>, &'static str> {
    let mut output = Vec::new();

    let mut operators = Vec::new();

    let mut function_operands: Vec<Option<usize>> = Vec::new();

    for token in input {
        // println!("Token: {token}");
        match token {
            // If token is a raw number
            t if t.parse::<f32>().is_ok() => {
                output.push(t);
            }
            // Functions are pushed directly to operator stack
            t if FUNCTIONS.iter().any(|f| f.function == t.as_str()) => {
                operators.push(t);
            }
            // If token is operator
            t if let Some(o1) = OPERATORS.iter().find(|o| o.operator == t.as_str()) => {
                // Unary minus operators apply to future operand so don't need to pop existing ones
                // Fixes issues like -3^2 equaling 9 instead of -9
                if o1.operator != "u-" {
                    while let Some(o2) = operators.last() {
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
                            .ok_or("Unable to find operator precedence")?;
                        if o2_precedence < o1.precedence
                            || (o2_precedence == o1.precedence && o1.right_associative)
                        {
                            break;
                        }

                        let a = operators.pop().ok_or("Unable to remove operator")?;
                        output.push(a);
                    }
                }

                operators.push(o1.operator.to_string());
            }
            t if t == "," => {
                while operators.last().ok_or("Unable to get operator")? != "(" {
                    output.push(operators.pop().ok_or("Unable to remove operator")?)
                }

                // Another argument specified
                if let Some(Some(c)) = function_operands.last_mut() {
                    *c += 1;
                } else {
                    return Err("Unable to get function operand");
                }
            }
            t if t == "(" => {
                let is_function = operators
                    .last()
                    .is_some_and(|o| FUNCTIONS.iter().any(|f| f.function == o));

                operators.push("(".to_string());
                // If function, start count at 1 bc min of 1 parameter
                function_operands.push(if is_function { Some(1) } else { None });
            }
            t if t == ")" => {
                while operators.last().ok_or("Unable to get operator")? != "(" {
                    let op = operators.pop().ok_or("Unable to remove operator")?;
                    output.push(op)
                }
                // Should be left parentheses at top of operator stack
                // Can just discard it
                operators.pop().ok_or("Unable to remove operator")?;

                // Add last parameter to output if is a function
                if let Some(Some(c)) = function_operands.pop() {
                    output.push(c.to_string());
                    if operators
                        .last()
                        .is_some_and(|o| FUNCTIONS.iter().any(|f| f.function == o))
                    {
                        output.push(operators.pop().ok_or("Unable to remove operator")?);
                    }
                }
            }
            // If token is a constant, treat it as a number, replacing it with its value
            t if let Some(c) = CONSTANTS
                .iter()
                .find(|c| c.constant.eq_ignore_ascii_case(&t)) =>
            {
                output.push(c.value.to_string());
            }
            // Treat units as operands
            t if units::UNITS.iter().any(|u| u.0 == t) => {
                output.push(t);
            }
            _ => return Err("Invalid token!"),
        }
    }

    while let Some(o) = operators.last() {
        if o == "(" {
            // Silently fail
            // panic!("Invalid function inputed!")
        }
        output.push(operators.pop().ok_or("Unable to remove operator")?)
    }

    Ok(output)
}
