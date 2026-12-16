// Evaluate the postfix

use crate::calculator::model::{FUNCTIONS, OPERATORS};

pub fn evaluate(input: Vec<String>) -> Result<f64, ()> {
    let mut operand_stack: Vec<f64> = Vec::new();
    // println!("Input len: {}", input.len());
    for i in 0..input.len() {
        let token = input.get(i).ok_or(())?;
        // println!("Processing token: {token}");
        if let Some(operator) = OPERATORS.iter().find(|o| o.operator == token) {
            // println!("Found operator: {}", operator.operator);

            // Unary minus operators are special and need to be processed differently
            if operator.operator == "u-" {
                let a = operand_stack.pop().ok_or(())?;
                operand_stack.push(-a);
                continue;
            }

            // prob don't need expect here?
            let b = operand_stack.pop().ok_or(())?;
            let a = operand_stack.pop().ok_or(())?;
            // println!("Found operator: {}; a: {}; b: {}", operator.operator, a, b);
            operand_stack.push(match operator.operator {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                "^" => a.powf(b),
                // for temp testing
                _ => {
                    panic!()
                }
            });
        } else if let Some(function) = FUNCTIONS.iter().find(|f| f.function == token) {
            // println!("Found function: {}", function.function);

            let mut args = Vec::new();

            // If has 0 args, then can have an unlimited number of args
            if function.args == 0 {
                // FINISH
                todo!()
            } else {
                // number of args the function can take is defined
                // pop correct num of args for function
                for _ in 0..function.args {
                    args.push(operand_stack.pop().ok_or(())?);
                }
            }

            operand_stack.push(match function.function {
                "sin" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .sin(),
                "cos" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .cos(),
                "tan" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .tan(),
                "asin" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .asin(),
                "acos" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .acos(),
                "atan" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .atan(),
                // general functions
                "sqrt" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .sqrt(),
                "log" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .log10(),
                "ln" => args
                    .get(0)
                    // .expect("Unable to find argument after should've found it?")
                    .ok_or(())?
                    .ln(),
                _ => {
                    panic!("Function {} not yet implemented!", function.function)
                }
            });
            continue;
        } else {
            operand_stack.push(token.parse::<f64>().map_err(|_| ())?); // sketchy error conversion
            continue;
        }
    }
    Ok(*operand_stack.get(0).ok_or(())?)
}
