use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.16, 0.0, 0.340),
            waist: vec3(0.0, 0.0, 0.370),
            neck: vec3(0.155, 0.0, 0.390),
            atlas: vec3(0.205, 0.0, 0.480),
            jaw: vec3(0.27, 0.0, 0.525),
            vertebrae: [7, 14, 4, 5, 12],
        },
        thorax: [vec3(0.080, 0.0, 0.310), vec3(0.180, 0.170, 0.175)],
        belly: [vec3(-0.05, 0.0, 0.300), vec3(0.185, 0.185, 0.180)],
        rump: [vec3(-0.160, 0.0, 0.290), vec3(0.175, 0.178, 0.178)],
        throat: [0.145, 0.150],
        head: [vec3(0.240, 0.0, 0.615), vec3(0.225, 0.275, 0.220)],
        ear: vec3(0.195, 0.185, 0.785),
        tail_from: vec3(-0.320, 0.0, 0.305),
        tail_to: vec3(-0.375, 0.0, 0.300),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.10, 0.105, 0.36),
            vec3(0.155, 0.112, 0.0),
            [0.6, 1.0, 0.85, 0.35],
            0.90,
            60.0,
            28.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.175, 0.105, 0.29),
            vec3(-0.110, 0.125, 0.0),
            [0.0, 1.0, 0.75, 0.45],
            0.82,
            14.0,
            0.0,
            vec3(1.0, 0.2, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.098, 0.084, 0.074, 0.068],
            paw: vec3(0.082, 0.072, 0.052),
            toes: 0.014,
            paint: Paint::Dark,
        },
        hind_flesh: Flesh {
            girth: [0.112, 0.088, 0.066, 0.060],
            paw: vec3(0.078, 0.072, 0.054),
            toes: 0.006,
            paint: Paint::Dark,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.420, 0.0, 0.550), vec3(0.070, 0.090, 0.060), Paint::Light, 0.05));
    p.push(ball(JAW, vec3(0.390, 0.0, 0.505), vec3(0.060, 0.070, 0.040), Paint::Light, 0.035));
    cheeks(&mut p, vec3(0.260, 0.155, 0.545), vec3(0.135, 0.130, 0.120), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.190, 0.200 * s, 0.805), vec3(0.046, 0.078, 0.078), Paint::Dark, 0.015)
    });
    p.push(ball(TAIL, vec3(-0.335, 0.0, 0.305), Vec3::splat(0.058), Paint::Light, 0.02));
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 30.0,
                eye_el: -2.0,
                eye_size: vec2(0.031, 0.037),
                nose_el: -11.0,
                nose_size: vec3(0.018, 0.028, 0.017),
                mouth: Mouth::Whisker,
                mouth_el: -18.0,
                cheek: vec2(52.0, -22.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT],
                lift: 0.075,
                sway: 0.10,
                max_speed: 2.6,
                max_turn: 3.8,
                thrust: 8.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.9, wag: 0.1, floppy: 0.2 },
            voice_hz: 260.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("bamboo", [0xFFFCF7, 0xFFFFFF, 0x747090, 0x747090], Pattern::Panda),
    coat("qinling", [0xFBF0DF, 0xFFFAF0, 0xB08A72, 0xB08A72], Pattern::Panda),
    coat("sakura", [0xFFF7F8, 0xFFFFFF, 0xD88CA6, 0xD88CA6], Pattern::Panda),
];

