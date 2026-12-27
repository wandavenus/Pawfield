use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let splay = vec3(0.2, 1.0, 0.6);
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.17, 0.0, 0.160),
            waist: vec3(-0.02, 0.0, 0.165),
            neck: vec3(0.110, 0.0, 0.190),
            atlas: vec3(0.150, 0.0, 0.220),
            jaw: vec3(0.17, 0.0, 0.245),
            vertebrae: [1, 14, 2, 1, 30],
        },
        thorax: [vec3(0.080, 0.0, 0.160), vec3(0.130, 0.118, 0.105)],
        belly: [vec3(-0.05, 0.0, 0.150), vec3(0.150, 0.120, 0.105)],
        rump: [vec3(-0.170, 0.0, 0.150), vec3(0.120, 0.095, 0.092)],
        throat: [0.110, 0.115],
        head: [vec3(0.225, 0.0, 0.315), vec3(0.215, 0.265, 0.165)],
        ear: vec3(0.145, 0.215, 0.360),
        tail_from: vec3(-0.250, 0.0, 0.165),
        tail_to: vec3(-0.750, 0.0, 0.165),
        tail_rest: vec2(0.12, 0.10),
        fore: Limb::new(
            vec3(0.085, 0.085, 0.150),
            vec3(0.155, 0.170, 0.0),
            [0.0, 0.5, 0.4, 0.22],
            0.88,
            25.0,
            0.0,
            splay,
        ),
        hind: Limb::new(
            vec3(-0.165, 0.070, 0.145),
            vec3(-0.170, 0.160, 0.0),
            [0.0, 0.5, 0.4, 0.26],
            0.88,
            25.0,
            0.0,
            splay,
        ),
        fore_flesh: Flesh {
            girth: [0.044, 0.038, 0.034, 0.032],
            paw: vec3(0.046, 0.046, 0.028),
            toes: 0.010,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.048, 0.040, 0.034, 0.032],
            paw: vec3(0.048, 0.048, 0.028),
            toes: 0.010,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(JAW, vec3(0.260, 0.0, 0.250), vec3(0.150, 0.190, 0.080), Paint::Light, 0.05));
    for (i, (lift, out, back)) in
        [(0.245, 0.090, -0.02), (0.135, 0.165, -0.045), (0.010, 0.170, -0.055)].into_iter().enumerate()
    {
        let i = i as f32;
        both(&mut p, [EAR_L, EAR_R], |b, s| {
            let root = vec3(0.150 - 0.025 * i, 0.205 * s, 0.385 - 0.050 * i);
            cone(b, [root, root + vec3(back - 0.04, out * s, lift)], [0.028, 0.040], Paint::Accent, 0.02)
        });
    }
    f.tail_parts([0.085, 0.100, 0.108, 0.100, 0.076, 0.028], [Paint::Fur; TAIL_LINKS], 0.36, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 50.0,
                eye_el: 8.0,
                eye_size: vec2(0.029, 0.034),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Smile,
                mouth_el: -9.0,
                cheek: vec2(57.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[Stride {
                    froude: 0.0,
                    bounce: 0.0,
                    tempo: [0.17, 0.32],
                    stance: [0.58, 0.58],
                    ..TROT
                }],
                lift: 0.055,
                wriggle: 0.34,
                max_speed: 2.4,
                max_turn: 4.0,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.7, wag: 0.8, floppy: 1.0 },
            voice_hz: 1100.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("blossom", [0xFFD3DC, 0xFFF0F3, 0xF7AFC2, 0xF78FAE], Pattern::Countershade),
    coat("wild", [0xA3B096, 0xD3DCC4, 0x7C8A72, 0xC595B0], Pattern::Spots),
    coat("golden", [0xFDEBA8, 0xFFFAE0, 0xF3CF78, 0xF9B48E], Pattern::Countershade),
    coat("lagoon", [0xB9E2F0, 0xE9F8FC, 0x8CC4DC, 0xA3A8EC], Pattern::Spots),
    coat("lavender", [0xDDD0F6, 0xF6F1FF, 0xBCA8E6, 0xF0A0CC], Pattern::Spots),
];

