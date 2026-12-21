// Evaluate the postfix

use crate::calculator::model::{FUNCTIONS, OPERATORS};

pub fn evaluate(input: Vec<String>) -> Result<f64, ()> {
    let mut operand_stack: Vec<f64> = Vec::new();
    let mut operand_stack_units: Vec<Option<&str>> = Vec::new();
    for i in 0..input.len() {
        let token = input.get(i).ok_or(())?;
        // println!("Processing token: {token}");
        if let Some(operator) = OPERATORS.iter().find(|o| o.operator == token) {
            // println!("Found operator: {}", operator.operator);

            // Unary minus operators are special and need to be processed differently
            if operator.operator == "u-" {
                let a = operand_stack.pop().ok_or(())?;
                operand_stack.push(-a);
                operand_stack_units.push(None);
                continue;
            }
            // Factorials also need to be processed differently
            if operator.operator == "!" {
                // For now only ints
                let a = operand_stack.pop().ok_or(())? as usize;
                // temp to determine if working
                operand_stack.push((1..=a).try_fold(1, usize::checked_mul).ok_or(())? as f64);
                operand_stack_units.push(None);
                continue;
            }

            // println!("Operand stack: {:?}", operand_stack);
            // println!("Operand stack units: {:?}", operand_stack_units);

            // Units unused for now
            // TODO: Implement units later
            let b = operand_stack.pop().ok_or(())?;
            let b_unit = operand_stack_units.pop().ok_or(())?;
            let a = operand_stack.pop().ok_or(())?;
            let a_unit = operand_stack_units.pop().ok_or(())?;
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
            operand_stack_units.push(None);
        } else if let Some(function) = FUNCTIONS.iter().find(|f| f.function == token) {
            // println!("Function: {}", function.function);
            let mut args = Vec::new();
            let mut args_units = Vec::new();

            // If has 0 args, then can have an unlimited number of args
            if function.args == 0 {
                // Todo: figure out how to not get too many args
                // can store the number of args as the first arg for the function to signify how many operands to pop
                let num_args = operand_stack.pop().ok_or(())? as i32;
                // Can ignore first operand unit stack bc is for the number of args
                operand_stack_units.pop();
                for i in 0..num_args {
                    // If there are no arguments left
                    if operand_stack.len() == 0 {
                        panic!("Expected {} args, got {} args", num_args, i + 1);
                    }
                    let op = operand_stack.pop().ok_or(())?;
                    // println!("Operand: {op}");

                    args.push(op);
                    args_units.push(operand_stack_units.pop().ok_or(())?);
                }
                // println!("Args: {:?}", args);
            } else {
                // number of args the function can take is defined
                // pop correct num of args for function
                for _ in 0..function.args {
                    // Can ignore the first operand that states number of args bc we know the number of args that should be here
                    // TODO: In the future probably implement a check to ensure the correct number of args is the number of detected args
                    // and display a helpful error message if this condition isn't met
                    operand_stack.pop().ok_or(())?;
                    // Can ignore first operand unit stack bc is for the number of args
                    operand_stack_units.pop();
                    args.push(operand_stack.pop().ok_or(())?);
                    args_units.push(operand_stack_units.pop().ok_or(())?);
                }
            }

            let mut a = *args.get(0).ok_or(())?;
            let a_unit = args_units.get(0).ok_or(())?;
            // println!("A unit: {:?}", a_unit);

            // Convert units that are in degrees to radians
            if *a_unit == Some("deg") {
                // println!("Degree unit detected. Converting to rad");
                a = a.to_radians();
            }

            // TODO: FINISH
            operand_stack.push(match function.function {
                // Trig functions
                "sin" => a.sin(),
                "cos" => a.cos(),
                "tan" => a.tan(),
                "sec" => 1.0 / a.cos(),
                "csc" => 1.0 / a.sin(),
                "cot" => 1.0 / a.tan(),
                // Inverse trig functions
                "asin" => a.asin(),
                "acos" => a.acos(),
                "atan" => a.atan(),
                "atan2" => {
                    let mut b = *args.get(1).ok_or(())?;
                    let b_unit = args_units.get(1).ok_or(())?;
                    // Convert units that are in degrees to radians
                    if *b_unit == Some("deg") {
                        b = b.to_radians();
                    }
                    a.atan2(b)
                }
                "asec" => 1.0 / a.acos(),
                "acsc" => 1.0 / a.asin(),
                "acot" => 1.0 / a.atan(),
                // Hyperbolic trig functions
                "sinh" => a.sinh(),
                "cosh" => a.cosh(),
                "tanh" => a.tanh(),
                "sech" => 1.0 / a.cosh(),
                "csch" => 1.0 / a.sinh(),
                "coth" => 1.0 / a.tanh(),
                // Inverse hyperbolic functions
                "asinh" => a.asinh(),
                "acosh" => a.acosh(),
                "atanh" => a.atanh(),
                "asech" => 1.0 / a.acosh(),
                "acsch" => 1.0 / a.asinh(),
                "acoth" => 1.0 / a.atanh(),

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
                    // println!("Sorted: {:?}", sorted);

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
            operand_stack_units.push(None);
            continue;
        } else {
            // println!("Number or invalid");
            let mut index = None;
            for (i, t) in token.chars().enumerate() {
                if t.is_alphabetic() {
                    index = Some(i);
                    break;
                }
            }
            let (num, unit) = if index.is_some() {
                let (num, unit) = token.split_at(index.unwrap());
                (num.parse::<f64>().map_err(|_| ())?, Some(unit))
            } else {
                (token.parse::<f64>().map_err(|_| ())?, None)
            };
            operand_stack.push(num);
            operand_stack_units.push(unit);
            // println!("operand stack units: {:?}", operand_stack_units);
            // println!("operand stack: {:?}", operand_stack);
            continue;
        }
    }

    let raw_result = *operand_stack.get(0).ok_or(())?;
    // Round to nearest 10 billionth to fix floating point precision issues
    Ok((raw_result * 10_000_000_000.0).round() / 10_000_000_000.0)
}
