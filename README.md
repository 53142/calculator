# Calculator
This is a simple terminal calculator made in Rust. It supports the following features:
- Operators (+,-,/,*)
- Order of operations
- Trigonometric functions (sin, cos, tan, etc.)
- General functions (mean, median, etc.)

## Explanation
Evaluating an expression in this calculator consists of three main stages: tokenization, conversion to postfix, and evaluation.

### Tokenization
The first part of the calculator is the tokenization. In this stage, the input which is passed in as a string is separated into all of the different numbers and operators that make it up. For example the input `1*sqrt(3)` would be separated into a list like `["1", "*", "sqrt", "(", "3", ")"]`.

### Postfix Conversion
After tokenizing the input, the next step is to convert it to postfix. By converting the input to postfix, it is significantly easier to evaluate and makes doing the calculations while following order of operations (PEMDAS) way simpler. Postfix is essentially a different way of writing mathematical expression where the operators are located after the operands so for example `1+1` would be `11+` in postfix. This particular implementation uses an algorithm known as the Shunting Yard Algorithm in order to convert from infix notation (standard notation) to postfix notation.

### Evaluation
The evaluation is the final stage of the program. In this stage, the postfix input is traversed and the operators are applied on the input. The program essentially goes through each token in the postfix input and for each operator it encounters, it applies that operator to the arguments it applies to, consuming them in the process and then putting the result back into the input. By repeating this process, it will eventually arrive at a final result.

## Running
The program can be run by navigating the releases located in github and running the latest executable. It can be run from the command line like `.\program.exe 2+2`. The query can be passed into the calculator as an argument like shown previously or by manually entering an expression after running the program.
Note: Powershell does not properly send the program input so use Command Prompt for best results!

## Pictures
Example calculator output. There is a small floating point precision error just due to how floating point numbers are stored.
![Example calculator output](image.png)

Another example of the calculator output, showcasing the ability to use nested expressions.
![Another example calculator output](image-1.png)

## Future Features
The calculator still isn't perfect. There are some features I want to eventually add in the future.
- **Live evaluation** - refine ctrl+arrow slightly to only delete sequences of alphanumeric chars, nums, and whitespace prob & add ctrl+delete and ctrl+backspace support
- **Units** - support for being able to enter units like rad or deg for trig functions and maybe even eventually things like meters, kilograms, and seconds.
- **Factorial** - add support for factorial operations (and maybe double factorial lol)
- **Fix error messages**
- check if clarifying parentheses are broken (5)+ is evaluated as 6 and prob other weird stuff maybe has something to do with number of args being stored?
- generalize factorial to gamma function (prob want to add support for imaginary numbers first) prob use this https://en.wikipedia.org/wiki/Lanczos_approximation
- add support for adding units to constants like `pi`