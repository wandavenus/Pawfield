use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let splay = vec3(0.2, 1.0, 0.6);
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.180, 0.0, 0.155),
            waist: vec3(-0.030, 0.0, 0.160),
            neck: vec3(0.110, 0.0, 0.180),
            atlas: vec3(0.170, 0.0, 0.245),
            jaw: vec3(0.19, 0.0, 0.265),
            vertebrae: [8, 14, 5, 3, 24],
        },
        thorax: [vec3(0.070, 0.0, 0.158), vec3(0.120, 0.108, 0.088)],
        belly: [vec3(-0.060, 0.0, 0.148), vec3(0.150, 0.112, 0.088)],
        rump: [vec3(-0.180, 0.0, 0.148), vec3(0.110, 0.092, 0.082)],
        throat: [0.088, 0.092],
        head: [vec3(0.245, 0.0, 0.330), vec3(0.190, 0.215, 0.128)],
        ear: vec3(0.145, 0.170, 0.330),
        tail_from: vec3(-0.260, 0.0, 0.160),
        tail_to: vec3(-0.700, 0.0, 0.160),
        tail_rest: vec2(0.34, 0.14),
        fore: Limb::new(
            vec3(0.080, 0.075, 0.150),
            vec3(0.160, 0.185, 0.0),
            [0.0, 0.5, 0.45, 0.20],
            0.86,
            24.0,
            0.0,
            splay,
        ),
        hind: Limb::new(
            vec3(-0.175, 0.065, 0.145),
            vec3(-0.170, 0.180, 0.0),
            [0.0, 0.5, 0.45, 0.24],
            0.86,
            24.0,
            0.0,
            splay,
        ),
        fore_flesh: Flesh {
            girth: [0.042, 0.036, 0.031, 0.030],
            paw: vec3(0.040, 0.040, 0.024),
            toes: 0.006,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.048, 0.040, 0.032, 0.030],
            paw: vec3(0.040, 0.040, 0.024),
            toes: 0.006,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.350, 0.0, 0.305), vec3(0.120, 0.150, 0.088), Paint::Fur, 0.07));
    p.push(ball(JAW, vec3(0.290, 0.0, 0.262), vec3(0.150, 0.165, 0.058), Paint::Light, 0.05));
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.265, 0.158 * s, 0.372), vec3(0.074, 0.066, 0.066), Paint::Fur, 0.035)
    });
    for leg in 0..4 {
        let foot = mirror(if is_fore(leg) { f.fore.foot } else { f.hind.foot }, side(leg));
        for turn in [-0.95f32, 0.0, 0.95] {
            let out = vec3((turn + 0.25 * side(leg)).cos(), (turn + 0.25 * side(leg)).sin(), 0.0);
            let pad = foot + out * 0.052 + Vec3::Z * 0.022;
            p.push(ball(limb(leg, TOES), pad, vec3(0.031, 0.031, 0.022), Paint::Fur, 0.012));
        }
    }
    f.tail_parts([0.058, 0.086, 0.100, 0.092, 0.066, 0.026], [Paint::Fur; TAIL_LINKS], 0.96, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 52.0,
                eye_el: 13.0,
                eye_size: vec2(0.030, 0.037),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Grin,
                mouth_el: -8.0,
                cheek: vec2(50.0, -10.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[Stride {
                    froude: 0.0,
                    bounce: 0.0,
                    tempo: [0.17, 0.36],
                    stance: [0.56, 0.56],
                    ..TROT
                }],
                lift: 0.050,
                wriggle: 0.40,
                max_speed: 2.8,
                max_turn: 5.0,
                thrust: 14.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.7, floppy: 0.3 },
            voice_hz: 1350.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("leopard", [0xFBE29A, 0xFFF9E8, 0x8A6A84, 0xF6CFC0], Pattern::Leopard),
    coat("tangerine", [0xFFC49A, 0xFFF3E4, 0xEE8F6E, 0xFFDCC4], Pattern::Leopard),
    coat("snow", [0xF1ECF6, 0xFFFFFF, 0xA79BC2, 0xF6D3DC], Pattern::Leopard),
    coat("mint", [0xB9EBD2, 0xF6FFF8, 0x6DBBA6, 0xD9F5E4], Pattern::Leopard),
    coat("berry", [0xE3C3EE, 0xFDF3FF, 0xA57CC0, 0xF7D3E6], Pattern::Leopard),
];

