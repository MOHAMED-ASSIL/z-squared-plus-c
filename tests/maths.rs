//! Checks the mathematics against facts we know to be true, and that drawing,
//! moving and saving behave.

use fractal_explorer::colour::PALETTES;
use fractal_explorer::complex::{complex, Complex};
use fractal_explorer::fractal::{Fractal, Outcome};
use fractal_explorer::places::PLACES;
use fractal_explorer::renderer::{render, save_numbered, save_png, size_4k, Renderer, Scene};
use fractal_explorer::view::View;
use std::sync::atomic::{AtomicUsize, Ordering};

const ALL: [Fractal; 4] = [
    Fractal::Mandelbrot,
    Fractal::Julia(complex(-0.8, 0.156)),
    Fractal::Cubic,
    Fractal::BurningShip,
];

fn is_inside(fractal: Fractal, re: f64, im: f64) -> bool {
    fractal.explore(complex(re, im), 5000) == Outcome::Inside
}

#[test]
fn known_points_of_the_mandelbrot_set() {
    for (re, im) in [
        (0.0, 0.0),
        (-1.0, 0.0),
        (-2.0, 0.0),
        (0.0, 1.0),
        (-0.1, 0.7),
    ] {
        assert!(
            is_inside(Fractal::Mandelbrot, re, im),
            "{re} + {im}i is in the set"
        );
    }
    for (re, im) in [
        (0.26, 0.0),
        (1.0, 0.0),
        (-2.01, 0.0),
        (0.0, 1.1),
        (0.5, 0.5),
    ] {
        assert!(
            !is_inside(Fractal::Mandelbrot, re, im),
            "{re} + {im}i is outside"
        );
    }
}

#[test]
fn known_points_of_the_cubic_set() {
    // On the real line the set ends at 2 / (3√3) = 0.3849...
    for (re, im) in [(0.0, 0.0), (0.384, 0.0), (-0.384, 0.0), (0.0, 1.0)] {
        assert!(is_inside(Fractal::Cubic, re, im), "{re} + {im}i is in");
    }
    for (re, im) in [(0.386, 0.0), (-0.386, 0.0), (0.0, 1.1)] {
        assert!(!is_inside(Fractal::Cubic, re, im), "{re} + {im}i is out");
    }
}

#[test]
fn known_points_of_the_burning_ship() {
    // For real c the fold changes nothing, so these match the Mandelbrot set.
    for (re, inside) in [(-2.0, true), (-1.0, true), (0.26, false), (-2.01, false)] {
        assert_eq!(is_inside(Fractal::BurningShip, re, 0.0), inside, "{re}");
    }
    // By hand: c = i repeats (i, -1 + i, -i, ...) and c = -i escapes. The other way round
    // would mean the ship is upside down.
    assert!(is_inside(Fractal::BurningShip, 0.0, 1.0));
    assert!(!is_inside(Fractal::BurningShip, 0.0, -1.0));
}

#[test]
fn julia_set_of_zero_is_the_unit_disc() {
    let disc = Fractal::Julia(complex(0.0, 0.0));
    assert!(is_inside(disc, 0.6, 0.7) && !is_inside(disc, 0.8, 0.7));
    // For this set the true distance to the edge is known: |z| - 1.
    let Outcome::Escaped {
        distance, slope, ..
    } = disc.explore(complex(1.01, 0.0), 5000)
    else {
        panic!("should escape");
    };
    assert!((distance / 0.01 - 1.0).abs() < 0.02, "distance {distance}");
    assert!(
        slope.re > 0.0 && slope.im.abs() < 1e-6 * slope.re,
        "should point outwards"
    );
}

#[test]
fn slope_matches_a_measured_slope() {
    // Move a little and see which way the smooth step count falls: escape gets faster there.
    let steps = |f: Fractal, p: Complex| match f.explore(p, 5000) {
        Outcome::Escaped { steps, .. } => steps,
        Outcome::Inside => panic!("{f:?} {p:?} should escape"),
    };
    for fractal in ALL {
        for point in [complex(0.61, 0.83), complex(-1.3, 0.72), complex(0.7, -0.9)] {
            let Outcome::Escaped { slope, .. } = fractal.explore(point, 5000) else {
                panic!("{fractal:?} {point:?} should escape");
            };
            let h = 1e-6;
            let measured = complex(
                steps(fractal, point - complex(h, 0.0)) - steps(fractal, point + complex(h, 0.0)),
                steps(fractal, point - complex(0.0, h)) - steps(fractal, point + complex(0.0, h)),
            );
            let agreement = slope.dot(measured) / (slope.length() * measured.length());
            assert!(agreement > 0.999, "{fractal:?} {point:?}: {agreement}");
        }
    }
}

#[test]
fn step_count_is_smooth() {
    let mut previous = None;
    for i in 0..20_000 {
        let point = complex(0.4 + i as f64 * 0.00005, 0.3);
        if let Outcome::Escaped { steps, .. } = Fractal::Mandelbrot.explore(point, 5000) {
            if let Some(before) = previous {
                let jump: f64 = steps - before;
                assert!(jump.abs() < 0.15, "jumped by {jump} at {point:?}");
            }
            previous = Some(steps);
        }
    }
}

