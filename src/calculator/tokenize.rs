use std::ops::Index;

use crate::calculator::model::{FUNCTIONS, OPERATORS};
use crate::calculator::units::{self};
// Stores tokenization code for the calculator

// Convert input string to tokens that can be parsed by the program
pub fn tokenize(input: &str) -> Result<Vec<String>, &'static str> {
    let input: Vec<char> = input.trim().chars().collect();
    let mut output = Vec::new();

    // Temporary var for storing the chars of a num until it is completed created
    let mut nums = Vec::new();
    // Temporary var for storing the letters of a function or unit until we know for sure
    let mut letters = Vec::new();

    let mut prev_token: Option<char> = None;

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
                    output.append(&mut get_letter_sequences_to_add(&mut letters));
                    letters.clear();
                }

                // Check for unary minus
                // If current token is '-' and it is the start or the prev token is an operator or a left parenthesis,
                // then this token should actually be a unary minus so put that in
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
                    output.push("u-".to_string());
                } else {
                    output.push(char.to_string());
                }
            }
            // Number or part of number
            '0'..='9' | '.' => {
                nums.push(char);

                // If this stored letters and this number can be combined to make a valid function, the user likely typed a function
                let potential_function = letters.iter().collect::<String>() + &nums.iter().collect::<String>();
                if FUNCTIONS.iter().any(|f| f.function == potential_function) {
                    output.push(potential_function);
                    letters.clear();
                    nums.clear();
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
                    output.append(&mut get_letter_sequences_to_add(&mut letters));

                    // Reset operators
                    letters.clear();
                }

                // If current char is '(' and previous char is num or ')', then there is an implied multiplication
                if char == '(' && (matches!(prev_token, Some('0'..='9')) || prev_token == Some(')'))
                {
                    output.push("*".to_string());
                }

                output.push(char.to_string());
                // units_cache.clear();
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
            // _ => {
            //     // If char is part of a unit, then it needs to be cached
            //     // and if the char finishes the unit, combined with the num

            //     // Number just typed before this char or char sequence
            //     if prev_num {
            //         units_cache.push(char);
            //         // Check if char or char sequence is part of num
            //         if units::UNITS
            //             .iter()
            //             .any(|u| u.0.starts_with(&units_cache.iter().collect::<String>()))
            //         {
            //             // If units cache entirely matches the unit, then the user typed a unit so add it to the nums
            //             // Units are implied multiplication
            //             if units::UNITS
            //                 .iter()
            //                 .any(|u| u.0 == &units_cache.iter().collect::<String>())
            //             {
            //                 // First push num, then the implicit unit multiplication operator then the unit
            //                 output.push(num.iter().collect());
            //                 output.push("u*".to_string());
            //                 output.push(units_cache.iter().collect());

            //                 prev_unit = true;
            //             }
            //             continue;
            //         } else {
            //             // Finish num
            //             if !num.is_empty() {
            //                 output.push(num.iter().collect());
            //                 num.clear();
            //             }

            //             // Re-evaluate items in unit cache bc they weren't actually a unit
            //             for char in &units_cache {
            //                 // Since doing a multichar function, if previous char is a number or ')', then there is an implied multiplication
            //                 if matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
            //                     output.push("*".to_string());
            //                 }

            //                 // Lowercase chars in order to correctly process capitalized functions like `SIN`
            //                 functions.push(char.to_ascii_lowercase());
            //             }

            //             units_cache.clear();
            //         }
            //     } else {
            //         // Finish num
            //         if !num.is_empty() {
            //             output.push(num.iter().collect());
            //             num.clear();
            //         }
            //         // Since doing a multichar function, if previous char is a number or ')', then there is an implied multiplication
            //         if matches!(prev_token, Some('0'..='9')) || prev_token == Some(')') {
            //             output.push("*".to_string());
            //         }

            //         // Lowercase chars in order to correctly process capitalized functions like `SIN`
            //         functions.push(char.to_ascii_lowercase());

            //         units_cache.clear();
            //     }
            // }
        }
        prev_token = Some(char);
    }

    // Push any left-over numbers or letters to the output in case the query ends with a number or letters
    if !nums.is_empty() {
        output.push(nums.iter().collect());
    }

    if !letters.is_empty() {
        output.append(&mut get_letter_sequences_to_add(&mut letters));
    }

    Ok(output)
}

// Properly separate the letter sequences into different tokens to properly deal with units placed next to each other
// Ex: kgsin -> [kg,sin]
fn get_letter_sequences_to_add(input: &mut Vec<char>) -> Vec<String> {
    println!("input: {:?}", input);
    let mut letter_sequences = Vec::new();
    let mut temp: String = input.iter().collect();
    // Create list of potential options containing the units and the functions
    let mut options: Vec<&str> = units::UNITS.to_vec().iter().map(|u| u.0).collect();
    options.append(&mut FUNCTIONS.map(|f| f.function).to_vec());
    // Sort by length so the longest item name is first
    options.sort_by_key(|a| a.len());
    options.reverse();

    for unit in options {
        // If the sequence contains a unit
        if let Some(i) = temp.find(unit) {
            println!("i: {i}");
            // Add sequence to output
            letter_sequences.push(unit.to_string());
            // Delete sequence from temp
            // replace with space to ensure adjacent units don't accidentally combine
            // fixes potential issues like this kkgm -> km
            temp.replace_range(i..i+unit.len(), " ");
            println!("New temp: {temp}");
        }
    }
    letter_sequences.push(temp);
    
    letter_sequences
}