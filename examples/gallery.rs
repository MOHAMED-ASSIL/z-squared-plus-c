//! Draws every place to an image file: `cargo run --release --example gallery`

use fractal_explorer::colour::PALETTES;
use fractal_explorer::places::PLACES;
use fractal_explorer::renderer::{render, save_png, Scene};
use std::path::Path;
use std::time::Instant;

fn main() {
    let (width, height) = (1280, 720);
    std::fs::create_dir_all("gallery").expect("could not create the gallery folder");
    for place in &PLACES {
        let palette = &PALETTES[place.palette];
        let scene = Scene {
            fractal: place.fractal,
            view: place.view,
            palette,
            detail: 1.0,
        };
        let start = Instant::now();
        let pixels = render(&scene, width, height, 3, || false).expect("never cancelled");
        let file = format!(
            "gallery/{}.png",
            place.name.to_lowercase().replace(' ', "-")
        );
        save_png(Path::new(&file), width, height, &pixels).expect("could not save the image");
        println!("{file}  {:.2} s", start.elapsed().as_secs_f32());
    }
}
