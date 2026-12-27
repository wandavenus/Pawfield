use super::*;
use glam::{vec2, vec3};

const BEARD: [[Vec3; 2]; 4] = [
    [vec3(0.255, 0.075, 0.317), vec3(0.245, 0.120, 0.250)],
    [vec3(0.215, 0.140, 0.330), vec3(0.185, 0.220, 0.285)],
    [vec3(0.180, 0.170, 0.375), vec3(0.130, 0.265, 0.360)],
    [vec3(0.145, 0.160, 0.430), vec3(0.085, 0.245, 0.450)],
];

pub fn blueprint() -> Blueprint {
    let splay = vec3(0.1, 1.0, 0.45);
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.200, 0.0, 0.165),
            waist: vec3(-0.060, 0.0, 0.180),
            neck: vec3(0.090, 0.0, 0.225),
            atlas: vec3(0.165, 0.0, 0.330),
            jaw: vec3(0.19, 0.0, 0.350),
            vertebrae: [8, 14, 5, 3, 30],
        },
        thorax: [vec3(0.055, 0.0, 0.190), vec3(0.135, 0.130, 0.098)],
        belly: [vec3(-0.075, 0.0, 0.165), vec3(0.165, 0.160, 0.090)],
        rump: [vec3(-0.200, 0.0, 0.155), vec3(0.120, 0.112, 0.082)],
        throat: [0.100, 0.100],
        head: [vec3(0.200, 0.0, 0.415), vec3(0.165, 0.200, 0.126)],
        ear: vec3(0.175, 0.110, 0.350),
        tail_from: vec3(-0.290, 0.0, 0.158),
        tail_to: vec3(-0.900, 0.0, 0.158),
        tail_rest: vec2(0.16, 0.07),
        fore: Limb::new(
            vec3(0.075, 0.090, 0.185),
            vec3(0.150, 0.200, 0.0),
            [0.0, 0.5, 0.45, 0.20],
            0.88,
            24.0,
            0.0,
            splay,
        ),
        hind: Limb::new(
            vec3(-0.195, 0.080, 0.155),
            vec3(-0.170, 0.205, 0.0),
            [0.0, 0.5, 0.45, 0.24],
            0.86,
            24.0,
            0.0,
            splay,
        ),
        fore_flesh: Flesh {
            girth: [0.050, 0.044, 0.038, 0.036],
            paw: vec3(0.052, 0.046, 0.028),
            toes: 0.014,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.056, 0.048, 0.038, 0.036],
            paw: vec3(0.054, 0.046, 0.028),
            toes: 0.014,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.350, 0.0, 0.385), vec3(0.115, 0.108, 0.080), Paint::Fur, 0.09));
    p.push(ball(JAW, vec3(0.265, 0.0, 0.345), vec3(0.130, 0.130, 0.058), Paint::Light, 0.05));
    cheeks(&mut p, vec3(0.165, 0.130, 0.385), vec3(0.105, 0.098, 0.088), Paint::Fur);
    for [root, tip] in BEARD {
        both(&mut p, [EAR_L, EAR_R], |b, s| {
            cone(b, [mirror(root, s), mirror(tip, s)], [0.046, 0.021], Paint::Accent, 0.022)
        });
    }
    for (bone, x, y) in [(THORAX, 0.02, 0.120), (LUMBAR, -0.07, 0.148), (LUMBAR, -0.155, 0.138)] {
        both(&mut p, [bone, bone], |b, s| {
            let root = vec3(x, y * s, 0.170);
            cone(b, [root, root + vec3(-0.045, 0.062 * s, 0.006)], [0.040, 0.020], Paint::Accent, 0.022)
        });
    }
    f.tail_parts([0.076, 0.062, 0.050, 0.041, 0.033, 0.024], [Paint::Fur; TAIL_LINKS], 0.95, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 46.0,
                eye_el: 7.0,
                eye_size: vec2(0.029, 0.035),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Grin,
                mouth_el: -12.0,
                cheek: vec2(56.0, -10.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[Stride {
                    froude: 0.0,
                    bounce: 0.1,
                    tempo: [0.17, 0.35],
                    stance: [0.55, 0.55],
                    ..TROT
                }],
                lift: 0.055,
                wriggle: 0.30,
                max_speed: 2.6,
                max_turn: 4.2,
                thrust: 11.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.75, wag: 0.5, floppy: 0.0 },
            voice_hz: 460.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("sandy", [0xF6DCAE, 0xFFF8E6, 0xB98468, 0xEBAE78], Pattern::Saddles),
    coat("citrus", [0xFFE08C, 0xFFFAE2, 0xEE8F52, 0xFFB066], Pattern::Saddles),
    coat("rose", [0xFFD3BE, 0xFFF7EE, 0xC96F7E, 0xF58E8E], Pattern::Saddles),
    coat("sage", [0xD5E6B8, 0xFAFFEC, 0x7E9F80, 0xA6CB8A], Pattern::Saddles),
    coat("dusk", [0xD9D0F2, 0xFAF6FF, 0x8576B8, 0xB39FE2], Pattern::Saddles),
];