#[test]
fn zooming_keeps_the_point_under_the_mouse_still() {
    let screen = (1600.0, 900.0);
    let mouse = View::HOME.to_plane(1200.0, 200.0, screen);
    let zoomed = View::HOME.zoomed(mouse, 0.01);
    let (x, y) = zoomed.to_screen(mouse, screen);
    assert!((x - 1200.0).abs() < 1e-6 && (y - 200.0).abs() < 1e-6);
}

#[test]
fn gliding_arrives_everywhere() {
    for place in &PLACES {
        let mut view = View::HOME;
        let mut frames = 0;
        while view != place.view {
            view = view.glide(place.view, 1.0 / 60.0);
            frames += 1;
            assert!(frames < 60 * 20, "never reached {}: {view:?}", place.name);
        }
    }
}

#[test]
fn gliding_arrives_at_the_deepest_zoom() {
    // Here the last steps of the journey are as small as 64-bit numbers can hold.
    let target = View::HOME.zoomed(complex(-1.754_9, 0.012_3), 0.0);
    let start = View {
        center: target.center + complex(3e-13, 2e-13),
        ..target
    };
    for frames_per_second in [30, 60, 144, 240] {
        let mut view = start;
        for _ in 0..frames_per_second * 20 {
            view = view.glide(target, 1.0 / frames_per_second as f64);
        }
        assert_eq!(view, target, "at {frames_per_second} frames per second");
    }
}

#[test]
fn every_place_shows_something() {
    for place in &PLACES {
        let palette = &PALETTES[place.palette];
        let scene = Scene {
            fractal: place.fractal,
            view: place.view,
            palette,
            detail: 1.0,
        };
        let pixels = render(&scene, 160, 90, 1, || false).unwrap();
        let colours: std::collections::HashSet<_> = pixels.chunks(4).collect();
        assert!(
            colours.len() > 1000,
            "{} has only {} colours",
            place.name,
            colours.len()
        );
    }
}

#[test]
fn a_cancelled_picture_stops_early() {
    let scene = Scene {
        fractal: Fractal::Mandelbrot,
        view: View::HOME,
        palette: &PALETTES[0],
        detail: 1.0,
    };
    let checks = AtomicUsize::new(0);
    let cancelled = || checks.fetch_add(1, Ordering::Relaxed) >= 5;
    assert!(render(&scene, 16, 10_000, 1, cancelled).is_none());
    // One check per row: far fewer than 10,000 means the other rows were skipped.
    assert!(checks.into_inner() < 5_000);
}

#[test]
fn saved_images_have_the_shape_of_the_window() {
    assert_eq!(size_4k((1280.0, 720.0)), (3840, 2160));
    assert_eq!(size_4k((1000.0, 1000.0)), (3840, 3840));
    assert_eq!(size_4k((600.0, 1200.0)), (1920, 3840));
}

#[test]
fn background_renderer_finishes_the_newest_request() {
    let mut renderer = Renderer::default();
    let scene = |width| Scene {
        fractal: Fractal::Mandelbrot,
        view: View {
            width,
            ..View::HOME
        },
        palette: &PALETTES[0],
        detail: 1.0,
    };
    for i in 1..=20 {
        renderer.request(scene(i as f64 * 0.1), 200, 120);
    }
    let start = std::time::Instant::now();
    loop {
        if let Some(picture) = renderer.latest() {
            if picture.finished && picture.scene == scene(2.0) {
                assert_eq!(picture.pixels.len(), 200 * 120 * 4);
                break;
            }
        }
        assert!(
            start.elapsed().as_secs() < 20,
            "the last request was never finished"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn a_saved_picture_reads_back_the_same() {
    let path = std::env::temp_dir().join(format!("fractal-test-{}.png", std::process::id()));
    // Every pixel is different, so a flipped or shifted picture would be noticed.
    let pixels: Vec<u8> = (0..3 * 2 * 4).collect();
    save_png(&path, 3, 2, &pixels).unwrap();

    let file = std::fs::File::open(&path).unwrap();
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut loaded = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut loaded).unwrap();
    std::fs::remove_file(&path).unwrap();

    assert_eq!((info.width, info.height), (3, 2));
    assert_eq!(loaded, pixels);
}

#[test]
fn saving_never_overwrites_a_picture() {
    let folder = std::env::temp_dir().join(format!("fractal-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let save = || save_numbered(&folder, 2, 2, &[255; 16]);

    // Save from several threads at once: each must get a file of its own.
    let mut paths: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8).map(|_| scope.spawn(save)).collect();
        threads
            .into_iter()
            .map(|t| t.join().unwrap().unwrap())
            .collect()
    });
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), 8);
    assert!(paths.iter().all(|path| path.metadata().unwrap().len() > 0));

    std::fs::remove_dir_all(&folder).unwrap();
    assert!(
        save().is_err(),
        "a missing folder must be reported, not ignored"
    );
}
