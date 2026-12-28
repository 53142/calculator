// File to store everything needed for units

use std::{f64::consts::PI, ops::{Add, Div, Mul, Sub}};

// Stores values of units
const BASE: [&str; 3] = ["m", "kg", "s"];

pub type Dim = [i8; BASE.len()];
pub type Unit = (&'static str, f64, Dim);

// Stores symbol, factor to base, the units that make up a quantity
pub const UNITS: &[Unit] = &[
    // Distance
    ("m", 1.0, [1, 0, 0]),
    ("km", 1000.0, [1, 0, 0]),
    // Mass
    ("g", 1.0, [0, 1, 0]),
    ("kg", 1000.0, [0, 1, 0]),
    // Time
    ("s", 1.0, [0, 0, 1]),
    ("min", 60.0, [0, 0, 1]),
    ("hr", 3600.0, [0, 0, 1]),
    ("N", 1.0, [1, 1, -2]),
    ("deg", 1.0, [0, 0, 0]),
    ("rad", PI / 180.0, [0, 0, 0]),
];

pub struct Quantity {
    pub value: f64,
    pub dim: Dim,
}

impl Add for Quantity {
    type Output = Result<Quantity, &'static str>;

    fn add(self, rhs: Self) -> Self::Output {
        // can't properly add units of different amounts
        if self.dim != rhs.dim {
            return Err("Can't add unmatching units!")
        }
        Ok(Quantity {
            value: self.value + rhs.value,
            dim: self.dim, 
        })
    }
}

impl Sub for Quantity {
    type Output = Result<Quantity, &'static str>;
    
    fn sub(self, rhs: Self) -> Self::Output {
        self + Quantity { value: -rhs.value, dim: rhs.dim }
    }
}

impl Mul for Quantity {
    type Output = Quantity;

    fn mul(self, rhs: Self) -> Self::Output {
        Quantity {
            value: self.value * rhs.value,
            dim: std::array::from_fn(|i| self.dim[i] + rhs.dim[i])
        }
    }
}

impl Div for Quantity {
    type Output = Quantity;

    fn div(self, rhs: Self) -> Self::Output {
        Quantity {
            value: self.value / rhs.value,
            dim: std::array::from_fn(|i| self.dim[i] - rhs.dim[i])
        }
    }
}

// TODO: IMPLEMENT POWF for units