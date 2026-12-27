use super::*;
use crate::model::SCUTES;
use glam::{vec2, vec3};

const DOME: [Vec3; 2] = [vec3(-0.070, 0.0, 0.270), vec3(0.265, 0.240, 0.195)];

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.190, 0.0, 0.230),
            waist: vec3(-0.060, 0.0, 0.250),
            neck: vec3(0.070, 0.0, 0.250),
            atlas: vec3(0.215, 0.0, 0.330),
            jaw: vec3(0.25, 0.0, 0.385),
            vertebrae: [8, 10, 2, 2, 12],
        },
        thorax: [vec3(0.060, 0.0, 0.225), vec3(0.090, 0.130, 0.080)],
        belly: DOME,
        rump: [vec3(-0.190, 0.0, 0.225), vec3(0.090, 0.130, 0.080)],
        throat: [0.076, 0.072],
        head: [vec3(0.285, 0.0, 0.435), vec3(0.150, 0.158, 0.132)],
        ear: vec3(0.220, 0.120, 0.460),
        tail_from: vec3(-0.330, 0.0, 0.165),
        tail_to: vec3(-0.410, 0.0, 0.125),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.080, 0.135, 0.210),
            vec3(0.130, 0.175, 0.0),
            [0.0, 0.75, 0.60, 0.25],
            0.90,
            50.0,
            0.0,
            vec3(-0.25, 1.0, 0.2),
        ),
        hind: Limb::new(
            vec3(-0.205, 0.130, 0.205),
            vec3(-0.215, 0.170, 0.0),
            [0.0, 0.75, 0.60, 0.25],
            0.90,
            50.0,
            0.0,
            vec3(0.7, 0.8, 0.2),
        ),
        fore_flesh: Flesh {
            girth: [0.070, 0.066, 0.060, 0.058],
            paw: vec3(0.066, 0.062, 0.036),
            toes: 0.008,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.074, 0.068, 0.060, 0.058],
            paw: vec3(0.064, 0.062, 0.036),
            toes: 0.006,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    for part in p.iter_mut().filter(|part| part.bone == NECK || part.bone >= LIMBS) {
        part.k = 0.018;
    }
    for scute in SCUTES {
        let at = DOME[0] + DOME[1] * scute.normalize() * 0.67;
        p.push(ball(LUMBAR, at, vec3(0.100, 0.100, 0.076), Paint::Fur, 0.035));
    }
    p.push(ball(LUMBAR, vec3(-0.070, 0.0, 0.205), vec3(0.300, 0.272, 0.052), Paint::Light, 0.020));
    p.push(ball(HEAD, vec3(0.350, 0.0, 0.410), vec3(0.095, 0.110, 0.085), Paint::Fur, 0.06));
    p.push(ball(JAW, vec3(0.315, 0.0, 0.365), vec3(0.100, 0.100, 0.050), Paint::Fur, 0.04));
    f.tail_parts([0.044, 0.040, 0.036, 0.032, 0.027, 0.022], [Paint::Fur; TAIL_LINKS], 0.95, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 42.0,
                eye_el: 6.0,
                eye_size: vec2(0.026, 0.031),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Smile,
                mouth_el: -14.0,
                cheek: vec2(50.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[Stride { tempo: [0.16, 0.30], stance: [0.70, 0.70], ..WALK }],
                lift: 0.050,
                supple: 0.0,
                sway: 0.06,
                max_speed: 1.4,
                max_turn: 2.8,
                thrust: 4.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.9, wag: 0.1, floppy: 0.0 },
            voice_hz: 380.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("meadow", [0xF3E7B4, 0xFFF9DE, 0x6F9E72, 0xA6D08C], Pattern::Scutes),
    coat("honey", [0xDCE5B4, 0xFFF7DC, 0xB0744E, 0xF0BC7C], Pattern::Scutes),
    coat("slate", [0xD6EBDD, 0xF6FAFF, 0x6479AC, 0xA2B8E4], Pattern::Scutes),
    coat("peony", [0xFCE8CF, 0xFFF8F0, 0xC0708E, 0xF5AFC2], Pattern::Scutes),
];

