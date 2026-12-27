// File to store everything needed for units

use std::f64::consts::PI;

// Stores values of units
const BASE: [&str; 4] = ["m", "kg", "s", "deg"];

pub type Unit = &'static [(&'static str, f64, [i8; BASE.len()])];

// Stores symbol, factor to base, the units that make up a quantity
pub const UNITS: Unit = &[
    // Distance
    ("m", 1.0, [1, 0, 0, 0]),
    ("km", 1000.0, [1, 0, 0, 0]),
    // Mass
    ("g", 0.001, [0, 1, 0, 0]),
    ("kg", 1.0, [0, 1, 0, 0]),
    // Time
    ("s", 1.0, [0, 0, 1, 0]),
    ("min", 60.0, [0, 0, 1, 0]),
    ("hr", 3600.0, [0, 0, 1, 0]),
    ("N", 1.0, [1, 1, -2, 0]),
    ("deg", 1.0, [0, 0, 0, 1]),
    ("rad", 180.0 / PI, [0, 0, 0, 1]),
];
