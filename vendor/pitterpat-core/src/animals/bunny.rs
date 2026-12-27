use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.145, 0.0, 0.290),
            waist: vec3(-0.01, 0.0, 0.340),
            neck: vec3(0.125, 0.0, 0.325),
            atlas: vec3(0.170, 0.0, 0.420),
            jaw: vec3(0.22, 0.0, 0.455),
            vertebrae: [7, 12, 7, 4, 16],
        },
        thorax: [vec3(0.075, 0.0, 0.250), vec3(0.130, 0.115, 0.130)],
        belly: [vec3(-0.04, 0.0, 0.260), vec3(0.150, 0.138, 0.140)],
        rump: [vec3(-0.140, 0.0, 0.240), vec3(0.150, 0.155, 0.165)],
        throat: [0.100, 0.100],
        head: [vec3(0.210, 0.0, 0.525), vec3(0.200, 0.215, 0.185)],
        ear: vec3(0.155, 0.075, 0.680),
        tail_from: vec3(-0.275, 0.0, 0.285),
        tail_to: vec3(-0.335, 0.0, 0.325),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.09, 0.060, 0.31),
            vec3(0.140, 0.062, 0.0),
            [0.7, 0.75, 0.70, 0.28],
            0.90,
            72.0,
            28.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.155, 0.090, 0.24),
            vec3(0.000, 0.112, 0.0),
            [0.0, 1.0, 1.20, 0.95],
            0.50,
            9.0,
            0.0,
            vec3(1.0, 0.25, 0.1),
        ),
        fore_flesh: Flesh {
            girth: [0.062, 0.050, 0.043, 0.041],
            paw: vec3(0.052, 0.044, 0.036),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.120, 0.074, 0.042, 0.040],
            paw: vec3(0.062, 0.046, 0.036),
            toes: 0.006,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.375, 0.032 * s, 0.475), vec3(0.048, 0.050, 0.042), Paint::Light, 0.03)
    });
    p.push(ball(JAW, vec3(0.345, 0.0, 0.440), vec3(0.050, 0.050, 0.034), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.230, 0.125, 0.465), vec3(0.115, 0.105, 0.095), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        let flat = vec3(1.0, 0.30 * s, 0.25);
        fin(
            b,
            [vec3(0.150, 0.080 * s, 0.690), vec3(0.070, 0.118 * s, 0.985)],
            [0.060, 0.058],
            flat,
            0.5,
            Paint::Fur,
            0.03,
        )
    });
    p.push(ball(TAIL, vec3(-0.300, 0.0, 0.300), Vec3::splat(0.078), Paint::Light, 0.02));
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 42.0,
                eye_el: -1.0,
                eye_size: vec2(0.034, 0.041),
                nose_el: -10.0,
                nose_size: vec3(0.012, 0.018, 0.012),
                mouth: Mouth::Whisker,
                mouth_el: -18.0,
                cheek: vec2(58.0, -19.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[HOP],
                lift: 0.13,
                max_speed: 3.7,
                max_turn: 5.0,
                thrust: 14.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.5, wag: 0.3, floppy: 0.9 },
            voice_hz: 950.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("oat", [0xEBCFB0, 0xFFFAF1, 0xCCA683, 0xFFFAF1], Pattern::Countershade),
    coat("snow", [0xFFFCFB, 0xFFFFFF, 0xF3DDE0, 0xFFFFFF], Pattern::Plain),
    coat("cocoa", [0xB08C80, 0xF5E7DB, 0x8A685E, 0xF5E7DB], Pattern::Countershade),
    coat("dutch", [0x8B86A4, 0xFFFDFA, 0x6E698A, 0xFFFDFA], Pattern::Tuxedo),
    coat("rose", [0xFBD0D8, 0xFFF6F7, 0xEBA8B8, 0xFFF6F7], Pattern::Countershade),
];

const FLOP: Mood = Mood::Trick(0);
const LOAF: Mood = Mood::Trick(1);
const PERISCOPE: Mood = Mood::Trick(2);
const EARS: Mood = Mood::Trick(3);
const THUMP: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Bunny",
    ground: "#f0a9b8",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Burrow, wide: 0.27 },
    moves: &[
        Move::new(Mood::Play, "Binky", 1.0).heard(Sound::Play).seen(1.1),
        Move::new(FLOP, "Flop over", 5.0).seen(1.35),
        Move::new(LOAF, "Loaf", 6.0).seen(1.0),
        Move::new(PERISCOPE, "Stand up and look", 3.6).seen(0.6),
        Move::new(EARS, "Wash an ear", 3.6).seen(0.5),
        Move::new(THUMP, "Thump", 1.8).heard(Sound::Call).seen(1.2),
        Move::new(Mood::Nap, "Snooze stretched out", f32::INFINITY).seen(1.15),
        Move::new(Mood::Happy, "Melt", 3.4).heard(Sound::Happy).seen(1.0),
    ],
    perform,
};

