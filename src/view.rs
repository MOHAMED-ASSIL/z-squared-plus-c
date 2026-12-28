//! The camera: which rectangle of the complex plane is on screen.

use crate::complex::{complex, Complex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub center: Complex,
    /// Width of the visible area. Halving it doubles the zoom.
    pub width: f64,
}

/// Beyond this zoom, neighbouring pixels are too close for 64-bit numbers to tell apart.
const SMALLEST_WIDTH: f64 = 1e-12;
const LARGEST_WIDTH: f64 = 12.0;

impl View {
    pub const HOME: View = View {
        center: complex(-0.55, 0.0),
        width: 4.6,
    };
    /// For fractals that are symmetric around zero.
    pub const HOME_CENTRED: View = View {
        center: complex(0.0, 0.0),
        width: 5.2,
    };
    pub const HOME_SHIP: View = View {
        center: complex(-0.6, 0.55),
        width: 5.2,
    };

    pub fn zoom(self) -> f64 {
        View::HOME.width / self.width
    }

    /// The point of the plane under a screen position. Screen y points down, but the
    /// imaginary axis points up, so y is flipped.
    pub fn to_plane(self, x: f64, y: f64, screen: (f64, f64)) -> Complex {
        let pixel = self.width / screen.0;
        self.center + complex((x - screen.0 / 2.0) * pixel, (screen.1 / 2.0 - y) * pixel)
    }

    /// The reverse of `to_plane`.
    pub fn to_screen(self, point: Complex, screen: (f64, f64)) -> (f64, f64) {
        let pixel = self.width / screen.0;
        let offset = point - self.center;
        (
            screen.0 / 2.0 + offset.re / pixel,
            screen.1 / 2.0 - offset.im / pixel,
        )
    }

    /// Zoom so that `anchor` stays exactly where it is on screen.
    pub fn zoomed(self, anchor: Complex, factor: f64) -> View {
        let width = (self.width * factor).clamp(SMALLEST_WIDTH, LARGEST_WIDTH);
        let center = anchor + (self.center - anchor).scale(width / self.width);
        View { center, width }
    }

    /// Move smoothly towards `target`. Zooming is multiplication, so to look steady it
    /// must change by an equal *ratio* each second, which means working with logarithms.
    pub fn glide(self, target: View, seconds: f64) -> View {
        const EASE: f64 = 7.0;
        const TOP_SPEED: f64 = 2.6;
        // At the deepest zooms, rounding stops smaller movements from making progress.
        const SMALLEST_MOVE: f64 = 5e-15;
        let gap = (target.width / self.width).ln();
        let offset = self.center - target.center;
        if gap.abs() < 1e-3 && offset.length() < (target.width * 1e-4).max(SMALLEST_MOVE) {
            return target;
        }
        let eased = 1.0 - (-EASE * seconds).exp();
        let change = (gap * eased).clamp(-TOP_SPEED * seconds, TOP_SPEED * seconds);
        let width = self.width * change.exp();
        // The part of the journey still to go, measured in width, or in time for a pure pan.
        let remaining = if gap.abs() < 1e-3 {
            1.0 - eased
        } else {
            (width - target.width) / (self.width - target.width)
        };
        View {
            center: target.center + offset.scale(remaining),
            width,
        }
    }
}
