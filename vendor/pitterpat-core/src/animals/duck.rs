use super::*;
use glam::{vec2, vec3};

pub const WADDLER: GaitStyle = GaitStyle {
    strides: &[WADDLE],
    lift: 0.06,
    sway: 0.18,
    flutter: 0.3,
    max_speed: 2.3,
    max_turn: 4.2,
    thrust: 8.0,
    ..GaitStyle::PLAIN
};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.015, 0.078, 0.215),
        vec3(0.030, 0.088, 0.0),
        [0.0, 0.45, 0.80, 0.42],
        0.86,
        62.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.066, 0.040, 0.027, 0.025],
        paw: vec3(0.070, 0.062, 0.022),
        toes: 0.024,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.125, 0.0, 0.290),
            waist: vec3(-0.020, 0.0, 0.290),
            neck: vec3(0.100, 0.0, 0.340),
            atlas: vec3(0.115, 0.0, 0.490),
            jaw: vec3(0.20, 0.0, 0.545),
            vertebrae: [14, 9, 1, 14, 6],
        },
        thorax: [vec3(0.055, 0.0, 0.265), vec3(0.155, 0.145, 0.140)],
        belly: [vec3(-0.05, 0.0, 0.255), vec3(0.165, 0.150, 0.135)],
        rump: [vec3(-0.150, 0.0, 0.270), vec3(0.130, 0.120, 0.110)],
        throat: [0.105, 0.100],
        head: [vec3(0.145, 0.0, 0.610), vec3(0.200, 0.205, 0.190)],
        ear: vec3(0.10, 0.0, 0.785),
        tail_from: vec3(-0.250, 0.0, 0.305),
        tail_to: vec3(-0.345, 0.0, 0.385),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.055, 0.115, 0.310),
            bones: [0.120, 0.130, 0.150],
            folded: [vec3(-0.8, 0.62, -0.35), vec3(0.75, 0.10, -0.25), vec3(-1.0, 0.0, 0.06)],
        }),
    };
    let mut p = f.body();
    p.push(fin(
        HEAD,
        [vec3(0.310, 0.0, 0.578), vec3(0.420, 0.0, 0.566)],
        [0.062, 0.066],
        Vec3::Z,
        0.42,
        Paint::Accent,
        0.012,
    ));
    p.push(fin(
        JAW,
        [vec3(0.300, 0.0, 0.545), vec3(0.395, 0.0, 0.540)],
        [0.050, 0.052],
        Vec3::Z,
        0.34,
        Paint::Accent,
        0.010,
    ));
    cheeks(&mut p, vec3(0.175, 0.105, 0.560), vec3(0.105, 0.095, 0.095), Paint::Fur);
    p.push(cone(
        TAIL,
        [vec3(-0.215, 0.0, 0.290), vec3(-0.325, 0.0, 0.375)],
        [0.085, 0.026],
        Paint::Fur,
        0.05,
    ));
    p.push(cone(EAR_L, [vec3(0.120, 0.0, 0.790), vec3(0.060, 0.0, 0.850)], [0.034, 0.022], Paint::Fur, 0.04));
    wings(&f, [0.060, 0.072, 0.066, 0.030], 0.42, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 40.0,
                eye_el: 4.0,
                eye_size: vec2(0.030, 0.037),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Beak,
                mouth_el: -14.0,
                cheek: vec2(56.0, -14.0),
            },
            coats: COATS,
            gait: WADDLER,
            temperament: Temperament { sleepy: 0.5, wag: 0.7, floppy: 0.8 },
            voice_hz: 480.0,
        },
    )
}

pub fn wings(f: &Frame, r: [f32; 4], flat: f32, paint: Paint, parts: &mut Vec<Part>) {
    let Some(wing) = &f.wing else { return };
    let (at, _) = wing.bend(1.0, 0.0);
    for i in 0..3 {
        both(parts, [limb(0, UPPER + i), limb(1, UPPER + i)], |b, s| {
            let ends = [mirror(at[i], s), mirror(at[i + 1], s)];
            fin(b, ends, [r[i], r[i + 1]], Vec3::Z, flat, paint, 0.02)
        });
    }
}

const COATS: &[Coat] = &[
    coat("duckling", [0xFFEA9E, 0xFFF9DA, 0xF9D472, 0xFAB27C], Pattern::Chick),
    coat("pond", [0xFEFDFA, 0xFFFFFF, 0xE6E6F0, 0xFBBE7C], Pattern::Plain),
    coat("mallard", [0xD9CBBE, 0xF3EBE2, 0xAE9C90, 0xF8CB7E], Pattern::Points),
];