const WAVE: Mood = Mood::Trick(0);
const BOB: Mood = Mood::Trick(1);
const PUFF: Mood = Mood::Trick(2);
const BASK: Mood = Mood::Trick(3);
const SURF: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Bearded dragon",
    ground: "#f3b183",
    grip: Grip::Belly,
    den: Den { kind: Kind::Burrow, wide: 0.36 },
    moves: &[
        Move::new(WAVE, "Wave an arm slowly", 4.4).seen(0.25),
        Move::new(BOB, "Bob its head", 2.8).seen(1.0),
        Move::new(PUFF, "Puff up its beard", 3.6).heard(Sound::Call).seen(0.30),
        Move::new(BASK, "Bask like a pancake", 6.0).seen(0.8),
        Move::new(SURF, "Surf the glass", 3.4).seen(0.55),
        Move::new(Mood::Play, "Catch a cricket", 1.8).heard(Sound::Play).seen(1.1),
        Move::new(Mood::Nap, "Doze on a warm spot", f32::INFINITY).seen(0.75),
        Move::new(Mood::Happy, "Tilt its head and beam", 3.0).heard(Sound::Happy).seen(0.25),
    ],
    perform,
};

fn perched() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.24,
        flat: [0.0, 1.0],
        feet: [
            vec3(-0.01, 0.01, 0.0),
            vec3(-0.01, -0.01, 0.0),
            vec3(0.04, 0.02, 0.0),
            vec3(0.04, -0.02, 0.0),
        ],
        ..Posture::STAND
    }
}

