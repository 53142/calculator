// Calculator code
const OPERATORS: [char; 6] = ['+', '-', '*', '/', '(', ')'];

// Convert input string to tokens that can be parsed by the program
fn tokenize(input: String) -> Vec<&'static str> {
  let input = input.trim().chars().collect();
  let output = Vec::new();

  // Temporary var for storing the chars of a num until it is completed created
  let mut num = Vec::new();

  for char in input {
    match char {
      // Operations
      c if OPERATORS.contains(&c) => {
        // Number is done now so add it to the output and reset number vector for next time
        output.push(char);
        num.clear();

        output.push(char);
      },
      // Number or part of number
      '0'..'9' | '.' => {
        num.push(char);
      }
    }
  }
  output
}

// Convert the infix tokens to postfix for evaluation
fn infix_to_postfix(input: Vec<&'static str>) -> Vec<&'static str> {

}

// Evaluate a postfix expressionm giving a final result
fn evaluate_expression(input: Vec<&'static str>) -> f128 {
  // parse postfix
}