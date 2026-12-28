//! Beautiful places to visit, each with a colour palette that suits it.

use crate::complex::complex;
use crate::fractal::Fractal;
use crate::view::View;

#[derive(PartialEq, Debug)]
pub struct Place {
    pub name: &'static str,
    pub fractal: Fractal,
    pub view: View,
    /// Index into `PALETTES`.
    pub palette: usize,
}

const fn at(re: f64, im: f64, width: f64) -> View {
    View {
        center: complex(re, im),
        width,
    }
}

pub static PLACES: [Place; 8] = [
    Place {
        name: "Seahorse Valley",
        fractal: Fractal::Mandelbrot,
        view: at(-0.7463, 0.1240, 0.012),
        palette: 0,
    },
    Place {
        name: "Elephant Valley",
        fractal: Fractal::Mandelbrot,
        view: at(0.2788, 0.0092, 0.0062),
        palette: 1,
    },
    Place {
        name: "Triple Spiral",
        fractal: Fractal::Mandelbrot,
        view: at(-0.0888, 0.6548, 0.0036),
        palette: 3,
    },
    Place {
        name: "Hidden Copy",
        fractal: Fractal::Mandelbrot,
        view: at(-1.7549, 0.0, 0.085),
        palette: 4,
    },
    Place {
        name: "The Abyss",
        fractal: Fractal::Mandelbrot,
        view: at(-0.743_643_887_037_158_7, 0.131_825_904_205_312, 6e-11),
        palette: 0,
    },
    Place {
        name: "The Armada",
        fractal: Fractal::BurningShip,
        view: at(-1.757, 0.044, 0.15),
        palette: 2,
    },
    Place {
        name: "Dragon",
        fractal: Fractal::Julia(complex(-0.8, 0.156)),
        view: at(0.0, 0.0, 3.6),
        palette: 2,
    },
    Place {
        name: "Snowflake",
        fractal: Fractal::Julia(complex(-0.4, 0.6)),
        view: at(0.0, 0.0, 3.4),
        palette: 1,
    },
];
