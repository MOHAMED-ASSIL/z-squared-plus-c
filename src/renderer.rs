//! Drawing every pixel, sharing the work between processor cores.
//!
//! `render` draws one picture. `Renderer` runs it in the background, sending back a quick
//! rough picture first and then sharper ones, so the window never freezes.

use std::fs::{self, File};
use std::io::{BufWriter, ErrorKind, Result, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::colour::{shade, Palette, Rgb};
use crate::fractal::Fractal;
use crate::view::View;

/// Everything that decides what the picture looks like.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Scene {
    pub fractal: Fractal,
    pub view: View,
    pub palette: &'static Palette,
    /// Multiplies the number of steps. Higher reveals finer detail but takes longer.
    pub detail: f64,
}

/// A finished picture: four bytes (red, green, blue, opacity) per pixel.
pub struct Picture {
    pub scene: Scene,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub seconds: f32,
    /// False for the rough early versions.
    pub finished: bool,
}

impl Scene {
    /// Deeper zooms need more steps to tell points apart.
    pub fn max_steps(&self) -> u32 {
        let doublings = self.view.zoom().log2().max(0.0);
        ((300.0 + 130.0 * doublings) * self.detail) as u32
    }

    /// The colour of one pixel: the average of a `samples` x `samples` grid inside it,
    /// which gives smooth edges.
    fn pixel(&self, x: usize, y: usize, size: (f64, f64), samples: usize) -> Rgb {
        let pixel_size = self.view.width / size.0;
        let mut total = [0.0; 3];
        for i in 0..samples * samples {
            let offset = |k: usize| (k as f64 + 0.5) / samples as f64;
            let (sx, sy) = (
                x as f64 + offset(i % samples),
                y as f64 + offset(i / samples),
            );
            let point = self.view.to_plane(sx, sy, size);
            let colour = shade(
                self.fractal.explore(point, self.max_steps()),
                pixel_size,
                self.palette,
            );
            for (sum, value) in total.iter_mut().zip(colour) {
                *sum += value;
            }
        }
        total.map(|sum| sum / (samples * samples) as f32)
    }
}

/// Draw a scene. Returns `None` if `cancelled` became true along the way.
pub fn render(
    scene: &Scene,
    width: usize,
    height: usize,
    samples: usize,
    cancelled: impl Fn() -> bool + Sync,
) -> Option<Vec<u8>> {
    let mut pixels = vec![255; width * height * 4];
    let size = (width as f64, height as f64);

    // A shared to-do list of rows. Each thread takes the next row when it is ready, so
    // threads that get easy rows simply do more of them.
    let rows = Mutex::new(pixels.chunks_mut(width * 4).enumerate());
    // Use one thread fewer than there are cores, to leave room for the window.
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    let threads = (cores - 1).max(1);

    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let next = rows.lock().unwrap().next();
                let Some((y, row)) = next else { break };
                if cancelled() {
                    break;
                }
                for x in 0..width {
                    let colour = scene.pixel(x, y, size, samples);
                    for i in 0..3 {
                        row[x * 4 + i] = (colour[i].clamp(0.0, 1.0) * 255.0) as u8;
                    }
                }
            });
        }
    });
    (!cancelled()).then_some(pixels)
}

struct Job {
    id: usize,
    scene: Scene,
    width: usize,
    height: usize,
}

/// Draws scenes on a background thread.
pub struct Renderer {
    jobs: Sender<Job>,
    pictures: Receiver<Picture>,
    newest: Arc<AtomicUsize>,
    last: Option<(Scene, usize, usize)>,
}

impl Default for Renderer {
    fn default() -> Self {
        let (jobs, inbox) = channel();
        let (outbox, pictures) = channel();
        let newest = Arc::new(AtomicUsize::new(0));
        let newest_job = newest.clone();
        std::thread::spawn(move || work(inbox, outbox, newest_job));
        Renderer {
            jobs,
            pictures,
            newest,
            last: None,
        }
    }
}

impl Renderer {
    /// Ask for a scene. Asking again for the same thing does nothing.
    pub fn request(&mut self, scene: Scene, width: usize, height: usize) {
        if self.last == Some((scene, width, height)) || width == 0 || height == 0 {
            return;
        }
        self.last = Some((scene, width, height));
        let id = self.newest.fetch_add(1, Ordering::Relaxed) + 1;
        // Sending only fails if the worker is gone, and then there is nothing to draw with.
        let _ = self.jobs.send(Job {
            id,
            scene,
            width,
            height,
        });
    }

    /// The most recent picture, if a new one has arrived.
    pub fn latest(&self) -> Option<Picture> {
        self.pictures.try_iter().last()
    }
}

fn work(inbox: Receiver<Job>, outbox: Sender<Picture>, newest: Arc<AtomicUsize>) {
    while let Ok(first) = inbox.recv() {
        // Skip straight to the most recent request.
        let job = inbox.try_iter().last().unwrap_or(first);
        let start = Instant::now();

        // (shrink, samples): a small rough picture, then full size, then smooth edges.
        for (shrink, samples) in [(4, 1), (1, 1), (1, 2)] {
            // The rough one always completes, so there is something to see while moving.
            let cancelled = || shrink == 1 && newest.load(Ordering::Relaxed) != job.id;
            let (width, height) = (job.width.div_ceil(shrink), job.height.div_ceil(shrink));
            let Some(pixels) = render(&job.scene, width, height, samples, cancelled) else {
                break;
            };
            let picture = Picture {
                scene: job.scene,
                width,
                height,
                pixels,
                seconds: start.elapsed().as_secs_f32(),
                finished: samples > 1,
            };
            if outbox.send(picture).is_err() {
                return; // the window has closed
            }
        }
    }
}

/// The size of a 4K image with the same shape as the window: its longer side is 3840 pixels.
pub fn size_4k(window: (f64, f64)) -> (usize, usize) {
    let scale = 3840.0 / window.0.max(window.1);
    let pixels = |length: f64| ((length * scale).round() as usize).max(1);
    (pixels(window.0), pixels(window.1))
}

/// Save a picture as `fractal-1.png`, or the next number that is free.
pub fn save_numbered(folder: &Path, width: usize, height: usize, pixels: &[u8]) -> Result<PathBuf> {
    let mut number = 1;
    loop {
        let path = folder.join(format!("fractal-{number}.png"));
        // `create_new` refuses to touch an existing file, so nothing is ever overwritten.
        match File::create_new(&path) {
            Ok(file) => {
                if let Err(error) = write_png(file, width, height, pixels) {
                    let _ = fs::remove_file(&path); // don't leave half a picture behind
                    return Err(error);
                }
                return Ok(path);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    }
}

/// Save a picture as a PNG file, replacing any file already there.
pub fn save_png(path: &Path, width: usize, height: usize, pixels: &[u8]) -> Result<()> {
    write_png(File::create(path)?, width, height, pixels)
}

fn write_png(file: File, width: usize, height: usize, pixels: &[u8]) -> Result<()> {
    let mut file = BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_adaptive_filter(png::AdaptiveFilterType::Adaptive); // smaller files
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    writer.finish()?;
    file.flush()
}
