pub struct Operator {
    pub operator: &'static str,
    pub right_associative: bool, // group from right to left when evaluating. Ex: '^'
    pub precedence: u8,          // greater means that operation is performed first
}

pub const OPERATORS: [Operator; 8] = [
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
        precedence: 6,
    },
    // Unary minus should have lower precedence than '^' so something like `-1^2` isn't evaluated as `(-1)^2`
    Operator {
        operator: "u-",
        right_associative: false, // makes more sense as u- 1  so -1 instead of 1 u- so 1-
        precedence: 4,
    },
    Operator {
        operator: "!",
        right_associative: false,
        precedence: 7,
    },
    // Implicit multiplication operator for units
    Operator {
        operator: "u*",
        right_associative: false,
        precedence: 5,
    },
];

pub struct FUNCTION {
    pub function: &'static str,
    pub args: u8,
}

// Stores mathematical functions that the program is able to process
pub const FUNCTIONS: [FUNCTION; 51] = [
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
        function: "sec",
        args: 1,
    },
    FUNCTION {
        function: "csc",
        args: 1,
    },
    FUNCTION {
        function: "cot",
        args: 1,
    },
    // Inverse trig functions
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
    FUNCTION {
        function: "atan2",
        args: 2,
    },
    FUNCTION {
        function: "asec",
        args: 1,
    },
    FUNCTION {
        function: "acsc",
        args: 1,
    },
    FUNCTION {
        function: "acot",
        args: 1,
    },
    // Hyperbolic trig functions
    FUNCTION {
        function: "sinh",
        args: 1,
    },
    FUNCTION {
        function: "cosh",
        args: 1,
    },
    FUNCTION {
        function: "tanh",
        args: 1,
    },
    FUNCTION {
        function: "sech",
        args: 1,
    },
    FUNCTION {
        function: "csch",
        args: 1,
    },
    FUNCTION {
        function: "coth",
        args: 1,
    },
    // Inverse hyperbolic trig functions
    FUNCTION {
        function: "asinh",
        args: 1,
    },
    FUNCTION {
        function: "acosh",
        args: 1,
    },
    FUNCTION {
        function: "atanh",
        args: 1,
    },
    FUNCTION {
        function: "asech",
        args: 1,
    },
    FUNCTION {
        function: "acsch",
        args: 1,
    },
    FUNCTION {
        function: "acoth",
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
        function: "log10",
        args: 1,
    },
    FUNCTION {
        function: "log2",
        args: 1,
    },
    FUNCTION {
        function: "ln",
        args: 1,
    },
    FUNCTION {
        function: "abs",
        args: 1,
    },
    FUNCTION {
        function: "mod",
        args: 2,
    },
    FUNCTION {
        function: "floor",
        args: 1,
    },
    FUNCTION {
        function: "ceil",
        args: 1,
    },
    FUNCTION {
        function: "sign",
        args: 1,
    },
    FUNCTION {
        function: "sgn",
        args: 1,
    },
    FUNCTION {
        function: "exp",
        args: 1,
    },
    FUNCTION {
        function: "exp2",
        args: 1,
    },
];

pub const PI: &'static str = "3.1415926535897932384626433832795028841971";

pub struct Constant {
    pub constant: &'static str,
    pub value: &'static str,
}

pub const CONSTANTS: [Constant; 4] = [
    Constant {
        constant: "pi",
        value: PI,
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

pub struct Unit {
    pub unit: &'static str,
    pub relative_val: f64, // stores the value relative to the base unit
}

// pub const UNITS: [Unit; 2] = [
//     Unit {
//         unit: "deg",
//         relative_val: 1.0,
//     },
//     Unit {
//         unit: "rad",
//         relative_val: 1.0,
//     }
// ];
