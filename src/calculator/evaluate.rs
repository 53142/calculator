// Evaluate the postfix

use std::f64::consts::PI;

use crate::calculator::model::{FUNCTIONS, OPERATORS};

pub fn evaluate(input: Vec<String>) -> Result<f64, &'static str> {
    let mut operand_stack: Vec<f64> = Vec::new();
    let mut operand_stack_units: Vec<Option<&str>> = Vec::new();
    for i in 0..input.len() {
        let token = input
            .get(i)
            .ok_or("Unable to get token associated with input. How did this happen?")?;
        // println!("Processing token: {token}");
        if let Some(operator) = OPERATORS.iter().find(|o| o.operator == token) {
            // println!("Found operator: {}", operator.operator);

            // Unary minus operators are special and need to be processed differently
            if operator.operator == "u-" {
                let a = operand_stack
                    .pop()
                    .ok_or("No operand associated with unary minus")?;
                operand_stack.push(-a);
                operand_stack_units.push(None);
                continue;
            }
            // Factorials also need to be processed differently
            if operator.operator == "!" {
                let a = operand_stack
                    .pop()
                    .ok_or("No operand associated with factorial")?;
                // temp to determine if working
                operand_stack.push(factorial(a));
                operand_stack_units.push(None);
                continue;
            }

            // println!("Operand stack: {:?}", operand_stack);
            // println!("Operand stack units: {:?}", operand_stack_units);

            // Units unused for now
            // TODO: Implement units later
            let b = operand_stack.pop().ok_or("Unable to get 2nd operand")?;
            let b_unit = operand_stack_units
                .pop()
                .ok_or("Unable to get 2nd operand unit")?;
            let a = operand_stack.pop().ok_or("Unable to get 1st operand")?;
            let a_unit = operand_stack_units
                .pop()
                .ok_or("Unable to get 1st operand unit")?;
            // println!("Found operator: {}; a: {}; b: {}", operator.operator, a, b);
            operand_stack.push(match operator.operator {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                "^" => a.powf(b),
                // for temp testing
                _ => return Err("Attempted to use invalid operator"),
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
                let num_args = operand_stack
                    .pop()
                    .ok_or("Unable to read number of arguments for function")?
                    as i32;
                // Can ignore first operand unit stack bc is for the number of args
                operand_stack_units.pop();
                for i in 0..num_args {
                    // If there are no arguments left
                    if operand_stack.len() == 0 {
                        panic!("Expected {} args, got {} args", num_args, i + 1);
                    }
                    let op = operand_stack
                        .pop()
                        .ok_or("Unable to get operand for function")?;
                    // println!("Operand: {op}");

                    args.push(op);
                    args_units.push(
                        operand_stack_units
                            .pop()
                            .ok_or("Unable to remove unit for function operand")?,
                    );
                }
                // println!("Args: {:?}", args);
            } else {
                // number of args the function can take is defined
                // pop correct num of args for function
                for _ in 0..function.args {
                    // Can ignore the first operand that states number of args bc we know the number of args that should be here
                    // TODO: In the future probably implement a check to ensure the correct number of args is the number of detected args
                    // and display a helpful error message if this condition isn't met
                    operand_stack.pop().ok_or("Unable to remove first operand for function (should denote number of args)")?;
                    // Can ignore first operand unit stack bc is for the number of args
                    operand_stack_units.pop();
                    args.push(
                        operand_stack
                            .pop()
                            .ok_or("Unable to remove operand for function")?,
                    );
                    args_units.push(
                        operand_stack_units
                            .pop()
                            .ok_or("Unable to remove unit for function operand")?,
                    );
                }
            }

            let mut a = *args
                .get(0)
                .ok_or("Unable to get first operand for function")?;
            let a_unit = args_units
                .get(0)
                .ok_or("Unable to get first operand unit for function")?;
            // println!("A unit: {:?}", a_unit);

            // Convert units that are in degrees to radians
            if *a_unit == Some("deg") {
                // println!("Degree unit detected. Converting to rad");
                a = a.to_radians();
            }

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
                    let mut b = *args
                        .get(1)
                        .ok_or("Unable to get second operand for function")?;
                    let b_unit = args_units
                        .get(1)
                        .ok_or("Unable to get second operand unit for function")?;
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
                "sqrt" => args
                    .get(0)
                    .ok_or("Unable to get argument for sqrt function")?
                    .sqrt(),
                "log" | "log10" => args
                    .get(0)
                    .ok_or("Unable to get argument for log function")?
                    .log10(),
                "log2" => args
                    .get(0)
                    .ok_or("Unable to get first argument for log2 function")?
                    .log2(),
                "ln" => args
                    .get(0)
                    .ok_or("Unable to get first argument for ln function")?
                    .ln(),
                "max" => *args
                    .iter()
                    .max_by(|a, b| a.total_cmp(b))
                    .ok_or("Unable to find arguments for max function")?,
                "min" => *args
                    .iter()
                    .min_by(|a, b| a.total_cmp(b))
                    .ok_or("Unable to find arguments for min function")?,
                "abs" => args
                    .get(0)
                    .ok_or("Unable to get first argument for abs function")?
                    .abs(),
                "mod" => {
                    args.get(0)
                        .ok_or("Unable to get first argument for mod function")?
                        % args
                            .get(1)
                            .ok_or("Unable to get second argument for mod function")?
                }
                "floor" => args
                    .get(0)
                    .ok_or("Unable to get first argument for floor function")?
                    .floor(),
                "ceil" => args
                    .get(0)
                    .ok_or("Unable to get first argument for ceil function")?
                    .ceil(),
                "sign" | "sgn" => args
                    .get(0)
                    .ok_or("Unable to get first argument for sign function")?
                    .signum(),
                "exp" => args
                    .get(0)
                    .ok_or("Unable to get first argument for exp function")?
                    .exp(),
                "exp2" => args
                    .get(0)
                    .ok_or("Unable to get first argument for exp2 function")?
                    .exp2(),
                _ => {
                    return Err("Function not yet implemented!");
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
                let (n, u) = token.split_at(index.unwrap());
                (
                    n.parse::<f64>()
                        .map_err(|_| "Unable to parse number with unit")?,
                    Some(u),
                )
            } else {
                (
                    token
                        .parse::<f64>()
                        .map_err(|_| "Unable to parse number without a unit")?,
                    None,
                )
            };
            operand_stack.push(num);
            operand_stack_units.push(unit);
            // println!("operand stack units: {:?}", operand_stack_units);
            // println!("operand stack: {:?}", operand_stack);
            continue;
        }
    }

    let raw_result = *operand_stack.get(0).ok_or("Unable to find raw result")?;
    // Round to very large number to mitigate floating point errors
    Ok((raw_result * 10_000_000_000_000_000.0).round() / 10_000_000_000_000_000.0)
}

// Calculate factorials using the Gamma function with the Lanczos approximation
// https://en.wikipedia.org/wiki/Lanczos_approximation
fn factorial(a: f64) -> f64 {
    let g = 7.0;
    let p = [
        0.99999999999980993,
        676.5203681218851,
        -1259.1392167224028,
        771.32342877765313,
        -176.61502916214059,
        12.507343278686905,
        -0.13857109526572012,
        9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];

    if a < 0.5 {
        return (PI * a) / ((PI * a).sin() * factorial(-a));
    } else {
        let x = p[0]
            + p.iter()
                .enumerate()
                .skip(1)
                .map(|(i, &p)| p / (a + i as f64))
                .sum::<f64>();
        let t = a + g + 0.5;
        return (2.0 * PI).sqrt() * t.powf(a + 0.5) * (-t).exp() * x;
    }
}
