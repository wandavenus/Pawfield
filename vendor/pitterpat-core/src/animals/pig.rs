use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.19, 0.0, 0.315),
            waist: vec3(-0.01, 0.0, 0.325),
            neck: vec3(0.160, 0.0, 0.330),
            atlas: vec3(0.200, 0.0, 0.392),
            jaw: vec3(0.275, 0.0, 0.405),
            vertebrae: [7, 14, 6, 4, 20],
        },
        thorax: [vec3(0.085, 0.0, 0.285), vec3(0.180, 0.166, 0.164)],
        belly: [vec3(-0.05, 0.0, 0.275), vec3(0.200, 0.186, 0.168)],
        rump: [vec3(-0.185, 0.0, 0.286), vec3(0.168, 0.166, 0.160)],
        throat: [0.152, 0.146],
        head: [vec3(0.225, 0.0, 0.482), vec3(0.188, 0.205, 0.178)],
        ear: vec3(0.210, 0.115, 0.625),
        tail_from: vec3(-0.340, 0.0, 0.345),
        tail_to: vec3(-0.420, 0.0, 0.365),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.11, 0.088, 0.30),
            vec3(0.145, 0.094, 0.0),
            [0.7, 1.0, 0.90, 0.36],
            0.92,
            78.0,
            25.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.190, 0.090, 0.268),
            vec3(-0.178, 0.100, 0.0),
            [0.0, 1.0, 0.95, 0.60],
            0.83,
            66.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.080, 0.060, 0.048, 0.046],
            paw: vec3(0.054, 0.051, 0.038),
            toes: 0.008,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.104, 0.068, 0.048, 0.046],
            paw: vec3(0.054, 0.051, 0.038),
            toes: 0.008,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(HEAD, [vec3(0.340, 0.0, 0.455), vec3(0.430, 0.0, 0.450)], [0.092, 0.076], Paint::Fur, 0.04));
    p.push(ball(HEAD, vec3(0.484, 0.0, 0.452), vec3(0.036, 0.086, 0.070), Paint::Accent, 0.012));
    p.push(ball(JAW, vec3(0.350, 0.0, 0.398), vec3(0.082, 0.076, 0.046), Paint::Fur, 0.03));
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        let ends = [vec3(0.215, 0.118 * s, 0.628), vec3(0.290, 0.172 * s, 0.712)];
        fin(bone, ends, [0.066, 0.022], vec3(1.0, 0.35 * s, -0.55), 0.5, Paint::Fur, 0.035)
    });
    curl(&mut p);
    hooves(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 40.0,
                eye_el: 12.0,
                eye_size: vec2(0.028, 0.034),
                nose_el: -6.5,
                nose_size: vec3(0.0, 0.030, 0.020),
                mouth: Mouth::Whisker,
                mouth_el: -26.0,
                cheek: vec2(54.0, -8.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.065,
                supple: 0.4,
                sway: 0.06,
                max_speed: 3.0,
                max_turn: 4.2,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.7, wag: 0.55, floppy: 0.55 },
            voice_hz: 210.0,
        },
    )
}

fn curl(parts: &mut Vec<Part>) {
    let at = |i: usize| {
        let k = i as f32 / 9.0;
        let (s, c) = (k * 1.35 * TAU - 0.5 * PI).sin_cos();
        vec3(-0.345 - 0.085 * k + 0.052 * c, 0.050 * k - 0.025, 0.405 + 0.052 * s)
    };
    for i in 0..9 {
        let r = [0.026 - 0.0008 * i as f32, 0.0252 - 0.0008 * i as f32];
        parts.push(cone(TAIL, [at(i), at(i + 1)], r, Paint::Accent, 0.006));
    }
}

