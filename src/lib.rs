//! Fractal Explorer. Read the files in this order to follow the idea from maths to picture:
//!
//! 1. `complex`  - complex numbers
//! 2. `fractal`  - the formulas, and what happens to one point
//! 3. `colour`   - turning that answer into a colour
//! 4. `view`     - which part of the plane is on screen
//! 5. `renderer` - doing it for every pixel, sharing the work between processor cores
//! 6. `places`   - beautiful locations to visit
//!
//! The window and controls live in `main.rs` and `panel.rs`.

pub mod colour;
pub mod complex;
pub mod fractal;
pub mod places;
pub mod renderer;
pub mod view;
