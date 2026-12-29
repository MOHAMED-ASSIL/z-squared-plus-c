# Fractal Explorer

Zoom trillions of times into the Mandelbrot set and its relatives: endless detail from one
line of mathematics, `z → z² + c`. Written in Rust.

![The app showing the Mandelbrot set, with its control panel and Julia preview](gallery/screenshot.png)

## Motivation

I have always been interested in mathematics, and fractals are one of its best surprises: a
formula short enough to fit on one line draws a picture that never runs out of detail. I
wanted to explore that picture freely instead of looking at still images, and to understand
every step between the formula and the pixels.

## The idea

Take a point `c` on the plane. Start with `z = 0` and repeat one small formula:

    z → z² + c

Either `z` stays nearby forever, or it flies off to infinity. Try it with two numbers:

| `c` | The values of `z` | Result |
|---|---|---|
| `-1` | 0, -1, 0, -1, 0, ... | Stays: in the set |
| `1` | 0, 1, 2, 5, 26, ... | Escapes: not in the set |

Points that stay are the Mandelbrot set, drawn in black. The others are coloured by how
quickly they escape.

A **Julia set** uses the same formula but keeps `c` fixed and varies the starting `z`. Every
point of the plane has its own Julia set: move the mouse to see it change.

| Fractal | Formula |
|---|---|
| Mandelbrot | `z² + c` |
| Julia | `z² + c`, with `c` fixed |
| Cubic | `z³ + c` |
| Burning Ship | (\|x\| - \|y\|i)² + c, where `z = x + yi` |

The Burning Ship is usually written with `+`. The `-` draws its mirror image, so the ship is
the right way up.

## The problem and the solution

The formula is simple. Drawing it well, and fast enough to explore, is not: one picture has
over a million pixels, and each may need thousands of steps.

| Problem | Solution | Where |
|---|---|---|
| "Forever" cannot be computed | Stop when `z` is far enough away that it can never return, or after a maximum number of steps that grows with the zoom | `fractal.rs` |
| Points inside the set use every step | Notice when `z` repeats an earlier value: it is going in circles, so stop early | `fractal.rs` |
| Counting whole steps gives ugly bands of colour | Work out a fraction of a step from how far `z` overshot | `fractal.rs` |
| The finest threads are thinner than a pixel | Use the derivative to estimate the distance to the set, and darken pixels close to it | `fractal.rs`, `colour.rs` |
| Millions of pixels are slow to draw | Share the rows between processor cores | `renderer.rs` |
| The window must never freeze | Draw in the background: a rough picture first, then sharper ones, dropping work that is out of date | `renderer.rs` |

## Features

- Smooth zooming, up to about 4 trillion times
- Four fractals, eight places to visit and five colour palettes
- Light and shadow worked out from the slope of the fractal
- A live Julia set, and the path of `z`, for the point under the mouse
- 4K image export, in the shape of the window

## Run it

**Windows:** download `fractal-explorer.exe` from the
[latest release](https://github.com/MOHAMED-ASSIL/z-squared-plus-c/releases/latest) and open
it. There is nothing to install.

**From source:** install [Rust](https://rustup.rs), then run:

```
cargo run --release
```

Developed and tested on Windows.

## Controls

| Input | Action |
|---|---|
| Scroll | Zoom at the mouse |
| Drag | Move |
| Right-click | Open the Julia set for that point, or go back |
| `1` `2` `3` `4` | Mandelbrot, Julia, Cubic, Burning Ship |
| `P` | Show or hide the path `z` takes from the point under the mouse |
| `J` | Show or hide the Julia preview |
| `S` | Save a 4K image in the current folder |
| `H` | Back to the start view |
| `Tab` | Hide or show the panel |

## Project structure

The mathematics knows nothing about the window, so it can be read and tested on its own.
Read the files in this order. Each one builds on the one before.

| File | What it does |
|---|---|
| `src/complex.rs` | Adding and multiplying complex numbers |
| `src/fractal.rs` | The formulas, and the experiment on one point |
| `src/colour.rs` | Turning the result into a colour, with light and shadow |
| `src/view.rs` | The camera: moving and zooming |
| `src/renderer.rs` | Doing it for every pixel, sharing the work between processor cores |
| `src/places.rs` | The list of places to visit |
| `src/panel.rs` | The control panel |
| `src/main.rs` | The window, tying everything together |
| `tests/maths.rs` | Checks against known mathematical facts, and that drawing, moving and saving work |
| `examples/gallery.rs` | Redraws the places in `gallery/` |

```
cargo test
cargo run --release --example gallery
```

## Limits

- Zoom stops where 64-bit numbers run out of digits.
- The deepest views can take a minute or more to become fully sharp.
- The formulas are built in; new ones are added in the code.

## Try changing something

- **Add a place:** copy an entry in `places.rs` and use the numbers shown in the panel. The width of
  the view is 4.6 divided by the zoom.
- **Add a palette:** pick six colours in `colour.rs`.
- **Add a formula:** in `fractal.rs`, add a name, a `step`, and its derivative in
  `step_nudge`, then a button in `panel.rs` and a start view in `home` in `main.rs`.

## Gallery

| | |
|---|---|
| ![Triple Spiral](gallery/triple-spiral.png) | ![The Abyss](gallery/the-abyss.png) |
| ![Elephant Valley](gallery/elephant-valley.png) | ![The Armada](gallery/the-armada.png) |
| ![Dragon](gallery/dragon.png) | ![Snowflake](gallery/snowflake.png) |
| ![Seahorse Valley](gallery/seahorse-valley.png) | ![Hidden Copy](gallery/hidden-copy.png) |

## License

[MIT](LICENSE)
