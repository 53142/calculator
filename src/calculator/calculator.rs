// Calculator code

pub struct Operator {
    pub operator: &'static str,
    pub right_associative: bool, // group from right to left when evaluating. Ex: '^'
    pub precedence: u8,          // greater means that operation is performed first
}

pub const OPERATORS: [Operator; 5] = [
    Operator {
        operator: "+",
        right_associative: false,
        precedence: 1,
    },
    Operator {
        operator: "-",
        right_associative: false,
        precedence: 1,
    },
    Operator {
        operator: "*",
        right_associative: false,
        precedence: 2,
    },
    Operator {
        operator: "/",
        right_associative: false,
        precedence: 3,
    },
    Operator {
        operator: "^",
        right_associative: true,
        precedence: 4,
    },
];

pub struct FUNCTION {
    pub function: &'static str,
    pub args: u8,
}

// Stores mathematical functions that the program is able to process
pub const FUNCTIONS: [FUNCTION; 11] = [
    // Trig functions
    FUNCTION {
        function: "sin",
        args: 1
    },
    FUNCTION {
        function: "cos",
        args: 1
    },
    FUNCTION {
        function: "tan",
        args: 1
    },
    FUNCTION {
        function: "asin",
        args: 1
    },
    FUNCTION {
        function: "acos",
        args: 1
    },
    FUNCTION {
        function: "atan",
        args: 1
    },
    // Statistical functions
    FUNCTION {
        function: "max",
        args: 1
    },
    FUNCTION {
        function: "min",
        args: 1
    },
    FUNCTION {
        function: "mean",
        args: 1
    },
    FUNCTION {
        function: "median",
        args: 1
    },
    FUNCTION {
        function: "mode",
        args: 1
    },
];

// Convert the infix tokens to postfix for evaluation
// Uses the Shunting Yard Algorithm
// Implementation from https://en.wikipedia.org/wiki/Shunting_yard_algorithm
pub fn infix_to_postfix(input: Vec<String>) -> Vec<String> {
    let mut output = Vec::new();

    let mut operators = Vec::new();

    for token in input {
        match token {
            // If token is number, can directly push to output
            t if t.parse::<f32>().is_ok() => {
                output.push(t);
            }
            // Functions are pushed directly to operator stack
            t if FUNCTIONS.iter().any(|f| f.function == t.as_str()) => {
                operators.push(t);
            }
            // If token is operator
            t if let Some(o1) = OPERATORS.iter().find(|o| o.operator == t.as_str()) => {
                while let Some(o2) = operators.last() {
                    if o2 == "(" {
                        break;
                    }

                    let o2_precedence = OPERATORS
                        .iter()
                        // Check if operator
                        .find(|o| o.operator == o2)
                        .map(|o| o.precedence)
                        // Check if function
                        .or_else(|| FUNCTIONS.iter().any(|f| f.function == o2).then_some(1))
                        .unwrap();

                    if o2_precedence < o1.precedence
                        && (o2_precedence != o1.precedence || o1.right_associative)
                    {
                        break;
                    }

                    output.push(operators.pop().expect("Invalid operator"));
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

                if operators.len() > 0 && FUNCTIONS.iter().any(|f| f.function == operators.last().unwrap().as_str()) {
                    output.push(operators.pop().unwrap())
                }
            }
            // Eventually change this to probably fail silently or something
            _ => {
                panic!("Invalid character!")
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

// // Evaluate a postfix expressionm giving a final result
// fn evaluate_expression(input: Vec<&'static str>) -> f128 {
//   // parse postfix
// }
