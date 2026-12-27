use super::duck::{WADDLER, wings};
use super::*;
use glam::{vec2, vec3};

const COMB: Paint = Paint::Fixed(vec3(0.98, 0.53, 0.53));

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.015, 0.074, 0.225),
        vec3(0.025, 0.080, 0.0),
        [0.0, 0.50, 0.85, 0.46],
        0.86,
        64.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.070, 0.040, 0.024, 0.023],
        paw: vec3(0.062, 0.052, 0.020),
        toes: 0.020,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.120, 0.0, 0.310),
            waist: vec3(-0.020, 0.0, 0.310),
            neck: vec3(0.090, 0.0, 0.360),
            atlas: vec3(0.120, 0.0, 0.500),
            jaw: vec3(0.200, 0.0, 0.540),
            vertebrae: [14, 7, 1, 14, 5],
        },
        thorax: [vec3(0.055, 0.0, 0.290), vec3(0.160, 0.152, 0.150)],
        belly: [vec3(-0.045, 0.0, 0.272), vec3(0.165, 0.160, 0.142)],
        rump: [vec3(-0.140, 0.0, 0.300), vec3(0.128, 0.124, 0.120)],
        throat: [0.122, 0.106],
        head: [vec3(0.145, 0.0, 0.595), vec3(0.168, 0.172, 0.164)],
        ear: vec3(0.10, 0.0, 0.745),
        tail_from: vec3(-0.215, 0.0, 0.350),
        tail_to: vec3(-0.330, 0.0, 0.505),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.050, 0.125, 0.330),
            bones: [0.110, 0.120, 0.130],
            folded: [vec3(-0.8, 0.62, -0.40), vec3(0.72, 0.10, -0.25), vec3(-1.0, 0.0, 0.10)],
        }),
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.285, 0.0, 0.578), vec3(0.372, 0.0, 0.552)],
        [0.052, 0.018],
        Paint::Accent,
        0.010,
    ));
    p.push(cone(
        JAW,
        [vec3(0.275, 0.0, 0.552), vec3(0.335, 0.0, 0.536)],
        [0.034, 0.014],
        Paint::Accent,
        0.008,
    ));
    for (x, z, r) in [(0.222f32, 0.752f32, 0.036f32), (0.160, 0.778, 0.044), (0.092, 0.762, 0.038)] {
        p.push(ball(HEAD, vec3(x, 0.0, z), vec3(r, r * 0.66, r * 1.15), COMB, 0.012));
    }
    both(&mut p, [JAW, JAW], |b, s| {
        ball(b, vec3(0.292, 0.020 * s, 0.492), vec3(0.022, 0.021, 0.038), COMB, 0.008)
    });
    cheeks(&mut p, vec3(0.165, 0.090, 0.545), vec3(0.095, 0.086, 0.088), Paint::Fur);
    let fan = [(0.0f32, vec3(-0.325, 0.0, 0.520)), (0.050, vec3(-0.316, 0.052, 0.462))];
    for (y, tip) in fan {
        for s in [1.0f32, -1.0] {
            if y > 0.0 || s > 0.0 {
                let ends = [vec3(-0.205, y * s, 0.350), mirror(tip, s)];
                p.push(fin(TAIL, ends, [0.076, 0.040], Vec3::Y, 0.62, Paint::Dark, 0.025));
            }
        }
    }
    wings(&f, [0.064, 0.076, 0.066, 0.034], 0.42, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 44.0,
                eye_el: 6.0,
                eye_size: vec2(0.026, 0.032),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Beak,
                mouth_el: -14.0,
                cheek: vec2(58.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE],
                lift: 0.075,
                sway: 0.10,
                flutter: 0.45,
                max_speed: 2.5,
                max_turn: 4.6,
                thrust: 9.0,
                ..WADDLER
            },
            temperament: Temperament { sleepy: 0.4, wag: 0.4, floppy: 0.5 },
            voice_hz: 420.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("hen", [0xFFFCF4, 0xFFFFFF, 0xEFE3D6, 0xFFB45C], Pattern::Plain),
    coat("russet", [0xDB9A74, 0xF8D3B0, 0x8E6660, 0xFFC06A], Pattern::Chick),
    coat("buttercup", [0xFFE39A, 0xFFF6D6, 0xF2C16E, 0xFF9F62], Pattern::Chick),
    coat("lavender", [0xC9C3DE, 0xF2EFFA, 0x9A92BC, 0xFFBC6C], Pattern::Chick),
];

