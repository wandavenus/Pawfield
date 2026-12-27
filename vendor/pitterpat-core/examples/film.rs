use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::{pet::*, raster::*, wear::Accessory};
use std::f32::consts::TAU;
use std::io::Write;

const FPS: f32 = 60.0;
const COLUMNS: usize = 10;

struct Scene {
    name: &'static str,
    warm: f32,
    speed: f32,
    cells: usize,
    every: f32,
    play: fn(f32) -> (Vec2, Input),
}

fn at(x: f32, y: f32) -> (Vec2, Input) {
    (vec2(x, y), Input::default())
}

fn held(x: f32, y: f32) -> (Vec2, Input) {
    (vec2(x, y), Input { held: true, ..Input::default() })
}

fn click(x: f32, y: f32, t: f32, when: &[f32]) -> (Vec2, Input) {
    let clicked = when.iter().any(|w| (t - w).abs() < 0.5 / FPS);
    (vec2(x, y), Input { clicked, ..Input::default() })
}

fn scroll(t: f32, turns: f32) -> (Vec2, Input) {
    let scroll = if (0.1..0.4).contains(&t) { turns / 18.0 } else { 0.0 };
    (vec2(0.6, -0.2), Input { scroll, ..Input::default() })
}

const SCENES: [Scene; 14] = [
    Scene {
        name: "trip",
        warm: 4.0,
        speed: 1.0,
        cells: 40,
        every: 0.07,
        play: |t| at(if t < 0.0 { 0.0 } else { 9.0 }, 0.0),
    },
    Scene {
        name: "circle",
        warm: 3.0,
        speed: 1.0,
        cells: 40,
        every: 0.09,
        play: |t| at(5.0 * (t * 1.1).sin(), 3.0 * (1.0 - (t * 1.1).cos())),
    },
    Scene {
        name: "drag",
        warm: 3.0,
        speed: 1.0,
        cells: 20,
        every: 0.12,
        play: |t| match t {
            t if t < 0.6 => held(0.05 + t * 0.4, 0.6 + t * 2.0),
            t if t < 1.7 => held(0.3 + 2.0 * ((t - 0.6) * 5.5).sin(), 1.8),
            _ => at(1.0, 1.8),
        },
    },
    Scene {
        name: "throw",
        warm: 3.0,
        speed: 1.0,
        cells: 20,
        every: 0.09,
        play: |t| match t {
            t if t < 0.5 => held(0.0, 0.6 + t),
            t if t < 0.8 => held((t - 0.5) * 11.0, 1.1 + (t - 0.5) * 5.0),
            _ => at(3.3, 2.6),
        },
    },
    Scene {
        name: "toy",
        warm: 3.0,
        speed: 1.0,
        cells: 20,
        every: 0.15,
        play: |t| if t < 2.6 { held(2.4 + 1.3 * t.min(1.2), 0.3) } else { at(4.0, 0.3) },
    },
    Scene { name: "scroll", warm: 6.0, speed: 1.0, cells: 10, every: 0.12, play: |t| scroll(t, 2.0) },
    Scene { name: "flick", warm: 6.0, speed: 1.0, cells: 20, every: 0.12, play: |t| scroll(t, 9.0) },
    Scene {
        name: "shake",
        warm: 1.0,
        speed: 1.0,
        cells: 40,
        every: 0.17,
        play: |t| {
            let shaken = t.min(3.0);
            at(t.min(3.2) * 1.5 + 1.2 + (shaken * 3.5 * TAU).sin(), 0.2 * t)
        },
    },
    Scene {
        name: "instant",
        warm: 3.0,
        speed: 2.0,
        cells: 30,
        every: 0.08,
        play: |t| match t {
            t if t < 0.2 => at(0.6, 0.0),
            t if t < 1.2 => at(0.6 + (t - 0.2) * 3.0, 0.0),
            t if t < 1.9 => at(3.6 + (t - 1.2) * 18.0, 0.0),
            _ => at(16.2, 0.0),
        },
    },
    Scene { name: "leaps", warm: 3.0, speed: 1.5, cells: 20, every: 0.07, play: |_| at(14.0, -2.0) },
    Scene {
        name: "tap",
        warm: 6.0,
        speed: 1.0,
        cells: 10,
        every: 0.06,
        play: |t| click(0.55, -0.35, t, &[0.05]),
    },
    Scene {
        name: "taps",
        warm: 6.0,
        speed: 1.0,
        cells: 20,
        every: 0.08,
        play: |t| click(if t < 0.5 { -0.5 } else { 0.5 }, -0.3, t, &[0.05, 0.55, 1.0]),
    },
    Scene {
        name: "pounce",
        warm: 6.0,
        speed: 1.0,
        cells: 10,
        every: 0.08,
        play: |t| click(1.1, 0.5, t, &[0.05]),
    },
    Scene {
        name: "gluetap",
        warm: 6.0,
        speed: 2.0,
        cells: 10,
        every: 0.07,
        play: |t| click(0.6, 0.0, t, &[0.05]),
    },
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let who = Species::from_id(&args[2]).unwrap_or_default();
    let scene = SCENES.iter().find(|s| s.name == args[3]).unwrap_or_else(|| {
        panic!("choose one of {}", SCENES.map(|s| s.name).join(", "));
    });
    let scale: f32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(72.0);
    let mut pet = Pet::new(who, 0, Accessory::None, 5);
    pet.temper.speed = scene.speed;
    let mut anchor = Vec2::ZERO;
    for _ in 0..(scene.warm * FPS) as usize {
        let (pointer, _) = (scene.play)(-1.0);
        anchor += pet.update(1.0 / FPS, Input { pointer: Some(pointer - anchor), ..Input::default() });
    }
    let probe = Canvas::for_scale(scale);
    let (w, h) = (probe.width, probe.height);
    let rows = scene.cells.div_ceil(COLUMNS);
    let mut out = vec![0u8; w * COLUMNS * h * rows * 3];
    let mut done = 0;
    for cell in 0..scene.cells {
        let mut pointer = Vec2::ZERO;
        while done <= (cell as f32 * scene.every * FPS) as usize {
            let (p, input) = (scene.play)(done as f32 / FPS);
            pointer = p;
            anchor += pet.update(1.0 / FPS, Input { pointer: Some(p - anchor), ..input });
            done += 1;
        }
        let mut c = Canvas::default();
        pet.draw(&mut c, scale, Outline::Sticker, true);
        let tip = ground_to_screen((pointer - anchor).extend(0.0)) * scale + c.anchor;
        let (ox, oy) = (cell % COLUMNS * w, cell / COLUMNS * h);
        for y in 0..h {
            for x in 0..w {
                let ground = screen_to_ground((vec2(x as f32, y as f32) - c.anchor) / scale) + anchor;
                let tile = (ground.x.floor() + ground.y.floor()).rem_euclid(2.0) > 0.5;
                let bg = if tile { [0x9Fu32, 0xC8, 0xD8] } else { [0xA9, 0xCF, 0xDD] };
                let bg = if x == 0 || y == 0 { [0xFFu32; 3] } else { bg };
                let p = c.pixels[y * w + x];
                let a = p >> 24;
                let from = vec2(x as f32, y as f32) - tip;
                let arrow = from.x >= 0.0 && from.y >= from.x * 0.9 && from.x + from.y < scale * 0.24;
                let o = ((oy + y) * w * COLUMNS + ox + x) * 3;
                for k in 0..3 {
                    let v = ((p >> (8 * k)) & 255) + bg[k] * (255 - a) / 255;
                    out[o + k] = if arrow { 0xD0 * u8::from(k == 0) } else { v.min(255) as u8 };
                }
            }
        }
    }
    let mut f = std::fs::File::create(&args[1]).unwrap();
    writeln!(f, "P6 {} {} 255", w * COLUMNS, h * rows).unwrap();
    f.write_all(&out).unwrap();
}