fn pancake(much: f32) -> Posture {
    Posture {
        settle: 1.0,
        stretch: 1.0 - 0.30 * much,
        flat: [1.0, 1.0],
        tail_drop: 0.9 * much,
        tail_pitch: -0.12 * much,
        feet: [
            vec3(0.05, 0.05, 0.0),
            vec3(0.05, -0.05, 0.0),
            vec3(-0.12, 0.04, 0.0),
            vec3(-0.12, -0.04, 0.0),
        ]
        .map(|f| f * much),
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = perched();
            let p = &mut a.posture;
            p.head_roll = 0.20 * sometimes(t, 0.08, 0.5);
            p.throat = 0.18 + 0.05 * wave(t, 0.5);
            p.tail_sway = 0.10 * wave(t, 0.15);
        }
        Mood::Nap => {
            a.posture = pancake(1.0);
            let p = &mut a.posture;
            p.stretch = 0.80;
            p.head_pitch = 0.16;
            p.head_roll = 0.10;
            p.tail_sway = 0.34;
            p.tail_yaw = 0.55;
        }
        WAVE => {
            a.posture = perched();
            let p = &mut a.posture;
            let up = hold(t, [0.2, 0.9, 3.5, 4.2]);
            let (s, k) = ((t - 0.6) * 0.75 * TAU).sin_cos();
            p.feet[1] = vec3(0.10 + 0.05 * k, -0.20, 0.32 + 0.09 * s) * up;
            p.roll = -0.10 * up;
            p.pitch = -0.24 - 0.12 * up;
            p.head_roll = 0.18 * up;
            p.look = 0.6;
            a.eyes = if (1.2..3.4).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.3;
        }
        BOB => {
            a.posture = perched();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.25, 2.2, 2.5]);
            let nod = wave(t, 2.4);
            p.head_pitch = 0.26 * nod * go;
            p.neck = 0.20 * nod * go;
            p.pitch = -0.24 - 0.10 * wave(t + 0.05, 2.4) * go;
            p.throat = 0.18 + 0.30 * go;
            p.ear_spread = [0.18 * go, -0.18 * go];
            p.look = 0.3;
            a.snap = 3.0;
        }
        PUFF => {
            a.posture = perched();
            let p = &mut a.posture;
            let full = hold(t, [0.3, 0.9, 2.6, 3.2]);
            p.throat = 0.18 + (0.88 + 0.03 * wave(t, 3.0)) * full;
            p.ear_spread = [0.42 * full, -0.42 * full];
            p.ear_pitch = [-0.30 * full; 2];
            p.pitch = -0.24 - 0.16 * full;
            p.head_pitch = -0.16 * full;
            p.stretch = 1.0 + 0.04 * full;
            p.mouth = 0.9 * hold(t, [0.8, 1.0, 2.3, 2.7]);
            p.look = 0.3;
            a.snap = 1.8;
        }
        BASK => {
            let flat = hold(t, [0.1, 1.0, 5.3, 5.8]);
            a.posture = pancake(flat);
            let p = &mut a.posture;
            p.head_pitch = -0.24 * flat;
            p.mouth = 0.55 * hold(t, [1.4, 2.0, 4.6, 5.2]);
            p.tail_sway = 0.10 * wave(t, 0.3);
            p.look = 0.0;
            p.head_roll = 0.05 * wave(t, 0.3);
            a.eyes = if (1.2..5.2).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 0.9;
        }
        SURF => {
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.5, 2.8, 3.2]);
            let (one, other) = (wave(t, 2.6), wave(t + 0.19, 2.6));
            p.pitch = -1.02 * up;
            p.lift = 0.15 * up;
            p.feet[0] = vec3(0.04, 0.0, 0.40 + 0.10 * one) * up;
            p.feet[1] = vec3(0.04, 0.0, 0.40 + 0.10 * other) * up;
            p.feet[2] = vec3(0.10 + 0.04 * other, 0.0, 0.04 * one.max(0.0)) * up;
            p.feet[3] = vec3(0.10 + 0.04 * one, 0.0, 0.04 * other.max(0.0)) * up;
            p.bend_yaw = 0.16 * wave(t, 2.6) * up;
            p.tail_yaw = -0.40 * wave(t, 2.6) * up;
            p.tail_pitch = 0.35 * up;
            p.head_pitch = -0.20 * up;
            p.look = 1.0 - 0.8 * up;
            p.mouth = 0.3 * up;
            a.snap = 3.0;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let creep = hold(t, [0.0, 0.2, 0.55, 0.65]);
            let dash = bump(t, 0.58, 1.02);
            p.settle = creep;
            p.pitch = 0.06 * creep - 0.18 * dash;
            p.head_pitch = 0.14 * bump(t, 0.85, 1.2);
            p.head_roll = 0.22 * creep;
            p.tongue = bump(t, 0.80, 1.12);
            p.mouth = hold(t, [0.72, 0.82, 1.08, 1.16])
                + 0.35 * wave(t, 4.0).max(0.0) * hold(t, [1.2, 1.25, 1.6, 1.7]);
            p.bend_yaw = 0.24 * wave(t, 4.2) * dash;
            p.tail_yaw = -0.30 * wave(t, 4.2) * dash;
            for (i, f) in p.feet.iter_mut().enumerate() {
                let beat = wave(t + if i == 0 || i == 3 { 0.0 } else { 0.12 }, 4.2) * dash;
                *f = vec3(0.08 * beat, 0.0, 0.05 * beat.max(0.0));
            }
            p.look = 1.0 - 0.5 * dash;
            a.drift = 1.7 * dash;
            a.eyes = if t > 1.15 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        Mood::Hide => {
            let shuffle = hold(t, [0.15, 0.35, 1.50, 1.75]);
            a.posture = pancake(ramp(t, 0.0, 0.5));
            let p = &mut a.posture;
            p.den = hold(t, [0.10, 0.60, 1.80, 2.12]);
            p.settle = 1.0 - ramp(t, 0.4, 0.6);
            p.roll = 0.16 * wave(t, 3.0) * shuffle;
            p.bend_yaw = 0.26 * wave(t + 0.08, 3.0) * shuffle;
            p.tail_yaw = 0.45 * wave(t, 3.0) * shuffle;
            p.tuck = ramp(t, 0.35, 0.6);
            p.sink = 0.20 * ramp(t, 0.45, 1.20) + (c.tall + 0.60) * ramp(t, 1.25, 1.78);
            p.head_pitch = -0.20 * hold(t, [0.5, 0.8, 1.3, 1.5]);
            p.look = 0.0;
            a.scatter = (0.3..1.6).contains(&t).then_some(Glyph::Dust);
            a.eyes = if t > 1.0 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.lift *= 0.6;
            p.roll = 0.20 * wave(t, 4.0) * hold(t, [1.3, 1.4, 1.65, 1.8]);
            p.throat = 0.6 * hold(t, [0.5, 0.65, 0.95, 1.1]);
            a.scatter = ((0.2..0.4).contains(&t) || (1.1..1.5).contains(&t)).then_some(Glyph::Dust);
        }
        _ => {
            a.posture = perched();
            let p = &mut a.posture;
            let sway = wave(t, 0.7);
            p.pitch = -0.38;
            p.head_roll = 0.30 * sway;
            p.head_pitch = -0.10;
            p.bend_yaw = 0.10 * sway;
            p.tail_yaw = 0.35 * wave(t, 1.4);
            p.throat = 0.22;
            p.look = 0.3;
            p.mouth = 0.7;
            a.eyes = Eyes::Happy;
        }
    }
}