const EGG: Mood = Mood::Trick(0);
const SCRATCH: Mood = Mood::Trick(1);
const STRUT: Mood = Mood::Trick(2);
const CLUCK: Mood = Mood::Trick(3);
const BATHE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Chicken",
    ground: "#f1cf8f",
    grip: Grip::Flap,
    den: Den { kind: Kind::Hay, wide: 0.36 },
    moves: &[
        Move::new(EGG, "Lay an egg", 5.5).heard(Sound::Happy).seen(1.35),
        Move::new(SCRATCH, "Scratch and peck", 4.4).seen(1.2),
        Move::new(STRUT, "Strut", 3.4).seen(1.1),
        Move::new(CLUCK, "Announce something", 2.0).heard(Sound::Call).seen(0.7),
        Move::new(BATHE, "Take a dust bath", 4.0).seen(1.0),
        Move::new(Mood::Play, "Try to fly", 1.8).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Roost", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Do the chicken dance", 3.0).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant % 3 == 2 {
                a.posture.settle = 1.0;
            }
            let p = &mut a.posture;
            let glance = (t * 0.9).floor();
            p.head_roll = 0.30 * (glance * 2.4).sin();
            p.head_yaw = 0.35 * (glance * 1.7).cos();
            p.neck = 0.08 * wave(t, 0.9).max(0.0);
            p.tail_yaw = 0.3 * flick(t, 4.0, 0.0);
            p.look = 0.6;
            a.snap = 2.6;
        }
        Mood::Nap => {
            let p = &mut a.posture;
            p.settle = 1.0;
            p.reach = -0.45;
            p.head_pitch = 0.22;
            p.stretch = 0.93;
            flap(p, 0.10, 0.0);
        }
        EGG => {
            let p = &mut a.posture;
            let nest = hold(t, [0.1, 0.5, 2.0, 2.3]);
            let push = hold(t, [0.7, 1.0, 1.6, 1.9]);
            p.settle = nest;
            p.stretch = 1.0 - 0.05 * wave(t, 6.0) * push;
            p.tail_pitch = -0.2 * push;
            p.prop = ramp(t, 1.8, 2.0) * (1.0 - ramp(t, 5.0, 5.3));
            let up = hold(t, [2.1, 2.4, 5.0, 5.4]);
            p.lift = 0.16 * bump(t, 2.0, 2.5);
            p.feet[2].x = 0.14 * up;
            p.feet[3].x = 0.14 * up;
            p.pitch = 0.12 * up;
            flap(p, 0.8 * bump(t, 2.0, 2.9), 0.6 * wave(t, 5.0));
            p.head_yaw = -1.7 * hold(t, [2.6, 3.0, 4.6, 5.0]);
            p.look = 1.0 - nest.max(up);
            a.eyes = if push > 0.4 {
                Eyes::Asleep
            } else if up > 0.7 {
                Eyes::Happy
            } else {
                Eyes::Open
            };
            a.snap = 2.2;
        }
        SCRATCH => {
            let p = &mut a.posture;
            let scrape = hold(t, [0.1, 0.3, 1.5, 1.7]);
            let beat = wave(t, 1.7);
            p.feet[2] = vec3(-0.10 * beat, 0.0, 0.06 * beat.max(0.0)) * scrape;
            p.feet[3] = vec3(0.10 * beat, 0.0, 0.06 * (-beat).max(0.0)) * scrape;
            p.pitch = 0.12 * scrape;
            let peck = hold(t, [1.8, 2.0, 4.0, 4.2]);
            let dip = (0.5 + 0.5 * wave(t, 1.6)).powi(2) * peck;
            p.pitch += 0.20 * peck + 0.55 * dip;
            p.neck = 0.70 * dip;
            p.head_pitch = 0.20 * scrape + 0.70 * dip;
            p.look = 1.0 - scrape.max(peck);
            p.tail_yaw = 0.3 * wave(t, 1.7) * scrape;
            a.scatter = (scrape > 0.7 && t.rem_euclid(0.3) < 0.04).then_some(Glyph::Dust);
            a.snap = 3.4;
        }
        STRUT => {
            let p = &mut a.posture;
            let go = hold(t, [0.0, 0.2, 2.9, 3.2]);
            let beat = wave(t, 1.2);
            p.feet[2] = vec3(0.05 * beat, 0.0, 0.11 * beat.max(0.0)) * go;
            p.feet[3] = vec3(-0.05 * beat, 0.0, 0.11 * (-beat).max(0.0)) * go;
            p.neck = 0.26 * wave(t, 2.4) * go;
            p.head_pitch = -0.20 * wave(t, 2.4) * go;
            p.pitch = -0.14 * go;
            p.roll = 0.08 * beat * go;
            p.tail_yaw = 0.25 * beat * go;
            p.look = 1.0 - go;
            a.snap = 3.0;
        }
        CLUCK => {
            let p = &mut a.posture;
            let say = wave(t, 2.8).max(0.0) * hold(t, [0.0, 0.1, 1.6, 1.8]);
            p.mouth = say;
            p.head_pitch = -0.30 * say;
            p.neck = -0.16 * say;
            p.stretch = 1.0 + 0.06 * say;
            flap(p, 0.45 * say, 0.3 * say);
            p.tail_pitch = 0.2 * say;
            a.snap = 3.6;
        }
        BATHE => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.5, 3.2, 3.7]);
            p.settle = go;
            p.roll = 0.50 * wave(t, 0.8) * go;
            p.twist = 0.18 * wave(t, 3.2) * go;
            flap(p, 0.55 * go, 0.4 * wave(t, 3.2) * go);
            p.tail_yaw = 0.5 * wave(t, 1.6) * go;
            p.head_roll = -0.25 * wave(t, 0.8) * go;
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.scatter = (go > 0.8 && t.rem_euclid(0.35) < 0.04).then_some(Glyph::Dust);
        }
        Mood::Play => {
            let p = &mut a.posture;
            let effort = hold(t, [0.05, 0.2, 1.3, 1.6]);
            let up = bump(t, 0.25, 0.75) + 0.7 * bump(t, 0.78, 1.35);
            p.lift = 0.24 * up;
            p.tuck = (up * 3.0).min(1.0);
            flap(p, effort, (0.1 + 0.9 * wave(t, 6.0)) * effort);
            p.pitch = -0.20 * up;
            p.feet[2].x = 0.06 * wave(t, 5.0) * up;
            p.feet[3].x = -0.06 * wave(t, 5.0) * up;
            p.mouth = 0.8 * effort;
            a.scatter = (effort > 0.7 && t.rem_euclid(0.4) < 0.04).then_some(Glyph::Dust);
            a.snap = 4.0;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let down = ramp(t, 0.55, 0.90);
            p.den = hold(t, [0.0, 0.40, 1.80, 2.12]);
            p.lift = 0.20 * bump(t, 0.25, 0.65);
            p.yaw = 1.2 * ramp(t, 0.6, 1.1);
            p.settle = down;
            p.twist = 0.22 * wave(t, 5.0) * hold(t, [0.8, 0.9, 1.15, 1.3]);
            flap(p, 0.7 * bump(t, 0.2, 0.75) + 0.3 * bump(t, 0.8, 1.3), 0.5 * wave(t, 6.0));
            p.reach = -0.4 * ramp(t, 1.0, 1.3);
            p.look = 0.0;
            p.tuck = down;
            p.sink = 0.10 * down + (c.tall + 0.75) * ramp(t, 1.22, 1.76);
            a.eyes = if t > 1.05 { Eyes::Asleep } else { Eyes::Open };
            a.scatter = (0.65..1.2).contains(&t).then_some(Glyph::Dust);
            a.snap = 3.0;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.3;
            flap(p, 0.9 * bump(t, 1.1, 1.75), 0.7 * wave(t, 6.0));
        }
        _ => {
            let p = &mut a.posture;
            let beat = wave(t, 1.6);
            let part = (t * 0.8) as u32 % 2;
            if part == 0 {
                flap(p, 0.42 + 0.20 * beat, 0.35 * beat);
                p.head_pitch = 0.20 * beat;
            } else {
                p.twist = 0.32 * beat;
                p.tail_yaw = 0.6 * beat;
                p.lift = -0.03 - 0.03 * beat;
            }
            p.roll = 0.08 * wave(t, 0.8);
            p.look = 0.5;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