const FLUTTER: Mood = Mood::Trick(0);
const BURP: Mood = Mood::Trick(1);
const WAVE: Mood = Mood::Trick(2);
const WIGGLE: Mood = Mood::Trick(3);
const STARFISH: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Axolotl",
    ground: "#8fb6f0",
    grip: Grip::Belly,
    den: Den { kind: Kind::Pond, wide: 0.34 },
    moves: &[
        Move::new(Mood::Play, "Barrel roll", 1.3).heard(Sound::Play).seen(1.3),
        Move::new(FLUTTER, "Flutter its gills", 3.0).seen(0.35),
        Move::new(BURP, "Burp a bubble", 2.0).heard(Sound::Call).seen(0.8),
        Move::new(WAVE, "Wave hello", 3.0).seen(0.15),
        Move::new(WIGGLE, "Wiggle", 3.0).seen(1.0),
        Move::new(STARFISH, "Drift like a starfish", 5.0).seen(0.9),
        Move::new(Mood::Nap, "Rest on the bottom", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Float up smiling", 3.0).heard(Sound::Happy),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let flutter = |s: f32| [0.16 * wave(t, 0.9 * s), 0.16 * wave(t + 0.2, 0.9 * s)];
    let swim = |p: &mut Posture, hz: f32, far: f32| {
        p.bend_yaw = far * 0.5 * wave(t, hz);
        p.tail_yaw = far * wave(t - 0.12 / hz, hz);
        p.tail_sway = far * 0.5 * wave(t - 0.28 / hz, hz);
    };
    let splayed =
        [vec3(0.02, 0.08, 0.0), vec3(0.02, -0.08, 0.0), vec3(-0.05, 0.07, 0.0), vec3(-0.05, -0.07, 0.0)];
    match mood {
        Mood::Idle => {
            let p = &mut a.posture;
            p.lift = 0.13 + 0.035 * wave(t, 0.4);
            p.tuck = 1.0;
            p.pitch = -0.08 + 0.05 * wave(t + 0.4, 0.4);
            swim(p, 0.5, 0.22);
            for (i, f) in p.feet.iter_mut().enumerate() {
                *f = vec3(0.04 * wave(t + i as f32 * 0.31, 0.7), 0.0, 0.03);
            }
            p.ear_pitch = flutter(1.0);
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.9;
            p.feet = splayed;
            p.ear_spread = [-0.45, 0.45];
            p.tail_sway = 0.14;
        }
        STARFISH => {
            let p = &mut a.posture;
            p.lift = 0.20 + 0.05 * wave(t, 0.3);
            p.tuck = 1.0;
            p.roll = 0.12 * wave(t, 0.22);
            p.yaw = 0.5 * wave(t, 0.1);
            p.feet = splayed.map(|f| f * 1.5 + Vec3::Z * 0.05);
            p.ear_pitch = flutter(0.6);
            p.mouth = 0.3;
            p.tail_sway = 0.12 * wave(t, 0.3);
            p.look = 0.0;
            a.eyes = if t > 1.0 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            let p = &mut a.posture;
            let up = hold(t, [0.0, 0.2, 1.0, 1.28]);
            p.lift = 0.32 * up;
            p.tuck = up;
            p.roll = TAU * ramp(t, 0.15, 1.0);
            swim(p, 2.4, 0.4);
            p.ear_pitch = [-0.5 * up; 2];
            p.look = 0.0;
            a.drift = 1.3 * up;
            a.snap = 4.0;
        }
        FLUTTER => {
            a.posture = loaf();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.4, 2.4, 2.9]);
            p.ear_pitch = [0.42 * wave(t, 4.5) * go, 0.42 * wave(t + 0.06, 4.5) * go];
            p.ear_spread = [0.18 * wave(t, 2.0) * go, -0.18 * wave(t, 2.0) * go];
            p.head_pitch = -0.12 * go;
            p.mouth = 0.4 * go;
            a.snap = 3.0;
        }
        BURP => {
            let p = &mut a.posture;
            let full = hold(t, [0.1, 0.7, 0.8, 0.9]);
            p.lift = 0.10;
            p.tuck = 1.0;
            p.stretch = 1.0 - 0.08 * full + 0.10 * bump(t, 0.82, 1.1);
            p.head_pitch = -0.25 * ramp(t, 0.1, 0.7);
            p.mouth = bump(t, 0.78, 1.25);
            p.look = 0.3;
            a.scatter = (0.84..1.12).contains(&t).then_some(Glyph::Bubble);
            a.eyes = if (1.1..1.9).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        WAVE => {
            let p = &mut a.posture;
            p.lift = 0.16 + 0.02 * wave(t, 0.6);
            p.tuck = 1.0;
            p.pitch = -0.6;
            p.feet[1] = vec3(0.08, -0.22 + 0.05 * wave(t, 2.4), 0.30);
            p.feet[0] = vec3(0.02, 0.02, 0.03);
            p.head_roll = 0.16 + 0.10 * wave(t, 1.2);
            p.roll = 0.16 * wave(t, 1.2);
            p.ear_pitch = flutter(1.6);
            p.mouth = 0.6;
        }
        WIGGLE => {
            let p = &mut a.posture;
            p.lift = 0.05;
            p.tuck = 0.6;
            swim(p, 1.1, 0.62);
            p.mouth = bump(t, 0.8, 2.2);
            p.ear_pitch = flutter(2.2);
            a.eyes = if (0.8..2.2).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Hide => {
            plunge(c, a, 0.40);
            let p = &mut a.posture;
            p.bend_pitch = -0.3 * bump(t, 0.6, 0.9) + 0.4 * ramp(t, 0.8, 1.1);
            p.tail_curl = -0.12 * ramp(t, 0.8, 1.2);
            p.tail_yaw = 0.5 * wave(t, 4.0) * ramp(t, 0.9, 1.0);
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.ear_pitch = flutter(3.0);
            a.posture.mouth = 0.5;
        }
        _ => {
            let p = &mut a.posture;
            p.lift = 0.20 + 0.04 * wave(t, 0.8);
            p.tuck = 1.0;
            p.pitch = -0.72;
            p.feet[0] = vec3(0.03, 0.08, 0.10 + 0.06 * wave(t, 1.8));
            p.feet[1] = vec3(0.03, -0.08, 0.10 - 0.06 * wave(t, 1.8));
            p.ear_pitch = flutter(2.5);
            p.head_roll = 0.2 * wave(t, 0.9);
            p.tail_sway = 0.16 * wave(t, 0.9);
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
        }
    }
}
