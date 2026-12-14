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
