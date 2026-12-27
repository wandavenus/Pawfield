use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.20, 0.0, 0.345),
            waist: vec3(-0.01, 0.0, 0.375),
            neck: vec3(0.170, 0.0, 0.385),
            atlas: vec3(0.215, 0.0, 0.465),
            jaw: vec3(0.27, 0.0, 0.480),
            vertebrae: [7, 13, 6, 4, 6],
        },
        thorax: [vec3(0.090, 0.0, 0.305), vec3(0.190, 0.165, 0.170)],
        belly: [vec3(-0.06, 0.0, 0.295), vec3(0.200, 0.178, 0.172)],
        rump: [vec3(-0.200, 0.0, 0.290), vec3(0.180, 0.170, 0.172)],
        throat: [0.150, 0.135],
        head: [vec3(0.245, 0.0, 0.565), vec3(0.185, 0.192, 0.158)],
        ear: vec3(0.140, 0.120, 0.690),
        tail_from: vec3(-0.370, 0.0, 0.300),
        tail_to: vec3(-0.400, 0.0, 0.295),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.11, 0.092, 0.35),
            vec3(0.150, 0.098, 0.0),
            [0.7, 1.0, 0.90, 0.35],
            0.92,
            70.0,
            25.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.21, 0.095, 0.29),
            vec3(-0.165, 0.108, 0.0),
            [0.0, 1.0, 0.95, 0.60],
            0.82,
            34.0,
            0.0,
            vec3(1.0, 0.1, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.080, 0.062, 0.052, 0.050],
            paw: vec3(0.064, 0.056, 0.040),
            toes: 0.014,
            paint: Paint::Dark,
        },
        hind_flesh: Flesh {
            girth: [0.112, 0.074, 0.052, 0.048],
            paw: vec3(0.068, 0.056, 0.040),
            toes: 0.014,
            paint: Paint::Dark,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.385, 0.0, 0.545), vec3(0.120, 0.142, 0.112), Paint::Accent, 0.08));
    p.push(ball(JAW, vec3(0.375, 0.0, 0.470), vec3(0.090, 0.092, 0.050), Paint::Accent, 0.05));
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.135, 0.125 * s, 0.710), vec3(0.028, 0.042, 0.044), Paint::Dark, 0.015)
    });
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 50.0,
                eye_el: 14.0,
                eye_size: vec2(0.030, 0.034),
                nose_el: 4.0,
                nose_size: vec3(0.018, 0.042, 0.020),
                mouth: Mouth::Whisker,
                mouth_el: -12.0,
                cheek: vec2(48.0, -12.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT],
                lift: 0.065,
                supple: 0.4,
                sway: 0.05,
                max_speed: 2.8,
                max_turn: 3.6,
                thrust: 7.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.95, wag: 0.05, floppy: 0.25 },
            voice_hz: 330.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("river", [0xDDB694, 0xF6DEC4, 0xAE8872, 0xC79E84], Pattern::Countershade),
    coat("honey", [0xF2CC98, 0xFDEBCB, 0xC79A6C, 0xDDB07C], Pattern::Countershade),
    coat("mauve", [0xD9BBC8, 0xF6E6EC, 0xA8849A, 0xC09CAE], Pattern::Countershade),
];