fn upright() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.52,
        bend_pitch: -0.75,
        neck: 0.3,
        flat: [0.0, 0.35],
        feet: [
            vec3(-0.02, -0.02, 0.20),
            vec3(-0.02, 0.02, 0.20),
            vec3(0.07, -0.02, 0.0),
            vec3(0.07, 0.02, 0.0),
        ],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let twitch = 0.020 * wave(t, 5.0) * sometimes(t, 0.23, -0.2);
    let radar = |p: &mut Posture| {
        p.ear_spread = [0.3 * wave(t, 0.16).max(0.0), -0.3 * wave(t, 0.13).max(0.0)];
        p.ear_pitch = [0.35 * wave(t, 0.11).max(0.0), -0.5 * sometimes(t, 0.09, 0.3)];
    };
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(2) {
                a.posture = loaf();
            }
            let p = &mut a.posture;
            radar(p);
            p.head_pitch = twitch;
        }
        LOAF => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.97 + 0.012 * wave(t, 0.6);
            p.ear_pitch = [-1.15 * ramp(t, 0.3, 0.9); 2];
            p.head_pitch = 0.04 + twitch;
            p.look = 0.3;
            if t > 2.0 {
                a.eyes = Eyes::Asleep;
            }
        }
        PERISCOPE => {
            a.posture = upright();
            let p = &mut a.posture;
            p.stretch = 1.06;
            p.head_yaw = 0.7 * (sometimes(t, 0.30, 0.3) - sometimes(t + 1.67, 0.30, 0.3));
            p.head_pitch = twitch;
            p.look = 0.2;
            p.ear_spread = [0.12 * wave(t, 0.8), -0.12 * wave(t, 0.7)];
            a.snap = 1.6;
        }
        FLOP => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = -1.45 * ramp(t, 0.12, 0.35);
            p.settle = ramp(t, 0.1, 0.3);
            p.feet[2].x = -0.08;
            p.feet[3].x = -0.05;
            p.ear_pitch = [-0.75, -0.55];
            p.head_pitch = twitch;
            a.eyes = if t > 1.1 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.2;
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.90;
            p.feet[2] = vec3(-0.16, 0.05, 0.0);
            p.feet[3] = vec3(-0.16, -0.02, 0.0);
            p.roll = 0.22;
            p.head_pitch = 0.16 + twitch;
            p.ear_pitch = [-1.2, -1.05];
        }
        Mood::Play => {
            let p = &mut a.posture;
            let leap = bump(t, 0.14, 0.80);
            let kick = bump(t, 0.24, 0.72);
            p.lift = -0.06 * bump(t, 0.0, 0.16) + 0.66 * leap - 0.04 * bump(t, 0.78, 0.96);
            p.tuck = hold(t, [0.14, 0.22, 0.72, 0.82]);
            p.twist = 0.75 * bump(t, 0.20, 0.52) - 0.6 * bump(t, 0.50, 0.80);
            p.bend_yaw = 0.7 * kick;
            p.roll = 0.45 * kick;
            p.yaw = PI * ramp(t, 0.18, 0.76);
            p.head_yaw = -0.5 * bump(t, 0.18, 0.5);
            p.ear_pitch = [-0.8 * leap, 0.4 * leap];
            p.feet[2] = vec3(-0.17, 0.04, 0.02) * kick;
            p.feet[3] = vec3(-0.14, -0.04, 0.06) * kick;
            p.look = 0.0;
            a.snap = 3.4;
        }
        THUMP => {
            a.posture = Posture { settle: 0.0, ..Posture::STAND };
            let p = &mut a.posture;
            let raise = hold(t, [0.15, 0.35, 0.62, 0.68]) + hold(t, [0.85, 1.0, 1.15, 1.2]);
            p.feet[2].z = 0.12 * raise;
            p.pitch = 0.10 * raise;
            p.head_pitch = -0.12;
            p.ear_pitch = [0.25; 2];
            p.look = 0.6;
            a.scatter = ((0.66..0.72).contains(&t) || (1.18..1.24).contains(&t)).then_some(Glyph::Dust);
            a.snap = 3.4;
        }
        EARS => {
            a.posture = upright();
            let p = &mut a.posture;
            let rub = wave(t, 1.5);
            let up = hold(t, [0.1, 0.4, 3.1, 3.5]);
            p.pitch = -0.46;
            p.feet[0] = vec3(0.12, -0.02, 0.44 + 0.05 * rub);
            p.feet[1] = vec3(0.12, 0.02, 0.44 - 0.05 * rub);
            p.head_pitch = 0.12 + 0.10 * rub;
            p.head_roll = 0.24 * up;
            p.look = 0.0;
            p.ear_pitch = [(0.85 + 0.2 * rub) * up, -0.2];
            p.ear_spread = [0.25 * up, 0.0];
            a.eyes = Eyes::Happy;
        }
        Mood::Hide => {
            burrow(c, a);
            let p = &mut a.posture;
            let stuck = hold(t, [1.38, 1.46, 1.66, 1.72]);
            p.sink = (c.tall * 0.42) * ramp(t, 1.32, 1.46) + (c.tall * 0.58 + 0.75) * ramp(t, 1.66, 1.84);
            p.twist = 0.35 * wave(t, 7.0) * stuck;
            p.ear_pitch = [-0.8 * ramp(t, 1.1, 1.3); 2];
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.ear_spread = [0.5 * wave(t, 1.6) * hold(t, [0.3, 0.4, 1.0, 1.1]), 0.0];
            p.ear_pitch = [0.15; 2];
        }
        _ => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.86 + 0.01 * wave(t, 11.0);
            p.ear_pitch = [-1.25; 2];
            p.head_pitch = 0.06;
            p.look = 0.0;
            a.eyes = Eyes::Happy;
        }
    }
}
