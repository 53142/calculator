use crate::calculator::model::{CONSTANTS, FUNCTIONS, OPERATORS};
use crate::calculator::units::{self, UNITS};
// Stores tokenization code for the calculator

// Convert input string to tokens that can be parsed by the program
pub fn tokenize(input: &str) -> Result<Vec<String>, &'static str> {
    let input: Vec<char> = input.trim().chars().collect();
    let mut output = Vec::new();

    // Temporary var for storing the chars of a num until it is completed created
    let mut nums = Vec::new();
    // Temporary var for storing the letters of a function or unit until we know for sure
    let mut letters = Vec::new();

    // True after a num, ')', or a const
    let mut after_val = false;

    for char in input {
        match char {
            // If char is an operator, can directly add it to output
            c if OPERATORS.iter().any(|o| o.operator == c.to_string()) => {
                // End letters and nums
                if !nums.is_empty() {
                    output.push(nums.iter().collect());
                    nums.clear();
                }
                if !letters.is_empty() {
                    output.append(&mut get_letter_sequences_to_add(
                        &letters.iter().collect::<String>(),
                        &mut after_val,
                    )?);
                    letters.clear();
                }

                // If the subtraction sign is after a value, it is a unary minus
                if c == '-' && !after_val {
                    output.push("u-".to_string());
                } else {
                    // Not unary so just push operator to output
                    output.push(c.to_string());
                }
                // Implied multiplication should work with factorials
                after_val = c == '!';
            }
            // Number or part of number
            '0'..='9' | '.' => {
                nums.push(char);

                // If this stored letters and this number can be combined to make a valid function, the user might have typed a func
                let potential_function =
                    letters.iter().collect::<String>() + &nums.iter().collect::<String>();
                if is_func(&potential_function) {
                    if after_val {
                        output.push("u*".to_string());
                    }
                    output.push(potential_function);
                    letters.clear();
                    nums.clear();

                    // There is no implied multiplication directly after functions
                    // So things like log10( don't result in log10*(
                    after_val = false;
                }
                // Only do implied multiplication if there aren't any chars that could be part of a function
                else if letters.is_empty() {
                    after_val = true;
                }
                // Not full func but deals with user input like "pi2" to be [pi, u*, 2]
                else if !FUNCTIONS.iter().any(|f| {
                    f.function
                        .starts_with(&potential_function.to_ascii_lowercase())
                }) {
                    // Add function and potentially other stuff (prob shouldn't have any) to output
                    output.append(&mut get_letter_sequences_to_add(
                        &letters.iter().collect::<String>(),
                        &mut after_val,
                    )?);
                    letters.clear();
                    // Implicit multiplication
                    output.push("u*".to_string());
                    after_val = true;
                }
            }
            // Send parentheses and commas directly to output
            '(' | ')' | ',' => {
                // Finish num
                if !nums.is_empty() {
                    output.push(nums.iter().collect());
                    nums.clear();
                }
                // End of letters
                // todo: prob eventually try to split up functions and units from here and actually validate
                if !letters.is_empty() {
                    output.append(&mut get_letter_sequences_to_add(
                        &letters.iter().collect::<String>(),
                        &mut after_val,
                    )?);

                    // Reset operators
                    letters.clear();
                }

                // If current char is '(' and previous char is num or ')', then there is an implied multiplication
                if after_val && char == '(' {
                    output.push("*".to_string());
                }

                output.push(char.to_string());

                // If char not ')', after_val should be false
                after_val = char == ')';
            }
            // Ignore whitespace
            c if c.is_whitespace() => {}
            // Add other chars to just be in array
            _ => {
                // Flush numbers because in theory we shouldn't have any functions in the format of letter,num,letter
                if !nums.is_empty() {
                    output.push(nums.iter().collect());
                    nums.clear();
                }

                // Add letter to cache for use later
                letters.push(char);
            }
        }
        // prev_token = Some(char);
    }

    // Push any left-over numbers or letters to the output in case the query ends with a number or letters
    if !nums.is_empty() {
        output.push(nums.iter().collect());
    }

    if !letters.is_empty() {
        output.append(&mut get_letter_sequences_to_add(
            &letters.iter().collect::<String>(),
            &mut after_val,
        )?);
    }

    Ok(output)
}

// Properly separate the letter sequences into different tokens to properly deal with units placed next to each other
// Ex: kgsin -> [kg,sin]
// Go from left to right and
fn get_letter_sequences_to_add(
    input: &str,
    after_val: &mut bool,
) -> Result<Vec<String>, &'static str> {
    // println!("input: {:?}", input);
    let mut letter_sequences = Vec::new();

    let mut remaining = input;

    while !remaining.is_empty() {
        // Look for the longest sequence at athe start of what's left
        let end = (1..=remaining.len())
            .rev()
            .find(|i| remaining.get(0..*i).is_some_and(|input| is_name(input)))
            .ok_or("Invalid chars")?;

        let (start, end) = remaining.split_at(end);

        // Apply the implied multiplication if val before
        if *after_val {
            letter_sequences.push("u*".to_string());
        }

        let is_func = is_func(start);

        // Only lowercase function names so things like Mm isn't parsed as mm
        letter_sequences.push(if is_func {
            start.to_ascii_lowercase()
        } else {
            start.to_string()
        });

        // There is implied multiplication if a function/unit/const doesn't follow a function bc function needs parentheses
        *after_val = !is_func;
        remaining = end;
    }
    Ok(letter_sequences)
}

fn is_func(input: &str) -> bool {
    FUNCTIONS
        .iter()
        .any(|f| f.function.eq_ignore_ascii_case(input))
}

fn is_name(input: &str) -> bool {
    is_func(input)
        || CONSTANTS
            .iter()
            .any(|c| c.constant.eq_ignore_ascii_case(input))
        || UNITS.iter().any(|u| u.0.eq_ignore_ascii_case(input))
}
