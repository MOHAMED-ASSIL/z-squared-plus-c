//! Turning an `Outcome` into a colour, in three layers: a palette colour from the number
//! of steps, light and shadow from the slope, and a soft dark outline near the edge.

use crate::complex::{complex, Complex};
use crate::fractal::Outcome;

/// Red, green and blue, each from 0 to 1.
pub type Rgb = [f32; 3];

/// A loop of colours. The last one blends back into the first.
#[derive(PartialEq, Debug)]
pub struct Palette {
    pub name: &'static str,
    pub colours: [[u8; 3]; 6],
}

pub static PALETTES: [Palette; 5] = [
    Palette {
        name: "Twilight",
        colours: [
            [8, 18, 58],
            [22, 76, 148],
            [116, 190, 222],
            [252, 240, 214],
            [240, 158, 62],
            [104, 28, 60],
        ],
    },
    Palette {
        name: "Ocean",
        colours: [
            [4, 22, 44],
            [6, 70, 104],
            [18, 140, 150],
            [150, 224, 206],
            [246, 250, 236],
            [34, 106, 146],
        ],
    },
    Palette {
        name: "Ember",
        colours: [
            [20, 8, 18],
            [94, 16, 34],
            [204, 58, 28],
            [250, 156, 48],
            [255, 236, 176],
            [120, 40, 52],
        ],
    },
    Palette {
        name: "Orchid",
        colours: [
            [22, 12, 50],
            [82, 36, 122],
            [186, 72, 154],
            [250, 160, 166],
            [255, 232, 214],
            [92, 82, 164],
        ],
    },
    Palette {
        name: "Silver",
        colours: [
            [14, 16, 22],
            [58, 64, 78],
            [132, 140, 154],
            [226, 228, 230],
            [250, 246, 238],
            [96, 92, 96],
        ],
    },
];

const INSIDE: Rgb = [0.012, 0.014, 0.024];
/// Where the light comes from: the upper left.
const LIGHT: Complex = complex(-0.707, 0.707);

impl Palette {
    /// The colour at `position`, where 0..1 is one full loop.
    pub fn at(&self, position: f64) -> Rgb {
        let count = self.colours.len();
        let place = position.rem_euclid(1.0) * count as f64;
        let index = place as usize % count;
        let t = place.fract() as f32;
        let blend = t * t * (3.0 - 2.0 * t); // ease in and out of each colour
        let (from, to) = (self.colours[index], self.colours[(index + 1) % count]);
        std::array::from_fn(|i| (from[i] as f32 + (to[i] as f32 - from[i] as f32) * blend) / 255.0)
    }
}

/// `pixel_size` is the width of one pixel on the complex plane.
pub fn shade(outcome: Outcome, pixel_size: f64, palette: &Palette) -> Rgb {
    let Outcome::Escaped {
        steps,
        slope,
        distance,
    } = outcome
    else {
        return INSIDE;
    };
    // The square root stretches colours where steps are few and calms them where they are many.
    let base = palette.at(steps.max(0.0).sqrt() * 0.14);

    // Treat the picture as a landscape: slopes facing the light are bright.
    let facing = (slope.dot(LIGHT) / slope.length().max(1e-300)) as f32;
    let light = 0.80 + 0.34 * facing;
    let shine = 0.30 * facing.max(0.0).powi(10);

    // Darken within a pixel or so of the set, which draws its finest threads.
    let edge = 0.25
        + 0.75
            * ((distance / pixel_size) as f32 * 1.5)
                .clamp(0.0, 1.0)
                .sqrt();

    std::array::from_fn(|i| {
        let lit = base[i] * light + shine * (1.0 - base[i] * 0.5);
        INSIDE[i] + (lit - INSIDE[i]) * edge
    })
}
