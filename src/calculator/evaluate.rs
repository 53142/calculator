// Evaluate the postfix

use crate::calculator::model::{FUNCTIONS, OPERATORS};

pub fn evaluate(input: Vec<String>) -> Result<f64, ()> {
    let mut operand_stack: Vec<f64> = Vec::new();
    for i in 0..input.len() {
        let token = input.get(i).ok_or(())?;
        println!("Processing token: {token}");
        if let Some(operator) = OPERATORS.iter().find(|o| o.operator == token) {
            // println!("Found operator: {}", operator.operator);

            // Unary minus operators are special and need to be processed differently
            if operator.operator == "u-" {
                let a = operand_stack.pop().ok_or(())?;
                operand_stack.push(-a);
                continue;
            }
            // Factorials also need to be processed differently
            if operator.operator == "!" {
                // For now only ints
                let a = operand_stack.pop().ok_or(())? as usize;
                // temp to determine if working
                operand_stack.push((1..=a).try_fold(1, usize::checked_mul).ok_or(())? as f64);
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
                    panic!("Found unimplemented operator!")
                }
            });
        } else if let Some(function) = FUNCTIONS.iter().find(|f| f.function == token) {
            println!("Function: {}", function.function);
            let mut args = Vec::new();

            // If has 0 args, then can have an unlimited number of args
            if function.args == 0 {
                // Todo: figure out how to not get too many args
                // can store the number of args as the first arg for the function to signify how many operands to pop
                let num_args = operand_stack.pop().ok_or(())? as i32;
                for i in 0..num_args {
                    // If there are no arguments left
                    if operand_stack.len() == 0 {
                        panic!("Expected {} args, got {} args", num_args, i + 1);
                    }
                    let op = operand_stack.pop().ok_or(())?;
                    println!("Operator: {op}");
                    args.push(op);
                }
                println!("Args: {:?}", args);
            } else {
                // number of args the function can take is defined
                // pop correct num of args for function
                for _ in 0..function.args {
                    // Can ignore the first operand that states number of args bc we know the number of args that should be here
                    // TODO: In the future probably implement a check to ensure the correct number of args is the number of detected args
                    // and display a helpful error message if this condition isn't met
                    operand_stack.pop().ok_or(())?;
                    args.push(operand_stack.pop().ok_or(())?);
                }
            }

            operand_stack.push(match function.function {
                // Trig functions
                "sin" => args.get(0).ok_or(())?.sin(),
                "cos" => args.get(0).ok_or(())?.cos(),
                "tan" => args.get(0).ok_or(())?.tan(),
                "sec" => 1.0 / args.get(0).ok_or(())?.cos(),
                "csc" => 1.0 / args.get(0).ok_or(())?.sin(),
                "cot" => 1.0 / args.get(0).ok_or(())?.tan(),
                // Inverse trig functions
                "asin" => args.get(0).ok_or(())?.asin(),
                "acos" => args.get(0).ok_or(())?.acos(),
                "atan" => args.get(0).ok_or(())?.atan(),
                "atan2" => args.get(0).ok_or(())?.atan2(*args.get(1).ok_or(())?),
                "asec" => 1.0 / args.get(0).ok_or(())?.acos(),
                "acsc" => 1.0 / args.get(0).ok_or(())?.asin(),
                "acot" => 1.0 / args.get(0).ok_or(())?.atan(),
                // Hyperbolic trig functions
                "sinh" => args.get(0).ok_or(())?.sinh(),
                "cosh" => args.get(0).ok_or(())?.cosh(),
                "tanh" => args.get(0).ok_or(())?.tanh(),
                "sech" => 1.0 / args.get(0).ok_or(())?.cosh(),
                "csch" => 1.0 / args.get(0).ok_or(())?.sinh(),
                "coth" => 1.0 / args.get(0).ok_or(())?.tanh(),
                // Inverse hyperbolic functions
                "asinh" => args.get(0).ok_or(())?.asinh(),
                "acosh" => args.get(0).ok_or(())?.acosh(),
                "atanh" => args.get(0).ok_or(())?.atanh(),
                "asech" => 1.0 / args.get(0).ok_or(())?.acosh(),
                "acsch" => 1.0 / args.get(0).ok_or(())?.asinh(),
                "acoth" => 1.0 / args.get(0).ok_or(())?.atanh(),

                // Arithmetic mean
                "mean" | "avg" | "am" => args.iter().sum::<f64>() / args.len() as f64,
                // Geometric mean
                "geomean" | "gm" => args.iter().product::<f64>().powf(1.0 / args.len() as f64),
                // Harmonic mean
                "harmean" | "hm" => {
                    let mut sum = 0.0;
                    for a in &args {
                        sum += 1.0 / a
                    }
                    args.len() as f64 / sum
                }
                "rms" | "qm" => {
                    (args.iter().map(|a| a.powf(2.0)).sum::<f64>() / args.len() as f64).sqrt()
                }
                "median" => {
                    let mut sorted = args;
                    sorted.sort_by(|a, b| a.total_cmp(b));

                    // For even lengths, median is avg of middle 2 elements
                    if sorted.len() % 2 == 0 {
                        (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
                    } else {
                        sorted[sorted.len() / 2]
                    }
                }
                "mode" => {
                    // Sort numbers so can easily count the ones next to each other that are the same to determine mode
                    let mut sorted = args;
                    sorted.sort_by(|a, b| a.total_cmp(b));
                    println!("Sorted: {:?}", sorted);

                    // Temp set most common value
                    let mut mode = sorted[0];
                    // Occurrences of most common value
                    let mut most_common_occurrences = 0;

                    let mut prev_val = sorted[0];
                    // Store occurrences of current value to compare to most_common_occurrences
                    let mut current_occurrences = 0u8;

                    for a in sorted {
                        // Value different, so reset
                        if prev_val != a {
                            current_occurrences = 1;
                        } else {
                            // Same value
                            current_occurrences += 1;
                        }

                        // If multiple results have same occurrences, this function returns the largest number as the mode
                        // Update new mode
                        if current_occurrences >= most_common_occurrences {
                            mode = a;
                            most_common_occurrences = current_occurrences;
                        }

                        prev_val = a;
                    }
                    mode
                }

                // General functions
                "sqrt" => args.get(0).ok_or(())?.sqrt(),
                "log" | "log10" => args.get(0).ok_or(())?.log10(),
                "log2" => args.get(0).ok_or(())?.log2(),
                "ln" => args.get(0).ok_or(())?.ln(),
                "max" => *args.iter().max_by(|a, b| a.total_cmp(b)).ok_or(())?,
                "min" => *args.iter().min_by(|a, b| a.total_cmp(b)).ok_or(())?,
                "abs" => args.get(0).ok_or(())?.abs(),
                "mod" => args.get(0).ok_or(())? % args.get(1).ok_or(())?,
                "floor" => args.get(0).ok_or(())?.floor(),
                "ceil" => args.get(0).ok_or(())?.ceil(),
                "sign" | "sgn" => args.get(0).ok_or(())?.signum(),
                "exp" => args.get(0).ok_or(())?.exp(),
                "exp2" => args.get(0).ok_or(())?.exp2(),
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
