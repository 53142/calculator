pub struct Operator {
    pub operator: &'static str,
    pub right_associative: bool, // group from right to left when evaluating. Ex: '^'
    pub precedence: u8,          // greater means that operation is performed first
}

pub const OPERATORS: [Operator; 6] = [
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
    Operator {
        operator: "u-",
        right_associative: true,
        precedence: 4,
    },
];

pub struct FUNCTION {
    pub function: &'static str,
    pub args: u8,
}

// Stores mathematical functions that the program is able to process
pub const FUNCTIONS: [FUNCTION; 12] = [
    // Trig functions
    FUNCTION {
        function: "sin",
        args: 1,
    },
    FUNCTION {
        function: "cos",
        args: 1,
    },
    FUNCTION {
        function: "tan",
        args: 1,
    },
    FUNCTION {
        function: "asin",
        args: 1,
    },
    FUNCTION {
        function: "acos",
        args: 1,
    },
    FUNCTION {
        function: "atan",
        args: 1,
    },
    // Statistical functions
    FUNCTION {
        function: "max",
        args: 0,
    },
    FUNCTION {
        function: "min",
        args: 0,
    },
    FUNCTION {
        function: "mean",
        args: 0,
    },
    FUNCTION {
        function: "median",
        args: 0,
    },
    FUNCTION {
        function: "mode",
        args: 0,
    },
    // General
    FUNCTION {
        function: "sqrt",
        args: 1,
    },
];

pub struct Constant {
    pub constant: &'static str,
    pub value: &'static str,
}

pub const CONSTANTS: [Constant; 2] = [
    Constant {
        constant: "pi",
        value: "3.1415926535897932384626433832795028841971",
    },
    Constant {
        constant: "e",
        value: "2.71828",
    },
];
