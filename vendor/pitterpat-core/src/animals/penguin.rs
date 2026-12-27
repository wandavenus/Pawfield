use super::duck::{WADDLER, wings};
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.010, 0.070, 0.195),
        vec3(0.020, 0.088, 0.0),
        [0.0, 0.75, 1.10, 0.33],
        0.62,
        20.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.070, 0.050, 0.036, 0.032],
        paw: vec3(0.074, 0.062, 0.026),
        toes: 0.018,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.040, 0.0, 0.215),
            waist: vec3(-0.030, 0.0, 0.300),
            neck: vec3(-0.005, 0.0, 0.440),
            atlas: vec3(0.010, 0.0, 0.510),
            jaw: vec3(0.12, 0.0, 0.575),
            vertebrae: [13, 9, 1, 13, 8],
        },
        thorax: [vec3(0.005, 0.0, 0.355), vec3(0.150, 0.165, 0.160)],
        belly: [vec3(0.005, 0.0, 0.270), vec3(0.170, 0.185, 0.165)],
        rump: [vec3(-0.015, 0.0, 0.200), vec3(0.160, 0.170, 0.135)],
        throat: [0.130, 0.135],
        head: [vec3(0.040, 0.0, 0.640), vec3(0.200, 0.215, 0.185)],
        ear: vec3(0.02, 0.0, 0.80),
        tail_from: vec3(-0.150, 0.0, 0.155),
        tail_to: vec3(-0.245, 0.0, 0.095),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.0, 0.140, 0.415),
            bones: [0.090, 0.095, 0.075],
            folded: [vec3(-0.05, 1.15, -1.0), vec3(-0.05, 0.30, -1.0), vec3(-0.10, 0.02, -1.0)],
        }),
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.210, 0.0, 0.600), vec3(0.295, 0.0, 0.584)],
        [0.036, 0.016],
        Paint::Accent,
        0.012,
    ));
    p.push(cone(
        JAW,
        [vec3(0.205, 0.0, 0.578), vec3(0.268, 0.0, 0.568)],
        [0.028, 0.012],
        Paint::Accent,
        0.010,
    ));
    cheeks(&mut p, vec3(0.065, 0.115, 0.585), vec3(0.110, 0.105, 0.100), Paint::Fur);
    p.push(cone(
        TAIL,
        [vec3(-0.130, 0.0, 0.170), vec3(-0.235, 0.0, 0.100)],
        [0.055, 0.020],
        Paint::Fur,
        0.04,
    ));
    wings(&f, [0.046, 0.056, 0.050, 0.030], 0.45, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 36.0,
                eye_el: 0.0,
                eye_size: vec2(0.030, 0.037),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Beak,
                mouth_el: -16.0,
                cheek: vec2(52.0, -18.0),
            },
            coats: COATS,
            gait: GaitStyle { max_speed: 1.9, sway: 0.24, thrust: 7.0, ..WADDLER },
            temperament: Temperament { sleepy: 0.5, wag: 0.4, floppy: 0.0 },
            voice_hz: 540.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("chick", [0xB9C2D6, 0xFFFFFF, 0x767E9C, 0xF9C27C], Pattern::Mask),
    coat("adelie", [0x6C7596, 0xFFFFFF, 0x525A7C, 0xFBB07E], Pattern::Mask),
    coat("fairy", [0x9CC2EA, 0xFCFEFF, 0x72A0D2, 0xFBCABC], Pattern::Mask),
];

