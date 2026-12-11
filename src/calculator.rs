// Calculator code

struct Operator {
    operator: &'static str,
    right_associative: bool, // group from right to left when evaluating. Ex: '^'
}

const OPERATORS: [Operator; 9] = [
    Operator {
        operator: "+",
        right_associative: false,
    },
    Operator {
        operator: "-",
        right_associative: false,
    },
    Operator {
        operator: "*",
        right_associative: false,
    },
    Operator {
        operator: "/",
        right_associative: false,
    },
    Operator {
        operator: "(",
        right_associative: false,
    },
    Operator {
        operator: ")",
        right_associative: false,
    },
    Operator {
        operator: "^",
        right_associative: true,
    },
    Operator {
        operator: "sin",
        right_associative: false,
    },
    Operator {
        operator: "cos",
        right_associative: false,
    },
];

// Convert input string to tokens that can be parsed by the program
pub fn tokenize(input: String) -> Vec<String> {
    let input: Vec<char> = input.trim().chars().collect();
    let mut output = Vec::new();

    // Temporary var for storing the chars of a num until it is completed created
    let mut num = Vec::new();

    // Temporary var for storing multichar operators
    let mut operators = Vec::new();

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
            '0'..'9' | '.' => {
                // End of multichar operators
                if !operators.is_empty() {
                    output.push(operators.iter().collect());

                    // Reset operators
                    operators.clear();
                }

                num.push(char);
            }
            // Add other chars to just be in array
            // Todo: prob deal with chars that shouldn't be here
            // I guess this could prob be done tho when the multichar operator is pushed to the output
            _ => {
                // Finish num
                if !num.is_empty() {
                    output.push(num.iter().collect());
                    num.clear();
                }
                operators.push(char);
            }
        }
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

// // Convert the infix tokens to postfix for evaluation
// fn infix_to_postfix(input: Vec<&'static str>) -> Vec<&'static str> {

// }

// // Evaluate a postfix expressionm giving a final result
// fn evaluate_expression(input: Vec<&'static str>) -> f128 {
//   // parse postfix
// }
