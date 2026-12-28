//! The control panel. It draws itself and reports what was clicked as an `Action`;
//! it never changes anything itself. `main.rs` decides what each action does.

use fractal_explorer::colour::{Palette, PALETTES};
use fractal_explorer::fractal::Fractal;
use fractal_explorer::places::{Place, PLACES};
use fractal_explorer::renderer::Scene;
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub enum Action {
    Choose(Fractal),
    Visit(&'static Place),
    Paint(&'static Palette),
    /// Multiply the detail by this much.
    Detail(f64),
    ToggleJulia,
    TogglePath,
    TogglePanel,
    GoHome,
    Save,
}

/// What the panel needs to know in order to draw itself.
pub struct Status<'a> {
    pub scene: &'a Scene,
    /// The constant to use when the Julia button is pressed.
    pub julia: Fractal,
    pub show_julia: bool,
    pub show_path: bool,
    pub drawing: bool,
    pub seconds: f32,
}

const WIDTH: f32 = 244.0;
const MARGIN: f32 = 16.0;
/// The panel is designed for a window this tall, then scaled to fit the real one.
const DESIGN_HEIGHT: f32 = 700.0;

const CARD: Color = Color::new(0.035, 0.040, 0.065, 0.86);
const BUTTON: Color = Color::new(1.0, 1.0, 1.0, 0.065);
const HOVER: Color = Color::new(1.0, 1.0, 1.0, 0.16);
const TEXT: Color = Color::new(0.93, 0.94, 0.97, 1.0);
const FAINT: Color = Color::new(0.60, 0.63, 0.72, 1.0);
const ACCENT: Color = Color::new(1.0, 0.77, 0.42, 1.0);

pub struct Panel {
    font: Option<Font>,
}

impl Panel {
    pub async fn new() -> Panel {
        // Falls back to macroquad's built-in font where this one doesn't exist.
        Panel {
            font: load_ttf_font("C:/Windows/Fonts/segoeui.ttf").await.ok(),
        }
    }

    fn scale(&self) -> f32 {
        (screen_height() / DESIGN_HEIGHT).clamp(0.6, 1.6)
    }

    pub fn is_under_mouse(&self) -> bool {
        mouse_position().0 < WIDTH * self.scale()
    }

    /// Draw the whole panel. Returns the action for whatever was clicked, if anything.
    pub fn draw(&self, status: &Status) -> Option<Action> {
        let scene = status.scene;
        let mut clicked = None;
        let mut button = |area: Rect, label: &str, active: bool, action: Action| {
            if self.button(area, label, active) {
                clicked = Some(action);
            }
        };
        draw_rectangle(0.0, 0.0, WIDTH * self.scale(), screen_height(), CARD);
        self.text(scene.fractal.name(), MARGIN, 38.0, 25.0, TEXT);
        self.text(scene.fractal.formula(), MARGIN, 62.0, 15.0, ACCENT);

        self.text("FRACTAL", MARGIN, 92.0, 10.0, FAINT);
        let fractals = [
            Fractal::Mandelbrot,
            status.julia,
            Fractal::Cubic,
            Fractal::BurningShip,
        ];
        for (i, fractal) in fractals.into_iter().enumerate() {
            let active = scene.fractal.name() == fractal.name();
            button(
                cell(i, 2, 99.0),
                fractal.name(),
                active,
                Action::Choose(fractal),
            );
        }

        self.text("PLACES TO VISIT", MARGIN, 176.0, 10.0, FAINT);
        for (i, place) in PLACES.iter().enumerate() {
            let active = scene.fractal == place.fractal && scene.view == place.view;
            button(cell(i, 2, 183.0), place.name, active, Action::Visit(place));
        }

        self.text("COLOURS", MARGIN, 324.0, 10.0, FAINT);
        for (i, palette) in PALETTES.iter().enumerate() {
            let area = cell(i, 5, 332.0);
            button(area, "", false, Action::Paint(palette));
            self.swatch(area, palette, scene.palette == palette);
        }

        self.text("DETAIL", MARGIN, 382.0, 10.0, FAINT);
        button(cell(0, 3, 390.0), "Less", false, Action::Detail(0.5));
        self.centred(&format!("{}x", scene.detail), cell(1, 3, 390.0), TEXT);
        button(cell(2, 3, 390.0), "More", false, Action::Detail(2.0));

        self.text("SHOW UNDER THE MOUSE", MARGIN, 440.0, 10.0, FAINT);
        button(
            cell(0, 2, 447.0),
            "Julia set",
            status.show_julia,
            Action::ToggleJulia,
        );
        button(
            cell(1, 2, 447.0),
            "Path of z",
            status.show_path,
            Action::TogglePath,
        );

        button(cell(0, 2, 487.0), "Start view", false, Action::GoHome);
        button(cell(1, 2, 487.0), "Save 4K image", false, Action::Save);

        let time = if status.drawing {
            "drawing...".to_string()
        } else {
            format!("{:.2} s", status.seconds)
        };
        let facts = [
            ("Zoom", zoom_text(scene.view.zoom())),
            ("Steps", format!("up to {}", scene.max_steps())),
            ("Drawn in", time),
            ("Real", format!("{:.14}", scene.view.center.re)),
            ("Imaginary", format!("{:.14}", scene.view.center.im)),
        ];
        for (i, (name, value)) in facts.iter().enumerate() {
            let y = 546.0 + i as f32 * 18.0;
            self.text(name, MARGIN, y, 12.0, FAINT);
            self.text(value, 84.0, y, 12.0, TEXT);
        }

        for (i, line) in [
            "Scroll to zoom, drag to move",
            "Right-click to open a Julia set",
            "Tab hides this panel",
        ]
        .iter()
        .enumerate()
        {
            self.text(line, MARGIN, 650.0 + i as f32 * 17.0, 11.5, FAINT);
        }
        clicked
    }

    /// A short message at the bottom of the window.
    pub fn draw_message(&self, message: &str) {
        let s = self.scale();
        let width = self.measure(message, 14.0) + 28.0;
        let x = (screen_width() / s - width) / 2.0;
        let y = screen_height() / s - 52.0;
        draw_rectangle(x * s, y * s, width * s, 32.0 * s, CARD);
        self.text(message, x + 14.0, y + 21.0, 14.0, TEXT);
    }

    /// A framed picture with a caption, in the bottom right corner.
    pub fn draw_preview(&self, picture: &Texture2D, size: f32, caption: &str) {
        let s = self.scale();
        let (x, y) = (
            screen_width() - size - 16.0 * s,
            screen_height() - size - 16.0 * s,
        );
        draw_rectangle(
            x - 1.0,
            y - 24.0 * s,
            size + 2.0,
            size + 24.0 * s + 1.0,
            CARD,
        );
        self.text(caption, x / s + 8.0, y / s - 8.0, 11.5, TEXT);
        let params = DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            ..Default::default()
        };
        draw_texture_ex(picture, x, y, WHITE, params);
    }

    // ---- building blocks, positioned in design units ----

    fn button(&self, area: Rect, label: &str, active: bool) -> bool {
        let s = self.scale();
        let hover = area.contains(Vec2::from(mouse_position()) / s);
        let fill = if hover { HOVER } else { BUTTON };
        draw_rectangle(area.x * s, area.y * s, area.w * s, area.h * s, fill);
        if active {
            draw_rectangle(
                area.x * s,
                (area.y + area.h - 2.0) * s,
                area.w * s,
                2.0 * s,
                ACCENT,
            );
        }
        self.centred(label, area, if active { ACCENT } else { TEXT });
        hover && is_mouse_button_pressed(MouseButton::Left)
    }

    fn swatch(&self, area: Rect, palette: &Palette, active: bool) {
        let s = self.scale();
        const STRIPES: usize = 20;
        let stripe = area.w / STRIPES as f32;
        for i in 0..STRIPES {
            let [r, g, b] = palette.at(i as f64 / STRIPES as f64);
            let x = area.x + i as f32 * stripe;
            // A hair wider than needed, so no gaps show between stripes.
            draw_rectangle(
                x * s,
                area.y * s,
                stripe * s + 0.5,
                area.h * s,
                Color::new(r, g, b, 1.0),
            );
        }
        if active {
            let (x, y, w, h) = (area.x - 2.0, area.y - 2.0, area.w + 4.0, area.h + 4.0);
            draw_rectangle_lines(x * s, y * s, w * s, h * s, 3.0 * s, ACCENT);
        }
    }

    fn centred(&self, label: &str, area: Rect, color: Color) {
        let x = area.x + (area.w - self.measure(label, 12.5)) / 2.0;
        self.text(label, x, area.y + area.h / 2.0 + 4.5, 12.5, color);
    }

    fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let (s, dpi) = (self.scale(), screen_dpi_scale());
        // Letters are drawn at the screen's true resolution, then scaled to stay sharp.
        let params = TextParams {
            font: self.font.as_ref(),
            font_size: (size * s * dpi).round() as u16,
            font_scale: 1.0 / dpi,
            color,
            ..Default::default()
        };
        draw_text_ex(text, x * s, y * s, params);
    }

    fn measure(&self, text: &str, size: f32) -> f32 {
        let (s, dpi) = (self.scale(), screen_dpi_scale());
        let pixels = (size * s * dpi).round() as u16;
        measure_text(text, self.font.as_ref(), pixels, 1.0 / dpi).width / s
    }
}

/// The area of button number `i` in a grid with this many columns, starting at `top`.
fn cell(i: usize, columns: usize, top: f32) -> Rect {
    const GAP: f32 = 6.0;
    const HEIGHT: f32 = 26.0;
    let width = (WIDTH - 2.0 * MARGIN - GAP * (columns - 1) as f32) / columns as f32;
    let (column, row) = ((i % columns) as f32, (i / columns) as f32);
    Rect::new(
        MARGIN + column * (width + GAP),
        top + row * (HEIGHT + GAP),
        width,
        HEIGHT,
    )
}

fn zoom_text(zoom: f64) -> String {
    match zoom {
        z if z < 1e3 => format!("{z:.1}x"),
        z if z < 1e6 => format!("{:.1} thousand x", z / 1e3),
        z if z < 1e9 => format!("{:.1} million x", z / 1e6),
        z if z < 1e12 => format!("{:.1} billion x", z / 1e9),
        z => format!("{:.1} trillion x", z / 1e12),
    }
}
