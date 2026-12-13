// Evaluate the postfix

use crate::calculator::calculator::{FUNCTIONS, OPERATORS};

pub fn evaluate(input: Vec<String>) -> f64 {
    let mut operand_stack: Vec<f64> = Vec::new();
    println!("Input len: {}", input.len());
    for i in 0..input.len() {
        let token = input.get(i).unwrap();
        println!("Processing token: {token}; index: {i}");
        if let Some(operator) = OPERATORS.iter().find(|o| o.operator == token) {
            println!("Found operator: {}", operator.operator);
            // prob don't need expect here?
            let b = operand_stack.pop().unwrap();
            let a = operand_stack.pop().unwrap();
            println!("Found operator: {}; a: {}; b: {}", operator.operator, a, b);
            operand_stack.push(match operator.operator {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                // for temp testing
                _ => {
                    panic!()
                }
            });
        } else if let Some(function) = FUNCTIONS.iter().find(|f| f.function == token) {
            println!("Found function: {}", function.function);

            let mut args = Vec::new();
            
            // If has 0 args, then can have an unlimited number of args
            if function.args == 0 {
                todo!()
            } else { // number of args the function can take is defined
                // pop correct num of args for function
                for _ in 0..function.args {
                    args.push(operand_stack.pop().unwrap());
                }
            }
            continue;
        } else {
            operand_stack.push(token.parse::<f64>().unwrap());
            continue;
        }
    }
    *operand_stack.get(0).unwrap()
}
