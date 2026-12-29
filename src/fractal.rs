//! The mathematics. Every fractal here comes from one experiment:
//!
//! > Take a point, apply a formula to it again and again, and watch.
//! > Does it stay nearby forever, or fly off to infinity?
//!
//! Points that stay form the set. The rest are coloured by how fast they escape.

use crate::complex::{complex, Complex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fractal {
    Mandelbrot,
    /// The same formula as Mandelbrot with `c` held fixed: each `c` gives a different set.
    Julia(Complex),
    Cubic,
    BurningShip,
}

/// What the experiment tells us about one point.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    /// The point never escaped: it belongs to the set.
    Inside,
    Escaped {
        /// Steps taken to escape, with a smooth fraction so colours have no bands.
        steps: f64,
        /// The direction in which points escape faster. Used to light the picture.
        slope: Complex,
        /// Estimated distance to the edge of the set.
        distance: f64,
    },
}

/// Beyond this distance a point can never return. (2 is enough in theory; a larger
/// value makes the smooth step count and the distance more accurate.)
const ESCAPE_RADIUS: f64 = 1000.0;

impl Fractal {
    pub fn name(self) -> &'static str {
        match self {
            Fractal::Mandelbrot => "Mandelbrot",
            Fractal::Julia(_) => "Julia",
            Fractal::Cubic => "Cubic",
            Fractal::BurningShip => "Burning Ship",
        }
    }

    pub fn formula(self) -> &'static str {
        match self {
            Fractal::Mandelbrot | Fractal::Julia(_) => "z → z² + c",
            Fractal::Cubic => "z → z³ + c",
            Fractal::BurningShip => "z → (|x| - |y|i)² + c",
        }
    }

    /// The highest power of z in the formula.
    fn power(self) -> f64 {
        match self {
            Fractal::Cubic => 3.0,
            _ => 2.0,
        }
    }

    /// Apply the formula once.
    fn step(self, z: Complex, c: Complex) -> Complex {
        match self {
            Fractal::Mandelbrot | Fractal::Julia(_) => z * z + c,
            Fractal::Cubic => z * z * z + c,
            Fractal::BurningShip => {
                let folded = fold(z, z);
                folded * folded + c
            }
        }
    }

    /// The derivative of `step`: if z is nudged by a tiny `nudge`, how far does the
    /// result move? These are the usual rules: (z²)' = 2z and (z³)' = 3z².
    fn step_nudge(self, z: Complex, nudge: Complex) -> Complex {
        match self {
            Fractal::Mandelbrot | Fractal::Julia(_) => (z * nudge).scale(2.0),
            Fractal::Cubic => (z * z * nudge).scale(3.0),
            Fractal::BurningShip => (fold(z, z) * fold(z, nudge)).scale(2.0),
        }
    }

    /// Where the experiment starts for a point on screen: the first z, and c.
    fn start(self, point: Complex) -> (Complex, Complex) {
        match self {
            Fractal::Julia(c) => (point, c),
            _ => (complex(0.0, 0.0), point),
        }
    }

    /// Run the experiment for one point.
    pub fn explore(self, point: Complex, max_steps: u32) -> Outcome {
        match self.steps_to_escape(point, max_steps) {
            Some(steps) => self.measure(point, steps),
            None => Outcome::Inside,
        }
    }

    /// Count the steps until the point escapes, or `None` if it never does.
    fn steps_to_escape(self, point: Complex, max_steps: u32) -> Option<u32> {
        let (mut z, c) = self.start(point);
        // If z ever returns to an earlier value it is going round in circles and will
        // never escape, so we can stop early. Remember a new value at steps 8, 16, 32...
        let mut remembered = z;
        let mut remember_at = 8;

        for step in 1..=max_steps {
            z = self.step(z, c);
            if z.length_squared() > ESCAPE_RADIUS * ESCAPE_RADIUS {
                return Some(step);
            }
            if (z - remembered).length_squared() < 1e-32 {
                return None;
            }
            if step == remember_at {
                remembered = z;
                remember_at *= 2;
            }
        }
        None
    }

    /// Follow an escaping point again, this time together with two imaginary neighbours:
    /// one a hair to its right and one a hair above. How they drift away from z gives
    /// the slope and the distance to the edge.
    fn measure(self, point: Complex, steps: u32) -> Outcome {
        let (mut z, c) = self.start(point);
        let (right, up) = (complex(1.0, 0.0), complex(0.0, 1.0));
        let none = complex(0.0, 0.0);

        // In a Julia set the neighbours start apart. In the others they start together
        // but have a different c, which pushes them apart again at every step.
        let is_julia = matches!(self, Fractal::Julia(_));
        let (mut to_right, mut to_up) = if is_julia { (right, up) } else { (none, none) };
        let (push_right, push_up) = if is_julia { (none, none) } else { (right, up) };

        for _ in 0..steps {
            to_right = self.step_nudge(z, to_right) + push_right;
            to_up = self.step_nudge(z, to_up) + push_up;
            z = self.step(z, c);
        }

        let size = z.length();
        // How far past the escape radius did it land? Turn that into a fraction of a step.
        let overshoot = (size.ln() / ESCAPE_RADIUS.ln()).ln() / self.power().ln();
        // How quickly |z| grows as the starting point moves right or up.
        let slope = complex(z.dot(to_right), z.dot(to_up)).scale(1.0 / size);
        Outcome::Escaped {
            steps: steps as f64 + 1.0 - overshoot,
            slope,
            distance: size * size.ln() / slope.length(),
        }
    }

    /// The path a point takes, for drawing on screen.
    pub fn path(self, point: Complex, max_steps: usize) -> Vec<Complex> {
        let (start, c) = self.start(point);
        std::iter::successors(Some(start), |&z| Some(self.step(z, c)))
            .take(max_steps)
            .take_while(|z| z.length() < 4.0)
            .collect()
    }
}

/// The Burning Ship folds the plane into one quarter before squaring. This applies the
/// mirror flips that fold `z` to any `arrow`. The usual formula is (|x| + |y|i)² + c, but
/// it draws the ship upside down when the imaginary axis points up. Using -|y| instead
/// gives its mirror image, with the ship the right way up.
fn fold(z: Complex, arrow: Complex) -> Complex {
    complex(arrow.re * z.re.signum(), -arrow.im * z.im.signum())
}