const LICK: Mood = Mood::Trick(0);
const TOES_UP: Mood = Mood::Trick(1);
const CLIMB: Mood = Mood::Trick(2);
const PANCAKE: Mood = Mood::Trick(3);
const WAG: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Gecko",
    ground: "#f2cf7e",
    grip: Grip::Cling,
    den: Den { kind: Kind::Burrow, wide: 0.27 },
    moves: &[
        Move::new(Mood::Play, "Wiggle its tail and pounce", 2.3).heard(Sound::Play).seen(1.1),
        Move::new(LICK, "Lick its own eye", 3.2).seen(0.0),
        Move::new(TOES_UP, "Lift its toes", 3.6).seen(0.75),
        Move::new(CLIMB, "Climb up on two legs", 3.6).seen(0.9),
        Move::new(PANCAKE, "Go flat and smile", 4.6).seen(0.35),
        Move::new(WAG, "Wave its fat tail", 3.4).heard(Sound::Call).seen(1.15),
        Move::new(Mood::Nap, "Curl up with its tail", f32::INFINITY).seen(0.8),
        Move::new(Mood::Happy, "Smile and sway", 3.0).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

const SPRAWL: [Vec3; 4] =
    [vec3(0.04, 0.06, 0.0), vec3(0.04, -0.06, 0.0), vec3(-0.06, 0.06, 0.0), vec3(-0.06, -0.06, 0.0)];

fn lounge() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.10,
        flat: [1.0, 1.0],
        feet: [vec3(0.02, 0.01, 0.0), vec3(0.02, -0.01, 0.0), vec3(0.03, 0.02, 0.0), vec3(0.03, -0.02, 0.0)],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = lounge();
            let p = &mut a.posture;
            p.head_roll = 0.16 * sometimes(t, 0.09, 0.4) - 0.16 * sometimes(t, 0.07, 0.6);
            p.tail_yaw = 0.22 * wave(t, 0.23);
            p.tail_sway = 0.16 * wave(t - 0.6, 0.23);
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            p.bend_yaw = -0.95;
            p.stretch = 0.90;
            p.head_roll = -0.12;
            p.head_pitch = 0.10;
            p.tail_yaw = 0.95;
            p.tail_sway = 0.50;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.05, 0.30, 1.15, 1.25]);
            let leap = bump(t, 1.22, 1.72);
            p.settle = crouch;
            p.pitch = 0.10 * crouch - 0.34 * bump(t, 1.18, 1.45) + 0.30 * bump(t, 1.45, 1.75);
            p.lift = 0.26 * leap;
            p.tuck = hold(t, [1.20, 1.28, 1.60, 1.72]);
            p.tail_pitch = 0.35 * crouch;
            p.tail_yaw = 0.30 * wave(t, 4.0) * crouch;
            p.tail_sway = 0.30 * wave(t - 0.05, 4.0) * crouch;
            p.bend_yaw = 0.07 * wave(t, 4.0) * crouch;
            p.feet = [
                vec3(0.12, 0.03, 0.03),
                vec3(0.12, -0.03, 0.03),
                vec3(-0.12, 0.02, 0.0),
                vec3(-0.12, -0.02, 0.0),
            ]
            .map(|f| f * bump(t, 1.18, 1.75));
            p.mouth = hold(t, [1.30, 1.45, 1.75, 1.95]);
            p.look = 1.0 - 0.6 * leap;
            a.drift = 1.5 * leap;
            a.eyes = if t > 1.70 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.2;
        }
        LICK => {
            a.posture = lounge();
            let p = &mut a.posture;
            let lick = hold(t, [0.35, 0.65, 0.95, 1.15]) + hold(t, [1.35, 1.60, 1.90, 2.10]);
            p.pitch = -0.18;
            p.head_roll = -0.16 * ramp(t, 0.2, 0.6) * (1.0 - ramp(t, 2.1, 2.5));
            p.prop = lick;
            p.mouth = 0.5 * lick;
            p.look = 0.0;
            a.eyes = if t > 2.2 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        TOES_UP => {
            let p = &mut a.posture;
            let beat = t * 0.85;
            let step =
                |from: f32| bump((beat - from).rem_euclid(1.0), 0.0, 0.46) * hold(t, [0.0, 0.2, 3.2, 3.5]);
            let (one, other) = (step(0.0), step(0.5));
            p.feet[0] = vec3(0.09, 0.05, 0.19) * one;
            p.feet[3] = vec3(-0.05, -0.05, 0.15) * one;
            p.feet[1] = vec3(0.09, -0.05, 0.19) * other;
            p.feet[2] = vec3(-0.05, 0.05, 0.15) * other;
            p.roll = 0.09 * (other - one);
            p.head_roll = 0.10 * (one - other);
            p.tail_yaw = 0.25 * (one - other);
            p.lift = 0.02;
            p.look = 0.6;
            a.snap = 2.0;
        }
        CLIMB => {
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.7, 2.9, 3.4]);
            let reach = |shift: f32| 0.05 * wave(t + shift, 1.1);
            p.pitch = -1.08 * up;
            p.lift = 0.12 * up;
            p.tail_pitch = 0.30 * up;
            p.tail_curl = 0.10 * up;
            p.head_pitch = -0.12 * up;
            p.feet[0] = vec3(0.02, -0.03, 0.40 + reach(0.0)) * up;
            p.feet[1] = vec3(0.02, 0.03, 0.40 - reach(0.0)) * up;
            p.feet[2] = vec3(0.10, 0.0, 0.0) * up;
            p.feet[3] = vec3(0.10, 0.0, 0.0) * up;
            p.head_yaw = 0.35 * wave(t, 0.5) * up;
            p.look = 1.0 - 0.8 * up;
            p.mouth = 0.4 * up;
        }
        PANCAKE => {
            a.posture = lounge();
            let p = &mut a.posture;
            let flat = hold(t, [0.1, 0.8, 3.9, 4.4]);
            p.stretch = 1.0 - 0.28 * flat;
            p.pitch = -0.10 + 0.08 * flat;
            p.feet = SPRAWL.map(|f| f * flat);
            p.head_pitch = -0.10 * flat;
            p.head_roll = 0.05 * wave(t, 0.4) * flat;
            p.tail_drop = 0.6 * flat;
            p.tail_sway = 0.12 * wave(t, 0.5);
            p.look = 0.3;
            a.eyes = if (0.9..4.0).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 0.9;
        }
        WAG => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.5, 2.9, 3.3]);
            p.pitch = 0.10 * go;
            p.tail_pitch = 0.42 * go;
            p.tail_yaw = 0.55 * wave(t, 0.8) * go;
            p.tail_curl = 0.06 * go;
            p.tail_sway = 0.34 * wave(t - 0.22, 0.8) * go;
            p.bend_yaw = -0.16 * wave(t, 0.8) * go;
            p.mouth = 0.5 * bump(t, 0.3, 1.4);
            p.look = 0.7;
            a.eyes = if (1.4..2.9).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Hide => {
            burrow(c, a);
            let p = &mut a.posture;
            let wiggle = hold(t, [1.05, 1.15, 1.55, 1.75]);
            p.tail_yaw += 0.5 * wave(t, 4.0) * wiggle;
            p.tail_sway = 0.3 * wave(t - 0.06, 4.0) * wiggle;
            p.head_pitch *= 0.7;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.head_roll = 0.18 * wave(t, 1.2) * hold(t, [0.45, 0.6, 0.95, 1.1]);
            p.tail_yaw = 0.4 * wave(t, 2.0);
            a.eyes = if t > 1.65 { Eyes::Happy } else { Eyes::Open };
        }
        _ => {
            let p = &mut a.posture;
            let sway = wave(t, 0.9);
            p.pitch = -0.16;
            p.lift = 0.015;
            p.roll = 0.07 * sway;
            p.bend_yaw = 0.20 * sway;
            p.head_roll = 0.20 * sway;
            p.head_pitch = -0.10;
            p.tail_pitch = 0.25;
            p.tail_yaw = -0.30 * sway;
            p.tail_sway = -0.20 * wave(t - 0.2, 0.9);
            p.feet[0].z = 0.05 * wave(t, 1.8).max(0.0);
            p.feet[1].z = 0.05 * (-wave(t, 1.8)).max(0.0);
            p.look = 0.4;
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
        }
    }
}