const PEEK: Mood = Mood::Trick(0);
const MUNCH: Mood = Mood::Trick(1);
const PERISCOPE: Mood = Mood::Trick(2);
const SCRATCH: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Tortoise",
    ground: "#b9d58a",
    grip: Grip::Shell,
    den: Den { kind: Kind::Burrow, wide: 0.38 },
    moves: &[
        Move::new(PEEK, "Pop in and out of its shell", 4.6).seen(0.45),
        Move::new(MUNCH, "Munch a strawberry", 5.4).seen(0.35),
        Move::new(PERISCOPE, "Stretch its neck", 4.4).seen(0.9),
        Move::new(SCRATCH, "Wiggle its shell", 3.4).heard(Sound::Call).seen(0.8),
        Move::new(Mood::Play, "Spin in its shell", 2.2).heard(Sound::Play),
        Move::new(Mood::Nap, "Sleep tucked in", f32::INFINITY).seen(0.75),
        Move::new(Mood::Happy, "Dance a slow dance", 3.4).heard(Sound::Happy).seen(0.35),
    ],
    perform,
};

fn resting() -> Posture {
    Posture {
        settle: 1.0,
        flat: [1.0, 1.0],
        feet: [
            vec3(0.02, 0.02, 0.0),
            vec3(0.02, -0.02, 0.0),
            vec3(-0.02, 0.02, 0.0),
            vec3(-0.02, -0.02, 0.0),
        ],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = resting();
            let p = &mut a.posture;
            p.reach = 0.12 + 0.12 * wave(t, 0.11);
            p.head_yaw = 0.28 * wave(t, 0.07);
            p.look = 0.7;
        }
        Mood::Nap => {
            withdraw(&mut a.posture, 0.42);
            let p = &mut a.posture;
            p.settle = 1.0;
            p.head_pitch = 0.12;
            p.neck = 0.30;
        }
        PEEK => {
            let gone = hold(t, [0.25, 0.42, 1.5, 2.1]);
            let shy = hold(t, [2.5, 2.62, 2.9, 3.6]);
            let much = (gone.max(0.45 * ramp(t, 0.3, 0.5)) * (1.0 - ramp(t, 3.4, 4.0))).max(shy);
            withdraw(&mut a.posture, much);
            let p = &mut a.posture;
            p.settle = 1.0 - ramp(t, 3.9, 4.4);
            p.head_yaw = 0.40 * wave(t - 1.9, 1.4) * hold(t, [1.9, 2.0, 2.4, 2.5]);
            a.eyes = if t > 3.8 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        MUNCH => {
            a.posture = resting();
            let p = &mut a.posture;
            let bites = [1.2, 2.3, 3.4].map(|at| ramp(t, at, at + 0.12)).iter().sum::<f32>();
            let chew = wave(t, 2.6).max(0.0) * hold(t, [1.2, 1.3, 4.5, 4.7]);
            let nip = [1.2, 2.3, 3.4].map(|at| bump(t, at - 0.35, at + 0.20)).iter().sum::<f32>();
            p.prop = ramp(t, 0.1, 0.4) * (1.0 - bites * 0.26) * (1.0 - ramp(t, 4.3, 4.5));
            p.mouth = (0.45 * chew + 0.7 * nip).min(1.0);
            p.head_pitch = 0.05 - 0.16 * nip;
            p.head_roll = 0.05 * wave(t, 1.3) * hold(t, [1.2, 1.4, 4.4, 4.6]);
            p.reach = 0.15 + 0.15 * nip;
            p.look = 0.0;
            a.eyes = if (1.5..2.0).contains(&t) || (2.6..3.1).contains(&t) || t > 3.7 {
                Eyes::Happy
            } else {
                Eyes::Open
            };
            a.snap = 2.4;
        }
        PERISCOPE => {
            let p = &mut a.posture;
            let up = hold(t, [0.2, 1.5, 3.3, 4.2]);
            p.reach = 1.15 * up;
            p.neck = -0.42 * up;
            p.pitch = -0.10 * up;
            p.head_pitch = -0.05 * up;
            p.head_yaw = 0.60 * wave(t - 1.3, 0.55) * hold(t, [1.3, 1.6, 3.0, 3.3]);
            p.look = 1.0 - up;
            a.eyes = if t > 3.2 { Eyes::Happy } else { Eyes::Open };
            a.snap = 0.8;
        }
        SCRATCH => {
            let p = &mut a.posture;
            let go = hold(t, [0.2, 0.5, 2.8, 3.2]);
            let shimmy = wave(t, 2.6);
            p.pitch = 0.06 * go;
            p.roll = 0.11 * shimmy * go;
            p.yaw = 0.10 * wave(t + 0.08, 2.6) * go;
            p.lift = 0.02 * go;
            p.reach = 0.35 * go;
            p.head_roll = -0.16 * shimmy * go;
            p.head_pitch = -0.16 * go;
            p.tail_yaw = 0.8 * wave(t, 5.2) * go;
            p.look = 1.0 - go;
            p.mouth = 0.5 * go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        Mood::Play => {
            withdraw(&mut a.posture, hold(t, [0.0, 0.22, 1.50, 1.75]));
            let p = &mut a.posture;
            p.settle = hold(t, [0.0, 0.2, 1.75, 2.1]);
            p.yaw = TAU * 2.0 * ramp(t, 0.15, 1.60);
            p.roll = 0.09 * wave(t, 2.6) * hold(t, [0.3, 0.5, 1.2, 1.5]);
            p.pitch = 0.07 * wave(t + 0.1, 2.6) * hold(t, [0.3, 0.5, 1.2, 1.5]);
            p.mouth = ramp(t, 1.7, 1.9);
            a.eyes = if t > 1.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        Mood::Hide => {
            withdraw(&mut a.posture, ramp(t, 0.15, 0.45));
            let p = &mut a.posture;
            let sinking = hold(t, [0.55, 0.75, 1.45, 1.70]);
            p.den = hold(t, [0.10, 0.70, 1.80, 2.12]);
            p.settle = 1.0;
            p.yaw = 0.16 * wave(t, 2.2) * sinking;
            p.roll = 0.08 * wave(t + 0.1, 2.2) * sinking;
            p.sink = (c.tall + 0.75) * ramp(t, 0.70, 1.75);
            a.scatter = (0.7..1.5).contains(&t).then_some(Glyph::Dust);
            a.snap = 3.0;
        }
        Mood::Emerge => {
            withdraw(&mut a.posture, 1.0 - ramp(t, 1.25, 1.55));
            let p = &mut a.posture;
            p.den = hold(t, [0.0, 0.25, 1.05, 1.40]);
            p.settle = 1.0 - ramp(t, 1.5, 1.9);
            p.sink = (c.tall + 0.75) * (1.0 - ramp(t, 0.15, 0.90));
            p.yaw = 0.14 * wave(t, 2.2) * hold(t, [0.2, 0.3, 0.8, 1.0]);
            p.head_yaw = 0.35 * wave(t - 1.4, 1.6) * hold(t, [1.4, 1.5, 1.8, 1.95]);
            a.scatter = (0.25..0.7).contains(&t).then_some(Glyph::Dust);
            a.snap = 3.0;
        }
        _ => {
            let p = &mut a.posture;
            let step = wave(t, 0.8);
            p.roll = 0.10 * step;
            p.yaw = 0.16 * step;
            p.lift = 0.015;
            p.reach = 0.45 + 0.15 * wave(t, 1.6);
            p.neck = -0.20;
            p.head_roll = -0.24 * step;
            p.feet[0].z = 0.09 * step.max(0.0);
            p.feet[3].z = 0.06 * step.max(0.0);
            p.feet[1].z = 0.09 * (-step).max(0.0);
            p.feet[2].z = 0.06 * (-step).max(0.0);
            p.tail_yaw = 0.6 * wave(t, 1.6);
            p.look = 0.3;
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
        }
    }
}
