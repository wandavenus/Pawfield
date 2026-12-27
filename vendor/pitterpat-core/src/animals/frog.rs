use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.13, 0.0, 0.195),
            waist: vec3(-0.01, 0.0, 0.250),
            neck: vec3(0.085, 0.0, 0.300),
            atlas: vec3(0.105, 0.0, 0.325),
            jaw: vec3(0.10, 0.0, 0.330),
            vertebrae: [1, 6, 2, 1, 1],
        },
        thorax: [vec3(0.060, 0.0, 0.225), vec3(0.150, 0.165, 0.145)],
        belly: [vec3(-0.03, 0.0, 0.200), vec3(0.165, 0.178, 0.145)],
        rump: [vec3(-0.120, 0.0, 0.175), vec3(0.135, 0.145, 0.120)],
        throat: [0.150, 0.150],
        head: [vec3(0.135, 0.0, 0.395), vec3(0.205, 0.240, 0.135)],
        ear: vec3(0.10, 0.15, 0.47),
        tail_from: vec3(-0.225, 0.0, 0.175),
        tail_to: vec3(-0.245, 0.0, 0.170),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.085, 0.110, 0.230),
            vec3(0.185, 0.135, 0.0),
            [0.0, 0.55, 0.40, 0.25],
            0.88,
            40.0,
            0.0,
            vec3(-0.5, 1.0, 0.1),
        ),
        hind: Limb::new(
            vec3(-0.140, 0.075, 0.160),
            vec3(0.020, 0.225, 0.0),
            [0.0, 1.0, 1.05, 0.90],
            0.42,
            9.0,
            0.0,
            vec3(0.8, 0.9, 0.55),
        ),
        fore_flesh: Flesh {
            girth: [0.050, 0.044, 0.038, 0.036],
            paw: vec3(0.056, 0.060, 0.026),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.088, 0.062, 0.040, 0.034],
            paw: vec3(0.072, 0.066, 0.026),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(JAW, vec3(0.145, 0.0, 0.335), vec3(0.175, 0.205, 0.085), Paint::Light, 0.045));
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.145, 0.150 * s, 0.510), vec3(0.082, 0.082, 0.082), Paint::Fur, 0.03)
    });
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 61.0,
                eye_el: 29.0,
                eye_size: vec2(0.032, 0.037),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Smile,
                mouth_el: -9.0,
                cheek: vec2(52.0, -4.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[LEAP],
                lift: 0.10,
                max_speed: 3.2,
                max_turn: 4.4,
                thrust: 11.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.0, floppy: 0.0 },
            voice_hz: 210.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("lily", [0xB4DE94, 0xFBFBDC, 0x86BE6C, 0xFBFBDC], Pattern::Countershade),
    coat("dart", [0x8DB8F2, 0xD9EAFE, 0x5A72B4, 0xF9DE8C], Pattern::Spots),
    coat("peach", [0xFCC7A6, 0xFFF4E6, 0xEE9F7E, 0xFFF4E6], Pattern::Countershade),
    coat("mint", [0xBDEBD6, 0xF4FFF8, 0x8ACDB2, 0xF4FFF8], Pattern::Spots),
];

const CROAK: Mood = Mood::Trick(0);
const FOOT: Mood = Mood::Trick(1);
const GULP: Mood = Mood::Trick(2);
const STRETCH: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Frog",
    ground: "#f5b9a6",
    grip: Grip::Cling,
    den: Den { kind: Kind::Pond, wide: 0.32 },
    moves: &[
        Move::new(CROAK, "Puff up and croak", 3.2).heard(Sound::Call).seen(0.35),
        Move::new(Mood::Play, "Flick its tongue", 0.9).heard(Sound::Play).seen(1.1),
        Move::new(FOOT, "Wave a foot", 2.8).seen(0.15),
        Move::new(GULP, "Gulp with its eyes", 2.0).seen(0.3),
        Move::new(STRETCH, "Stretch a long leg", 2.8).seen(1.2),
        Move::new(Mood::Nap, "Go flat", f32::INFINITY).seen(0.8),
        Move::new(Mood::Happy, "Hop on the spot", 2.8).heard(Sound::Happy).seen(0.8),
    ],
    perform,
};

