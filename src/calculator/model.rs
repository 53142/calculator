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
        precedence: 5,
    },
    // Unary minus should have lower precedence than '^' so something like `-1^2` isn't evaluated as `(-1)^2`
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
pub const FUNCTIONS: [FUNCTION; 22] = [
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
    // Arithmetic mean & abbreviations
    FUNCTION {
        function: "mean",
        args: 0,
    },
    FUNCTION {
        function: "avg",
        args: 0,
    },
    FUNCTION {
        function: "am",
        args: 0,
    },
    // Geometric mean
    FUNCTION {
        function: "geomean",
        args: 0,
    },
    FUNCTION {
        function: "gm",
        args: 0,
    },
    // Harmonic mean
    FUNCTION {
        function: "harmean",
        args: 0,
    },
    FUNCTION {
        function: "hm",
        args: 0,
    },
    // Root mean square/quadratic mean
    FUNCTION {
        function: "rms",
        args: 0,
    },
    FUNCTION {
        function: "qm",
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
    FUNCTION {
        function: "log",
        args: 1,
    },
    FUNCTION {
        function: "ln",
        args: 1,
    },
];

pub struct Constant {
    pub constant: &'static str,
    pub value: &'static str,
}

pub const CONSTANTS: [Constant; 4] = [
    Constant {
        constant: "pi",
        value: "3.14159265358979323846",
    },
    Constant {
        constant: "e",
        value: "2.71828182845904523536",
    },
    Constant {
        constant: "tau",
        value: "6.28318530717958647692",
    },
    // Golden ratio
    Constant {
        constant: "phi",
        value: "1.61803398874989484820",
    },
];
