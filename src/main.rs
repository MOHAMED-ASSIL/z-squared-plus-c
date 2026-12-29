//! The window: reads the mouse and keyboard, moves the camera, and shows the pictures
//! that the background renderer sends back.

// Don't open an extra console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod panel;

use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};

use fractal_explorer::colour::PALETTES;
use fractal_explorer::complex::{complex, Complex};
use fractal_explorer::fractal::Fractal;
use fractal_explorer::renderer::{render, save_numbered, size_4k, Picture, Renderer, Scene};
use fractal_explorer::view::View;
use macroquad::prelude::*;
use panel::{Action, Panel, Status};

/// A picture that has been sent to the graphics card, ready to draw.
struct Shown {
    texture: Texture2D,
    scene: Scene,
    seconds: f32,
    finished: bool,
}

impl Shown {
    fn new(picture: Picture) -> Shown {
        let (width, height) = (picture.width as u16, picture.height as u16);
        Shown {
            texture: Texture2D::from_rgba8(width, height, &picture.pixels),
            scene: picture.scene,
            seconds: picture.seconds,
            finished: picture.finished,
        }
    }
}

struct App {
    /// What we are looking at now.
    scene: Scene,
    /// Where the camera is heading.
    target: View,
    renderer: Renderer,
    shown: Option<Shown>,

    preview: Renderer,
    preview_shown: Option<Shown>,
    /// The Julia set most recently opened.
    julia: Fractal,
    /// Where we last were in the Mandelbrot set, to return to from a Julia set.
    way_back: View,

    panel: Panel,
    show_panel: bool,
    show_julia: bool,
    show_path: bool,
    dragging: bool,

    message: String,
    message_until: f64,
    /// True while a 4K image is being drawn, so that only one is drawn at a time.
    saving: bool,
    saved: (Sender<String>, Receiver<String>),
}

fn screen_size() -> (f64, f64) {
    (screen_width() as f64, screen_height() as f64)
}

/// Convert a length in window units to real pixels on this display.
fn to_pixels(length: f32) -> usize {
    (length * screen_dpi_scale()).round() as usize
}

impl App {
    async fn new() -> App {
        App {
            scene: Scene {
                fractal: Fractal::Mandelbrot,
                view: View::HOME,
                palette: &PALETTES[0],
                detail: 1.0,
            },
            target: View::HOME,
            renderer: Renderer::default(),
            shown: None,
            preview: Renderer::default(),
            preview_shown: None,
            julia: Fractal::Julia(complex(-0.8, 0.156)),
            way_back: View::HOME,
            panel: Panel::new().await,
            show_panel: true,
            show_julia: true,
            show_path: false,
            dragging: false,
            message: String::new(),
            message_until: 0.0,
            saving: false,
            saved: channel(),
        }
    }

    fn mouse_on_panel(&self) -> bool {
        self.show_panel && self.panel.is_under_mouse()
    }

    /// The point of the complex plane under the mouse.
    fn point_under_mouse(&self) -> Complex {
        let (x, y) = mouse_position();
        self.scene.view.to_plane(x as f64, y as f64, screen_size())
    }

    fn say(&mut self, message: String, seconds: f64) {
        self.message = message;
        self.message_until = get_time() + seconds;
    }

    // ---- actions ----------------------------------------------------------

    fn perform(&mut self, action: Action) {
        match action {
            Action::Choose(fractal) => self.open(fractal),
            Action::Visit(place) => {
                self.open(place.fractal); // begin from the start view, then fly in
                self.scene.palette = &PALETTES[place.palette];
                self.target = place.view;
            }
            Action::Paint(palette) => self.scene.palette = palette,
            Action::Detail(factor) => {
                self.scene.detail = (self.scene.detail * factor).clamp(0.25, 16.0);
            }
            Action::ToggleJulia => self.show_julia = !self.show_julia,
            Action::TogglePath => self.show_path = !self.show_path,
            Action::TogglePanel => self.show_panel = !self.show_panel,
            Action::GoHome => self.target = self.home(),
            Action::Save => self.save(),
        }
    }

