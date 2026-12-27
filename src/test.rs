// Some tests to be able to quickly test edge cases for the calculator
#[cfg(test)]
mod tests {
    use crate::calculator;

    // #[test]
    // fn unary_minus() {
    //     let input = "-1--1";
    //     let answer: f64 = 0.0;
    //     assert_eq!(
    //         calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
    //             calculator::tokenize::tokenize(input)
    //         )),
    //         answer
    //     )
    // }

    // #[test]
    // fn unary_exponentiation() {
    //     let input = "-1^3";
    //     let answer: f64 = -1.0;
    //     assert_eq!(
    //         calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
    //             calculator::tokenize::tokenize(input)
    //         )),
    //         answer
    //     )
    // }

    // #[test]
    // fn constants_trig_and_case() {
    //     let input = "COS(PI) * sin(e)";
    //     let answer: f64 = -0.41078129050290885;
    //     assert_eq!(
    //         calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
    //             calculator::tokenize::tokenize(input)
    //         )),
    //         answer
    //     )
    // }

    // #[test]
    // fn exponentiation_to_unary() {
    //     let input = "2^-3";
    //     let answer: f64 = 0.125;
    //     assert_eq!(
    //         calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
    //             calculator::tokenize::tokenize(input)
    //         )),
    //         answer
    //     )
    // }

    // #[test]
    // fn unary_exponentation() {
    //     let input = "-3^2";
    //     let answer: f64 = -9.0;
    //     assert_eq!(
    //         calculator::evaluate::evaluate(calculator::infix_to_postfix::infix_to_postfix(
    //             calculator::tokenize::tokenize(input)
    //         )),
    //         answer
    //     )
    // }

    #[test]
    fn addition_tokenization() {
        let input = "1+1";
        assert_eq!(
            calculator::tokenize::tokenize(input),
            Ok(vec!["1".to_string(), "+".to_string(), "1".to_string()])
        );
    }
    #[test]
    fn unary_addition_tokenization() {
        let input = "1+-1";
        assert_eq!(
            calculator::tokenize::tokenize(input),
            Ok(vec![
                "1".to_string(),
                "+".to_string(),
                "u-".to_string(),
                "1".to_string()
            ])
        );
    }

    #[test]
    fn unary_with_minus_tokenization() {
        let input = "-1--1";
        assert_eq!(
            calculator::tokenize::tokenize(input),
            Ok(vec![
                "u-".to_string(),
                "1".to_string(),
                "-".to_string(),
                "u-".to_string(),
                "1".to_string()
            ])
        );
    }

    #[test]
    fn unary_function() {
        let input = "-sin(1)";
        assert_eq!(
            calculator::tokenize::tokenize(input),
            Ok(vec![
                "u-".to_string(),
                "sin".to_string(),
                "(".to_string(),
                "1".to_string(),
                ")".to_string()
            ])
        );
    }

    #[test]
    fn unary_const() {
        let input = "-pi";
        assert_eq!(
            calculator::tokenize::tokenize(input),
            Ok(vec!["u-".to_string(), "pi".to_string()])
        );
    }
}
