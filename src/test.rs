// Some tests to be able to quickly test edge cases for the calculator
#[cfg(test)]
mod tests {
    use crate::calculator;

    #[test]
    fn unary_minus() {
        let input = "-1--1";
        let answer: f64 = 0.0;
        assert_eq!(
            calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
                calculator::tokenize::tokenize(input.to_string())
            )),
            answer
        )
    }

    #[test]
    fn unary_exponentiation() {
        let input = "-1^3";
        let answer: f64 = -1.0;
        assert_eq!(
            calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
                calculator::tokenize::tokenize(input.to_string())
            )),
            answer
        )
    }

    #[test]
    fn constants_trig_and_case() {
        let input = "COS(PI) * sin(e)";
        let answer: f64 = -0.41078129050290885;
        assert_eq!(
            calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
                calculator::tokenize::tokenize(input.to_string())
            )),
            answer
        )
    }

    #[test]
    fn exponentiation_to_unary() {
        let input = "2^-3";
        let answer: f64 = 0.125;
        assert_eq!(
            calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
                calculator::tokenize::tokenize(input.to_string())
            )),
            answer
        )
    }

    #[test]
    fn unary_exponentation() {
        let input = "-3^2";
        let answer: f64 = -9.0;
        assert_eq!(
            calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
                calculator::tokenize::tokenize(input.to_string())
            )),
            answer
        )
    }
}