const YUZU: Mood = Mood::Trick(0);
const SOAK: Mood = Mood::Trick(1);
const CHEW: Mood = Mood::Trick(2);
const FLOP: Mood = Mood::Trick(3);
const EARS: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Capybara",
    ground: "#86c9c0",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.42 },
    moves: &[
        Move::new(YUZU, "Wear a yuzu", 6.0).seen(0.9),
        Move::new(SOAK, "Take a hot bath", 7.0).seen(0.8),
        Move::new(CHEW, "Chew", 4.0).seen(0.7),
        Move::new(Mood::Play, "Consider playing", 2.4).seen(1.0),
        Move::new(FLOP, "Flop over", 5.0).seen(1.35),
        Move::new(EARS, "Wiggle its ears", 2.4),
        Move::new(Mood::Nap, "Nod off", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Be at peace", 3.6).heard(Sound::Happy).seen(0.9),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(3) { sit() } else { loaf() };
            let p = &mut a.posture;
            p.look = 0.45;
            p.head_pitch = -0.04;
            p.ear_spread = [0.4 * flick(t, 4.1, 0.0), 0.4 * flick(t, 6.7, 2.0)];
            a.eyes = if wave(t, 0.08) > 0.2 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.92;
            p.head_pitch = 0.10 + 0.06 * wave(t, 0.2);
            p.feet[0] = vec3(0.13, 0.04, 0.0);
            p.feet[1] = vec3(0.13, -0.04, 0.0);
        }
        YUZU => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.prop = hold(t, [0.2, 0.5, 5.6, 5.9]);
            p.look = 0.0;
            p.head_pitch = -0.08 - 0.10 * bump(t, 0.3, 0.9);
            p.head_roll = 0.05 * wave(t, 0.4);
            a.eyes = if t > 1.3 { Eyes::Asleep } else { Eyes::Open };
        }
        SOAK => {
            a.posture = loaf();
            let p = &mut a.posture;
            let deep = hold(t, [0.4, 1.4, 5.8, 6.4]);
            p.den = hold(t, [0.0, 0.7, 6.3, 6.9]);
            p.settle = 1.0 - deep;
            p.tuck = deep;
            p.pitch = -0.18 * deep;
            p.sink = (0.16 + 0.012 * wave(t, 0.5)) * deep;
            p.prop = hold(t, [1.5, 1.8, 6.2, 6.5]);
            p.look = 0.0;
            p.head_pitch = -0.12 * deep;
            a.eyes = if deep > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.scatter = (deep > 0.9 && t.rem_euclid(1.4) < 0.08).then_some(Glyph::Bubble);
        }
        Mood::Play => {
            let p = &mut a.posture;
            p.ear_spread = [0.55 * flick(t, 0.5, 0.0) * f32::from(u8::from(t < 0.9)), 0.0];
            p.head_roll = 0.10 * ramp(t, 0.6, 1.4);
            p.look = 0.5;
            a.eyes = if (0.9..1.8).contains(&t) { Eyes::Asleep } else { Eyes::Open };
        }
        CHEW => {
            let p = &mut a.posture;
            p.head_roll = 0.09 * wave(t, 1.6);
            p.head_yaw = 0.05 * (t * 1.6 * TAU).cos();
            p.head_pitch = 0.10;
            p.look = 0.4;
            p.mouth = 0.35 * wave(t, 1.6).max(0.0);
            p.ear_spread = [0.3 * flick(t, 1.6, 0.0), 0.0];
        }
        EARS => {
            a.posture = loaf();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.2, 1.9, 2.1]);
            p.ear_spread = [0.6 * wave(t, 4.0) * go, -0.6 * wave(t + 0.08, 4.0) * go];
            p.look = 0.4;
            a.snap = 3.0;
        }
        FLOP => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = -1.3 * ramp(t, 0.1, 0.9);
            p.feet[2].x += 0.035 * wave(t, 0.8);
            p.head_roll = 0.35;
            a.eyes = if t > 1.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 0.7;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            p.den = hold(t, [0.0, 0.45, 1.80, 2.12]);
            p.tuck = ramp(t, 0.35, 0.5);
            p.sink = 0.24 * ramp(t, 0.40, 0.95) + (c.tall + 0.75) * ramp(t, 1.25, 1.75);
            p.pitch = -0.12 * ramp(t, 0.4, 0.9);
            p.prop = hold(t, [0.45, 0.65, 2.0, 2.1]);
            p.look = 0.0;
            a.scatter = (t > 1.3 && t < 1.8).then_some(Glyph::Bubble);
            a.eyes = if t > 0.7 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.6;
        }
        Mood::Emerge => {
            let p = &mut a.posture;
            let out = ramp(t, 1.05, 1.60);
            p.den = hold(t, [0.0, 0.25, 1.62, 1.94]);
            p.tuck = 1.0 - ramp(t, 1.45, 1.65);
            p.sink = 0.24 + (c.tall + 0.51) * (1.0 - ramp(t, 0.15, 0.65)) - 0.24 * out;
            p.prop = 1.0 - ramp(t, 1.5, 1.8);
            p.look = ramp(t, 1.2, 1.6);
            a.eyes = if t < 1.1 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.6;
        }
        _ => {
            a.posture = sit();
            let p = &mut a.posture;
            p.pitch = -0.45;
            p.head_pitch = -0.22;
            p.head_roll = 0.08 * wave(t, 0.5);
            p.look = 0.0;
            a.eyes = Eyes::Happy;
        }
    }
}