const PEBBLE: Mood = Mood::Trick(0);
const BOW: Mood = Mood::Trick(1);
const SHOUT: Mood = Mood::Trick(2);
const FLAP: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Penguin",
    ground: "#f7c566",
    grip: Grip::Flap,
    den: Den { kind: Kind::Ice, wide: 0.32 },
    moves: &[
        Move::new(Mood::Play, "Belly slide", 2.0).heard(Sound::Play).seen(1.0),
        Move::new(PEBBLE, "Bring you a pebble", 4.0).heard(Sound::Greet).seen(0.7),
        Move::new(BOW, "Bow politely", 2.6).seen(0.9),
        Move::new(SHOUT, "Shout at the sky", 2.8).heard(Sound::Call).seen(0.8),
        Move::new(FLAP, "Flap", 2.4).seen(0.3),
        Move::new(Mood::Nap, "Doze standing up", f32::INFINITY).seen(0.5),
        Move::new(Mood::Happy, "Do a little dance", 3.0).heard(Sound::Happy).seen(0.2),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            let p = &mut a.posture;
            flap(p, 0.22 + 0.05 * wave(t, 0.5), 0.0);
            p.roll = 0.045 * wave(t, 0.35);
            p.head_roll = 0.2 * sometimes(t, 0.12, 0.5);
        }
        Mood::Nap => {
            let p = &mut a.posture;
            p.roll = 0.09 * wave(t, 0.22);
            p.head_pitch = 0.34 + 0.12 * wave(t, 0.22).max(0.0);
            p.stretch = 0.94;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let flat = hold(t, [0.12, 0.38, 1.50, 1.88]);
            p.pitch = 1.36 * flat;
            p.settle = flat;
            p.tuck = flat;
            p.lift = 0.20 * bump(t, 0.05, 0.4);
            p.head_pitch = 0.10 * flat;
            p.look = 1.0 - flat;
            flap(p, 0.75 * flat, -0.2 * flat + 0.12 * wave(t, 3.0) * flat);
            p.feet[2] = vec3(-0.05, 0.0, 0.0) * flat;
            p.feet[3] = vec3(-0.05, 0.0, 0.0) * flat;
            a.eyes = if flat > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.drift = 3.4 * ramp(t, 0.25, 0.4) * (1.0 - ramp(t, 0.6, 1.5));
            a.snap = 2.6;
        }
        PEBBLE => {
            let p = &mut a.posture;
            let bow = bump(t, 0.1, 1.1) + hold(t, [2.2, 2.6, 3.0, 3.4]);
            p.pitch = 0.55 * bow;
            p.head_pitch = 0.60 * bow;
            p.prop = hold(t, [0.55, 0.65, 2.9, 3.1]);
            p.look = 1.0 - bow.min(1.0);
            flap(p, 0.30 + 0.35 * hold(t, [1.1, 1.3, 1.9, 2.1]), 0.0);
            p.roll = 0.10 * wave(t, 1.4) * hold(t, [1.1, 1.3, 1.9, 2.1]);
            a.eyes = if t > 3.2 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.6;
        }
        BOW => {
            let p = &mut a.posture;
            let bow = hold(t, [0.2, 0.7, 1.5, 2.1]);
            p.pitch = 0.62 * bow;
            p.head_pitch = 0.75 * bow;
            flap(p, 0.55 * bow, -0.3 * bow);
            p.look = 1.0 - bow;
            a.eyes = if bow > 0.6 { Eyes::Asleep } else { Eyes::Open };
        }
        SHOUT => {
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.5, 2.0, 2.5]);
            p.pitch = -0.16 * up;
            p.head_pitch = -0.95 * up;
            p.neck = -0.25 * up;
            p.stretch = 1.0 + (0.06 + 0.015 * wave(t, 7.0)) * up;
            p.mouth = (0.8 + 0.2 * wave(t, 7.0)) * up;
            flap(p, 0.85 * up, -0.10 * up);
            p.look = 1.0 - up;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.8;
        }
        FLAP => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.3, 1.8, 2.2]);
            flap(p, 0.8 * go, 0.65 * wave(t, 4.0) * go);
            p.head_pitch = -0.2 * go;
            p.lift = 0.03 * wave(t, 4.0).max(0.0) * go;
            p.mouth = 0.6 * go;
            a.snap = 3.0;
        }
        Mood::Hide => {
            plunge(c, a, 0.34);
            let p = &mut a.posture;
            flap(p, 0.8 * bump(t, 0.55, 1.2), 0.9 * bump(t, 0.55, 1.0));
            p.pitch = 0.10 * hold(t, [0.2, 0.4, 0.55, 0.6]) + 2.1 * ramp(t, 0.62, 1.12);
        }
        Mood::Emerge => {
            let p = &mut a.posture;
            let shoot = ramp(t, 0.55, 0.85);
            p.den = hold(t, [0.0, 0.25, 1.35, 1.75]);
            p.sink = (c.tall + 0.75) * (1.0 - shoot);
            p.lift = 0.62 * bump(t, 0.60, 1.25);
            p.tuck = 1.0 - ramp(t, 1.10, 1.25);
            p.look = ramp(t, 1.2, 1.5);
            flap(p, 0.8 * bump(t, 0.6, 1.6), 0.7 * wave(t, 5.0));
            p.roll = 0.10 * wave(t, 3.0) * hold(t, [1.25, 1.3, 1.5, 1.8]);
            a.scatter = (0.55..0.85).contains(&t).then_some(Glyph::Bubble);
            a.snap = 3.6;
        }
        _ => {
            let p = &mut a.posture;
            let beat = wave(t, 1.3);
            flap(p, 0.75, 0.25 * wave(t, 2.6));
            p.roll = 0.20 * beat;
            p.head_roll = -0.15 * beat;
            p.feet[2].z = 0.05 * beat.max(0.0);
            p.feet[3].z = 0.05 * (-beat).max(0.0);
            p.lift = 0.03 * wave(t, 2.6).abs();
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
    }
}