    /// Show a fractal from its start view.
    fn open(&mut self, fractal: Fractal) {
        if self.scene.fractal == Fractal::Mandelbrot {
            self.way_back = self.scene.view;
        }
        if matches!(fractal, Fractal::Julia(_)) {
            self.julia = fractal;
        }
        self.scene.fractal = fractal;
        self.scene.view = self.home();
        self.target = self.home();
    }

    fn home(&self) -> View {
        match self.scene.fractal {
            Fractal::Mandelbrot => View::HOME,
            Fractal::BurningShip => View::HOME_SHIP,
            Fractal::Julia(_) | Fractal::Cubic => View::HOME_CENTRED,
        }
    }

    /// Right-click: from the Mandelbrot set into the matching Julia set, and back again.
    fn switch_julia(&mut self) {
        match self.scene.fractal {
            Fractal::Mandelbrot => self.open(Fractal::Julia(self.point_under_mouse())),
            Fractal::Julia(_) => {
                self.open(Fractal::Mandelbrot);
                self.scene.view = self.way_back;
                self.target = self.way_back;
            }
            _ => {}
        }
    }

    /// Draw the current view in 4K on another thread and save it. The image has the same
    /// shape as the window, so it shows exactly what is on screen.
    fn save(&mut self) {
        if self.saving {
            return;
        }
        self.saving = true;
        // Stays up until the thread below reports back.
        self.say("Drawing a 4K image...".to_string(), f64::INFINITY);
        let (scene, sender) = (self.scene, self.saved.0.clone());
        let (width, height) = size_4k(screen_size());
        std::thread::spawn(move || {
            let pixels = render(&scene, width, height, 2, || false).expect("never cancelled");
            let message = match save_numbered(Path::new(""), width, height, &pixels) {
                Ok(path) => format!("Saved {}", path.display()),
                Err(error) => format!("Could not save the image: {error}"),
            };
            let _ = sender.send(message); // fails only when the window is closing
        });
    }

    // ---- one frame --------------------------------------------------------

    fn read_keyboard(&mut self) {
        let keys = [
            (KeyCode::Tab, Action::TogglePanel),
            (KeyCode::H, Action::GoHome),
            (KeyCode::J, Action::ToggleJulia),
            (KeyCode::P, Action::TogglePath),
            (KeyCode::S, Action::Save),
            (KeyCode::Key1, Action::Choose(Fractal::Mandelbrot)),
            (KeyCode::Key2, Action::Choose(self.julia)),
            (KeyCode::Key3, Action::Choose(Fractal::Cubic)),
            (KeyCode::Key4, Action::Choose(Fractal::BurningShip)),
        ];
        for (key, action) in keys {
            if is_key_pressed(key) {
                self.perform(action);
            }
        }
    }