const COATS: &[Coat] = &[
    coat("piglet", [0xFFC7CC, 0xFFE4E4, 0xD98F9E, 0xFFA9B5], Pattern::Countershade),
    coat("spotty", [0xFFD3D0, 0xFFEAE6, 0x8D7585, 0xFFB0B8], Pattern::Holstein),
    coat("saddleback", [0x8A7A90, 0xFFD6D6, 0x685A70, 0xFFB4BE], Pattern::Belt),
    coat("ginger", [0xEBAA7E, 0xFBD3B0, 0xA86E58, 0xF7B9A4], Pattern::Countershade),
];

const WALLOW: Mood = Mood::Trick(0);
const TRUFFLE: Mood = Mood::Trick(1);
const TAIL_SPIN: Mood = Mood::Trick(2);
const FLOP: Mood = Mood::Trick(3);
const OINK: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Pig",
    ground: "#f2b8c0",
    grip: Grip::Belly,
    den: Den { kind: Kind::Mud, wide: 0.42 },
    moves: &[
        Move::new(WALLOW, "Wallow in mud", 6.0).heard(Sound::Happy).seen(0.9),
        Move::new(TRUFFLE, "Find a truffle", 5.5).seen(0.9),
        Move::new(TAIL_SPIN, "Wiggle its curly tail", 2.6).seen(1.75),
        Move::new(OINK, "Oink", 1.6).heard(Sound::Call).seen(0.6),
        Move::new(FLOP, "Ask for a belly rub", 5.0).seen(1.35),
        Move::new(Mood::Play, "Run in a circle", 2.0).heard(Sound::Play).seen(1.1),
        Move::new(Mood::Nap, "Snore", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Dance on its trotters", 2.8).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(3) {
                a.posture = sit();
            }
            let p = &mut a.posture;
            p.head_pitch += 0.05 * wave(t, 3.0) * sometimes(t, 0.23, 0.1);
            p.head_roll = 0.14 * sometimes(t, 0.12, 0.5);
            p.tail_yaw = 0.6 * wave(t, 3.0) * sometimes(t, 0.31, 0.3);
            p.ear_pitch = [0.35 * flick(t, 4.1, 0.0), 0.35 * flick(t, 5.3, 1.5)];
        }
        Mood::Nap => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = -1.25;
            p.head_roll = 0.40;
            p.mouth = 0.22 * wave(t, 0.27).max(0.0);
            p.feet[0].x += 0.03 * flick(t, 5.0, 1.0);
            p.ear_pitch = [0.3 * flick(t, 6.0, 0.0), 0.0];
        }
        WALLOW => {
            let p = &mut a.posture;
            let deep = hold(t, [0.4, 1.0, 5.0, 5.5]);
            p.den = hold(t, [0.0, 0.6, 5.3, 5.9]);
            p.settle = 0.6 * deep;
            p.tuck = deep;
            p.sink = (0.10 + 0.012 * wave(t, 1.0)) * deep;
            p.roll = 0.55 * wave(t, 0.7) * hold(t, [1.0, 1.4, 4.4, 5.0]);
            p.head_pitch = -0.20 * deep;
            p.look = 1.0 - deep;
            p.tail_yaw = 0.6 * wave(t, 3.0) * deep;
            p.mouth = 0.4 * deep;
            a.eyes = if deep > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.scatter = (deep > 0.9 && t.rem_euclid(0.8) < 0.05).then_some(Glyph::Dust);
        }
        TRUFFLE => {
            let p = &mut a.posture;
            let down = hold(t, [0.1, 0.5, 2.2, 2.6]);
            p.pitch = 0.22 * down;
            p.neck = 0.30 * down;
            p.head_pitch = (0.36 + 0.10 * wave(t, 3.2)) * down;
            p.head_yaw = 0.30 * wave(t, 0.8) * down;
            p.look = 1.0 - down;
            p.prop = ramp(t, 2.1, 2.3) * (1.0 - ramp(t, 5.0, 5.2));
            let proud = hold(t, [2.6, 2.9, 4.7, 5.1]);
            p.head_pitch -= 0.20 * proud;
            p.lift = 0.05 * wave(t, 2.4).max(0.0) * proud;
            p.tail_yaw = 0.8 * wave(t, 4.0) * proud.max(down * 0.5);
            a.eyes = if proud > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.scatter = (down > 0.8 && t.rem_euclid(0.4) < 0.04).then_some(Glyph::Dust);
            a.snap = 1.8;
        }
        TAIL_SPIN => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.3, 2.0, 2.4]);
            p.tail_yaw = 0.9 * wave(t, 4.0) * go;
            p.tail_pitch = 0.4 * wave(t + 0.0625, 4.0) * go;
            p.twist = 0.16 * wave(t, 4.0) * go;
            p.bend_yaw = 0.14 * wave(t, 2.0) * go;
            p.head_yaw = -1.1 * go;
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        OINK => {
            let p = &mut a.posture;
            let say = wave(t, 2.6).max(0.0) * hold(t, [0.0, 0.1, 1.2, 1.4]);
            p.head_pitch = -0.24 * say;
            p.mouth = 0.8 * say;
            p.lift = 0.03 * say;
            p.ear_pitch = [-0.4 * say; 2];
            a.snap = 3.0;
        }
        FLOP => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = -1.9 * ramp(t, 0.1, 0.8);
            p.head_roll = 0.45;
            p.mouth = 0.4;
            p.tail_yaw = 0.6 * wave(t, 3.0);
            p.feet[2].x += 0.06 * wave(t, 2.6) * ramp(t, 1.2, 1.6);
            a.eyes = if t > 1.0 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            let p = &mut a.posture;
            let round = ramp(t, 0.15, 1.65);
            let go = hold(t, [0.0, 0.2, 1.6, 1.9]);
            p.yaw = TAU * round;
            p.bend_yaw = 0.40 * go;
            p.roll = 0.10 * go;
            p.lift = 0.05 * wave(t, 3.4).abs() * go;
            for (i, f) in p.feet.iter_mut().enumerate() {
                let turn = if i == 0 || i == 3 { 0.0 } else { 0.147 };
                f.z = 0.09 * wave(t + turn, 3.4).max(0.0) * go;
            }
            p.look = 1.0 - go;
            p.mouth = 0.6 * go;
            p.ear_pitch = [-0.4 * go; 2];
            a.snap = 2.8;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let down = ramp(t, 0.45, 0.80);
            p.den = hold(t, [0.0, 0.45, 1.80, 2.12]);
            p.lift = 0.14 * bump(t, 0.30, 0.65);
            p.settle = down;
            p.tuck = ramp(t, 0.35, 0.5);
            p.roll = 0.28 * wave(t, 2.4) * hold(t, [0.6, 0.8, 1.2, 1.4]);
            p.head_pitch = -0.30 * down;
            p.look = 1.0 - down;
            p.sink = 0.12 * down + (c.tall + 0.75) * ramp(t, 1.15, 1.75);
            a.scatter = ((0.55..0.75).contains(&t) || (1.3..1.6).contains(&t)).then_some(Glyph::Bubble);
            a.eyes = if t > 0.7 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.5;
            p.twist = 0.30 * wave(t, 6.0) * bump(t, 1.45, 1.95);
        }
        _ => {
            let p = &mut a.posture;
            let beat = wave(t, 1.8);
            p.roll = 0.10 * beat;
            p.lift = 0.03 * wave(t, 3.6).abs();
            p.feet[0].z = 0.09 * beat.max(0.0);
            p.feet[3].z = 0.09 * beat.max(0.0);
            p.feet[1].z = 0.09 * (-beat).max(0.0);
            p.feet[2].z = 0.09 * (-beat).max(0.0);
            p.head_roll = -0.16 * beat;
            p.head_pitch = -0.14;
            p.tail_yaw = 0.8 * wave(t, 3.6);
            p.mouth = 0.5;
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