fn squat() -> Posture {
    Posture { settle: 1.0, pitch: -0.10, flat: [0.0, 1.0], ..Posture::STAND }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = squat();
            a.posture.throat = 0.20 + 0.14 * wave(t, 1.8);
        }
        CROAK => {
            a.posture = squat();
            let p = &mut a.posture;
            let puff =
                [0.25, 1.15, 2.05].map(|s| hold(t, [s, s + 0.22, s + 0.52, s + 0.80])).iter().sum::<f32>();
            p.throat = 0.12 + (1.0 + 0.05 * wave(t, 11.0)) * puff;
            p.stretch = 1.0 + 0.05 * puff;
            p.pitch = -0.10 - 0.16 * puff;
            p.head_pitch = -0.16 * puff;
            p.look = 0.3;
            a.eyes = if puff > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        Mood::Nap => {
            a.posture = squat();
            let p = &mut a.posture;
            p.pitch = 0.0;
            p.stretch = 0.76;
            p.head_pitch = 0.05;
            p.feet = [
                vec3(0.02, 0.06, 0.0),
                vec3(0.02, -0.06, 0.0),
                vec3(-0.06, 0.05, 0.0),
                vec3(-0.06, -0.05, 0.0),
            ];
        }
        Mood::Play => {
            a.posture = squat();
            let p = &mut a.posture;
            let zap = bump(t, 0.16, 0.50);
            p.tongue = zap;
            p.mouth = hold(t, [0.05, 0.14, 0.52, 0.62]);
            p.pitch = -0.10 - 0.12 * zap;
            p.stretch = 1.0 - 0.10 * bump(t, 0.0, 0.16) + 0.08 * zap - 0.05 * bump(t, 0.55, 0.75);
            a.eyes = if t > 0.55 { Eyes::Happy } else { Eyes::Open };
            a.snap = 6.0;
        }
        GULP => {
            a.posture = squat();
            let p = &mut a.posture;
            let gulp = bump(t, 0.3, 0.75) + bump(t, 1.0, 1.45);
            p.throat = 0.15 + 0.35 * bump(t, 0.6, 1.0) + 0.35 * bump(t, 1.3, 1.7);
            p.stretch = 1.0 - 0.07 * gulp;
            p.head_pitch = 0.12 * gulp;
            a.eyes = if gulp > 0.3 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.6;
        }
        FOOT => {
            a.posture = squat();
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.45, 2.3, 2.7]);
            p.feet[1] = vec3(0.10, -0.20 + 0.05 * wave(t, 2.4), 0.42) * up;
            p.roll = -0.10 * up;
            p.head_roll = 0.14 * up;
            p.mouth = 0.4 * up;
        }
        STRETCH => {
            a.posture = squat();
            let p = &mut a.posture;
            let out = hold(t, [0.1, 0.8, 1.9, 2.6]);
            p.feet[2] = vec3(-0.30, 0.10, 0.02) * out;
            p.roll = -0.10 * out;
            p.pitch = -0.10 + 0.14 * out;
            p.flat[1] = 1.0 - out;
            p.look = 0.4;
            a.eyes = if out > 0.7 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Hide => {
            plunge(c, a, 0.62);
            let p = &mut a.posture;
            let long = bump(t, 0.60, 1.20);
            p.feet[2] = vec3(-0.30, -0.04, -0.06) * long;
            p.feet[3] = vec3(-0.30, 0.04, -0.06) * long;
            p.feet[0] = vec3(0.12, -0.03, 0.04) * long;
            p.feet[1] = vec3(0.12, 0.03, 0.04) * long;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch = -0.5 * (1.0 - ramp(t, 1.2, 1.5));
            p.throat = 0.8 * hold(t, [0.55, 0.7, 0.9, 1.05]);
        }
        _ => {
            a.posture = squat();
            let p = &mut a.posture;
            let hop = wave(t, 1.2).max(0.0);
            p.lift = 0.28 * hop;
            p.tuck = (hop * 4.0).min(1.0);
            p.stretch = 1.0 + 0.10 * wave(t, 1.2);
            p.roll = 0.14 * wave(t, 0.6);
            p.mouth = 0.5;
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
    }
}