    fn read_mouse(&mut self) {
        // How far the mouse moved, measured on the plane.
        let moved = mouse_delta_position();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.dragging = !self.mouse_on_panel();
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.dragging = false;
        }
        if self.dragging {
            let (width, height) = screen_size();
            let half = self.scene.view.width / 2.0;
            let shift = complex(
                moved.x as f64 * half,
                -moved.y as f64 * half * height / width,
            );
            self.scene.view.center = self.scene.view.center + shift;
            self.target.center = self.target.center + shift;
        }
        if self.mouse_on_panel() {
            return;
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            // Windows counts 120 per notch, and less for the small movements of a touchpad.
            let notches = if cfg!(windows) {
                wheel / 120.0
            } else {
                wheel.signum()
            };
            let factor = 0.75_f64.powf(notches as f64);
            self.target = self.target.zoomed(self.point_under_mouse(), factor);
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            self.switch_julia();
        }
    }

    /// Move the camera, ask for new pictures and collect finished ones.
    fn update(&mut self) {
        self.scene.view = self
            .scene
            .view
            .glide(self.target, get_frame_time().min(0.1) as f64);

        self.renderer.request(
            self.scene,
            to_pixels(screen_width()),
            to_pixels(screen_height()),
        );
        if let Some(picture) = self.renderer.latest() {
            self.shown = Some(Shown::new(picture));
        }

        if self.previewing() {
            let scene = Scene {
                fractal: Fractal::Julia(self.point_under_mouse()),
                view: View {
                    width: 3.4,
                    ..View::HOME_CENTRED
                },
                detail: 1.0,
                ..self.scene
            };
            let size = to_pixels(self.preview_size());
            self.preview.request(scene, size, size);
        }
        if let Some(picture) = self.preview.latest() {
            self.preview_shown = Some(Shown::new(picture));
        }

        if let Ok(message) = self.saved.1.try_recv() {
            self.saving = false;
            self.say(message, 5.0);
        }
    }

    fn previewing(&self) -> bool {
        self.show_julia && self.scene.fractal == Fractal::Mandelbrot && !self.mouse_on_panel()
    }

    fn preview_size(&self) -> f32 {
        (screen_height() * 0.3).round()
    }

    fn draw(&mut self) {
        clear_background(BLACK);
        if let Some(shown) = &self.shown {
            self.draw_fractal(shown);
        }
        if self.show_path && !self.mouse_on_panel() {
            self.draw_path();
        }
        if self.previewing() {
            if let Some(shown) = &self.preview_shown {
                self.panel.draw_preview(
                    &shown.texture,
                    self.preview_size(),
                    "Julia set at the mouse",
                );
            }
        }
        if self.show_panel {
            let status = Status {
                scene: &self.scene,
                julia: self.julia,
                show_julia: self.show_julia,
                show_path: self.show_path,
                drawing: !self
                    .shown
                    .as_ref()
                    .is_some_and(|s| s.finished && s.scene == self.scene),
                seconds: self.shown.as_ref().map_or(0.0, |s| s.seconds),
            };
            if let Some(action) = self.panel.draw(&status) {
                self.perform(action);
            }
        }
        if get_time() < self.message_until {
            self.panel.draw_message(&self.message);
        }
    }

    /// The newest picture may be of a slightly older view. Stretching it to where it
    /// belongs keeps motion smooth while a sharper one is on its way.
    fn draw_fractal(&self, shown: &Shown) {
        let old = shown.scene.view;
        let scale = old.width / self.scene.view.width;
        let (x, y) = self.scene.view.to_screen(old.center, screen_size());
        let size = vec2(screen_width(), screen_height()) * scale as f32;
        let params = DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        };
        let corner = vec2(x as f32, y as f32) - size / 2.0;
        draw_texture_ex(&shown.texture, corner.x, corner.y, WHITE, params);
    }

    /// Connect the values z takes, starting from the point under the mouse.
    fn draw_path(&self) {
        const LENGTH: usize = 300;
        let to_screen = |z: Complex| {
            let (x, y) = self.scene.view.to_screen(z, screen_size());
            vec2(x as f32, y as f32)
        };
        let path = self.scene.fractal.path(self.point_under_mouse(), LENGTH);
        for (i, pair) in path.windows(2).enumerate() {
            let (a, b) = (to_screen(pair[0]), to_screen(pair[1]));
            let fade = 1.0 - i as f32 / LENGTH as f32;
            draw_line(
                a.x,
                a.y,
                b.x,
                b.y,
                1.2,
                Color::new(1.0, 1.0, 1.0, 0.55 * fade),
            );
            draw_circle(b.x, b.y, 2.5, Color::new(1.0, 0.77, 0.42, fade));
        }
    }
}

fn window() -> Conf {
    Conf {
        window_title: "Fractal Explorer".to_string(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    // The window opens at 1280 x 720 real pixels, which is small on a dense display.
    let dpi = screen_dpi_scale();
    if dpi > 1.0 {
        let size = vec2(1280.0, 720.0) * dpi.min(1.25) / dpi;
        request_new_screen_size(size.x, size.y);
        // It grows down and to the right, so move it up to keep it all on screen.
        macroquad::miniquad::window::set_window_position(60, 20);
    }

    let mut app = App::new().await;
    loop {
        app.read_keyboard();
        app.read_mouse();
        app.update();
        app.draw();
        next_frame().await;
    }
}