const WAGGLE: Mood = Mood::Trick(0);
const DABBLE: Mood = Mood::Trick(1);
const PREEN: Mood = Mood::Trick(2);
const QUACK: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Duck",
    ground: "#79bdea",
    grip: Grip::Flap,
    den: Den { kind: Kind::Pond, wide: 0.36 },
    moves: &[
        Move::new(WAGGLE, "Waggle its tail", 2.4).heard(Sound::Call).seen(1.9),
        Move::new(DABBLE, "Dabble upside down", 4.0).seen(1.2),
        Move::new(Mood::Play, "Flap into the air", 1.5).heard(Sound::Play).seen(0.6),
        Move::new(PREEN, "Shake and preen", 3.4).seen(0.7),
        Move::new(QUACK, "Quack a lot", 2.0).heard(Sound::Call).seen(0.8),
        Move::new(Mood::Nap, "Tuck its head in", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Dance", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let nest = Posture { settle: 1.0, ..Posture::STAND };
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(2) {
                a.posture = nest;
            }
            let p = &mut a.posture;
            p.head_roll = 0.24 * sometimes(t, 0.14, 0.4);
            p.tail_yaw = 0.5 * flick(t, 4.4, 0.0);
            p.twist = 0.10 * flick(t, 4.4, 0.0);
        }
        Mood::Nap => {
            a.posture = nest;
            let p = &mut a.posture;
            p.head_yaw = -2.35;
            p.head_pitch = 0.42;
            p.stretch = 0.95;
        }
        WAGGLE => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.3, 1.8, 2.2]);
            p.pitch = 0.20 * go;
            p.tail_yaw = 0.75 * wave(t, 5.5) * go;
            p.twist = 0.20 * wave(t, 5.5) * go;
            p.head_pitch = -0.12 * go;
            p.head_yaw = -1.45 * go;
            p.look = 1.0 - go;
            p.tail_pitch = 0.25 * go;
            p.mouth = 0.5 * go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.2;
        }
        DABBLE => {
            let p = &mut a.posture;
            let down = hold(t, [0.5, 0.9, 3.0, 3.4]);
            p.den = hold(t, [0.0, 0.5, 3.4, 3.9]);
            p.pitch = 2.0 * down;
            p.head_pitch = 2.4 * down;
            p.neck = 0.4 * down;
            p.tuck = hold(t, [0.45, 0.6, 3.2, 3.45]);
            p.sink = 0.34 * down;
            p.lift = 0.10 * bump(t, 0.45, 0.95);
            p.look = 1.0 - down;
            p.tail_yaw = 0.7 * wave(t, 4.0) * down;
            for (i, f) in p.feet[2..].iter_mut().enumerate() {
                f.x = 0.05 * wave(t + i as f32 * 0.17, 3.0) * down;
            }
            a.scatter = (down > 0.8 && t.rem_euclid(0.6) < 0.05).then_some(Glyph::Bubble);
            a.snap = 2.2;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let fly = bump(t, 0.12, 1.30);
            let open = (fly * 3.0).min(1.0);
            p.lift = 0.38 * fly;
            p.tuck = (fly * 5.0).min(1.0);
            flap(p, open, (0.15 + 0.80 * wave(t, 5.5)) * open);
            p.pitch = -0.25 * fly;
            p.mouth = 1.0;
            for f in &mut p.feet[2..] {
                f.x = 0.04 * wave(t, 5.0) * fly;
            }
            a.snap = 4.0;
        }
        PREEN => {
            let p = &mut a.posture;
            let shake = bump(t, 0.2, 1.3);
            p.twist = 0.40 * wave(t, 5.5) * shake;
            flap(p, 0.45 * shake, 0.2 * wave(t, 5.5) * shake);
            p.tail_yaw = 0.6 * wave(t, 5.5) * shake;
            let preen = hold(t, [1.5, 1.9, 2.9, 3.3]);
            p.head_yaw = -1.5 * preen;
            p.head_pitch = (0.45 + 0.1 * wave(t, 3.6)) * preen;
            p.spread[1] = 0.35 * preen;
            p.look = 1.0 - preen.max(shake);
            a.snap = 2.8;
        }
        QUACK => {
            let p = &mut a.posture;
            let say = wave(t, 2.2).max(0.0) * hold(t, [0.0, 0.1, 1.6, 1.8]);
            p.mouth = say;
            p.head_pitch = -0.22 * say;
            p.neck = -0.20 * say;
            p.stretch = 1.0 + 0.05 * say;
            flap(p, 0.35 * say, 0.0);
            a.snap = 3.4;
        }
        Mood::Hide => {
            plunge(c, a, 0.30);
            let p = &mut a.posture;
            let stuck = hold(t, [0.95, 1.05, 1.35, 1.45]);
            p.sink = 0.34 * ramp(t, 0.92, 1.08) + (c.tall + 0.45) * ramp(t, 1.36, 1.62);
            p.pitch = -0.3 * bump(t, 0.6, 0.85) + 1.45 * ramp(t, 0.75, 1.05);
            p.tail_yaw = 0.8 * wave(t, 6.0) * stuck;
            flap(p, 0.7 * bump(t, 0.6, 1.1), 0.6 * wave(t, 6.0));
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.3;
            let shake = bump(t, 1.45, 2.0);
            p.twist = 0.35 * wave(t, 6.0) * shake;
            flap(p, 0.8 * bump(t, 1.1, 1.7), 0.6 * wave(t, 6.0));
        }
        _ => {
            let p = &mut a.posture;
            let beat = wave(t, 1.1);
            p.stretch = 1.0 + 0.06 * wave(t, 2.2);
            p.roll = 0.17 * beat;
            p.head_roll = -0.2 * beat;
            p.tail_yaw = 0.5 * wave(t, 2.2);
            p.feet[2].z = 0.06 * (-beat).max(0.0);
            p.feet[3].z = 0.06 * beat.max(0.0);
            flap(p, 0.45 + 0.25 * wave(t, 2.2), 0.3);
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
    }
}
