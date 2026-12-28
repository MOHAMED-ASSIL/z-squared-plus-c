//! A complex number `re + im·i`, which is also a point on the plane.

use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

/// Shorthand for building a complex number.
pub const fn complex(re: f64, im: f64) -> Complex {
    Complex { re, im }
}

impl Complex {
    /// The squared distance from zero. Cheaper than `length`, which needs a square root.
    pub fn length_squared(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn scale(self, k: f64) -> Complex {
        complex(self.re * k, self.im * k)
    }

    /// The dot product, treating both numbers as arrows.
    pub fn dot(self, other: Complex) -> f64 {
        self.re * other.re + self.im * other.im
    }
}

impl Add for Complex {
    type Output = Complex;
    fn add(self, other: Complex) -> Complex {
        complex(self.re + other.re, self.im + other.im)
    }
}

impl Sub for Complex {
    type Output = Complex;
    fn sub(self, other: Complex) -> Complex {
        complex(self.re - other.re, self.im - other.im)
    }
}

/// (a + bi)(c + di) = (ac - bd) + (ad + bc)i, because i² = -1.
impl Mul for Complex {
    type Output = Complex;
    fn mul(self, other: Complex) -> Complex {
        complex(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}