const BAMBOO: Mood = Mood::Trick(0);
const ROLL: Mood = Mood::Trick(1);
const SNEEZE: Mood = Mood::Trick(2);
const PEEK: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Panda",
    ground: "#abd479",
    grip: Grip::Cling,
    den: Den { kind: Kind::Burrow, wide: 0.32 },
    moves: &[
        Move::new(BAMBOO, "Eat bamboo", 5.0).seen(0.4),
        Move::new(Mood::Play, "Somersault", 2.0).heard(Sound::Play).seen(1.35),
        Move::new(ROLL, "Roll on its back", 3.6).seen(1.2),
        Move::new(SNEEZE, "Sneeze", 2.0).heard(Sound::Call).seen(0.7),
        Move::new(PEEK, "Play peekaboo", 3.6).seen(0.2),
        Move::new(Mood::Nap, "Faceplant", f32::INFINITY).seen(1.1),
        Move::new(Mood::Happy, "Wobble with joy", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn slump() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -1.05,
        bend_pitch: 0.32,
        neck: 0.25,
        stretch: 0.97,
        feet: [
            vec3(0.02, -0.02, 0.20),
            vec3(0.02, 0.02, 0.20),
            vec3(0.30, 0.05, 0.04),
            vec3(0.30, -0.05, 0.04),
        ],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = slump();
            let p = &mut a.posture;
            p.head_roll = 0.13 * wave(t, 0.17);
            p.roll = 0.05 * wave(t, 0.21);
            p.feet[2].z += 0.03 * wave(t, 0.8).max(0.0);
        }
        Mood::Nap => {
            let p = &mut a.posture;
            *p = loaf();
            p.pitch = 0.52;
            p.bend_pitch = -0.20;
            p.head_pitch = 1.05;
            p.feet[0] = vec3(0.10, 0.12, 0.0);
            p.feet[1] = vec3(0.10, -0.12, 0.0);
        }
        Mood::Play => {
            let rolling = hold(t, [0.12, 0.22, 1.05, 1.18]);
            a.posture = slump();
            let p = &mut a.posture;
            if t < 1.15 {
                p.pitch = TAU * ramp(t, 0.15, 1.12) - 1.05 * ramp(t, 0.9, 1.15);
                p.head_pitch = p.pitch + 0.75 * rolling;
                p.bend_pitch = 0.75 * rolling;
                p.lift = 0.10 * rolling;
                p.tuck = rolling;
                p.look = 0.0;
                p.feet = [Vec3::Z * 0.06; 4];
                a.eyes = Eyes::Happy;
            } else {
                let fade = (2.0 - t).max(0.0);
                p.pitch = TAU - 1.05 + 0.22 * wave(t - 1.15, 2.2) * fade;
                p.head_pitch = TAU;
                p.head_roll = 0.3 * wave(t - 1.15, 1.8) * fade;
            }
            a.drift = if (0.15..1.1).contains(&t) { 0.9 } else { 0.0 };
            a.snap = 4.0;
        }
        BAMBOO => {
            a.posture = slump();
            let p = &mut a.posture;
            let bite = wave(t, 2.4) * hold(t, [0.5, 0.7, 4.3, 4.6]);
            p.prop = hold(t, [0.0, 0.25, 4.6, 4.9]);
            p.feet[0] = vec3(0.10, 0.02, 0.42);
            p.feet[1] = vec3(0.10, -0.06, 0.40);
            p.mouth = 0.5 * bite.max(0.0);
            p.head_pitch = 0.10 + 0.05 * bite;
            p.look = 0.25;
            if (2.4..4.2).contains(&t) {
                a.eyes = Eyes::Happy;
            }
        }
        SNEEZE => {
            a.posture = slump();
            let p = &mut a.posture;
            let gather = hold(t, [0.1, 0.75, 0.85, 0.92]);
            let burst = bump(t, 0.86, 1.20);
            p.head_pitch = -0.45 * gather + 0.65 * burst;
            p.pitch += -0.10 * gather + 0.30 * burst;
            p.stretch = 1.0 + 0.06 * gather - 0.12 * burst;
            p.mouth = 0.7 * gather.max(burst);
            p.lift = 0.10 * burst;
            p.head_roll = 0.25 * wave(t, 3.0) * hold(t, [1.2, 1.3, 1.5, 1.8]);
            p.look = 0.0;
            a.eyes = if (0.4..1.35).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        PEEK => {
            a.posture = slump();
            let p = &mut a.posture;
            let shut = hold(t, [0.1, 0.35, 1.2, 1.35]) + hold(t, [1.9, 2.1, 2.8, 2.95]);
            p.feet[0] += vec3(0.10, 0.02, 0.32) * shut + vec3(0.0, 0.10, 0.18) * (1.0 - shut);
            p.feet[1] += vec3(0.10, -0.02, 0.32) * shut + vec3(0.0, -0.10, 0.18) * (1.0 - shut);
            p.head_pitch = 0.12 * shut - 0.12 * (1.0 - shut);
            p.mouth = 0.7 * (1.0 - shut);
            p.look = 1.0 - shut;
            a.eyes = if shut > 0.5 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.4;
        }
        ROLL => {
            a.posture = on_back();
            let p = &mut a.posture;
            p.roll = PI + 0.5 * wave(t, 0.7);
            p.bend_pitch = 0.45;
            p.feet[2] = vec3(0.10, -0.02, 0.06 + 0.04 * wave(t, 1.4));
            p.feet[3] = vec3(0.10, 0.02, 0.06 - 0.04 * wave(t, 1.4));
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let tumble = ramp(t, 0.55, 1.35);
            p.den = hold(t, [0.0, 0.45, 1.75, 2.10]);
            p.pitch = 0.3 * hold(t, [0.3, 0.5, 0.5, 0.6]) + (PI + 1.2) * tumble;
            p.head_pitch = p.pitch + 0.6 * tumble;
            p.bend_pitch = 0.7 * ramp(t, 0.5, 0.7);
            p.lift = 0.22 * bump(t, 0.55, 1.20);
            p.tuck = ramp(t, 0.52, 0.64);
            p.sink = (c.tall + 0.75) * ramp(t, 1.05, 1.60);
            p.look = 1.0 - ramp(t, 0.4, 0.6);
            a.scatter = (t < 0.45 || (1.1..1.4).contains(&t)).then_some(Glyph::Dust);
            a.eyes = if t > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        Mood::Emerge => pop_up(c, a),
        _ => {
            a.posture = slump();
            let p = &mut a.posture;
            let sway = wave(t, 1.4);
            p.roll = 0.22 * sway;
            p.head_roll = -0.26 * sway;
            p.feet[0].z += 0.14 + 0.06 * sway;
            p.feet[1].z += 0.14 - 0.06 * sway;
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
        }
    }
}
