use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.215, 0.0, 0.285),
            waist: vec3(-0.03, 0.0, 0.325),
            neck: vec3(0.150, 0.0, 0.315),
            atlas: vec3(0.205, 0.0, 0.390),
            jaw: vec3(0.30, 0.0, 0.415),
            vertebrae: [7, 13, 6, 4, 30],
        },
        thorax: [vec3(0.095, 0.0, 0.255), vec3(0.150, 0.118, 0.126)],
        belly: [vec3(-0.05, 0.0, 0.255), vec3(0.185, 0.140, 0.140)],
        rump: [vec3(-0.195, 0.0, 0.240), vec3(0.165, 0.158, 0.155)],
        throat: [0.105, 0.108],
        head: [vec3(0.240, 0.0, 0.480), vec3(0.190, 0.180, 0.155)],
        ear: vec3(0.170, 0.115, 0.590),
        tail_from: vec3(-0.340, 0.0, 0.205),
        tail_to: vec3(-1.040, -0.200, 0.205),
        tail_rest: vec2(-0.16, 0.13),
        fore: Limb::new(
            vec3(0.11, 0.064, 0.30),
            vec3(0.155, 0.068, 0.0),
            [0.6, 0.9, 0.9, 0.35],
            0.90,
            72.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.205, 0.086, 0.25),
            vec3(-0.125, 0.106, 0.0),
            [0.0, 0.95, 1.05, 0.75],
            0.64,
            22.0,
            0.0,
            vec3(1.0, 0.2, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.060, 0.050, 0.040, 0.037],
            paw: vec3(0.050, 0.040, 0.033),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.108, 0.068, 0.042, 0.038],
            paw: vec3(0.064, 0.043, 0.033),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    bare_paws(&mut p, Paint::Accent);
    p.push(cone(
        HEAD,
        [vec3(0.350, 0.0, 0.440), vec3(0.500, 0.0, 0.420)],
        [0.098, 0.050],
        Paint::Light,
        0.06,
    ));
    p.push(ball(JAW, vec3(0.385, 0.0, 0.378), vec3(0.066, 0.052, 0.030), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.270, 0.100, 0.430), vec3(0.120, 0.095, 0.085), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        let turn = vec3(-16.0 * s, -10.0, 26.0 * s);
        tilted(b, vec3(0.150, 0.165 * s, 0.640), vec3(0.034, 0.078, 0.086), turn, Paint::Fur, 0.012)
    });
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        let turn = vec3(-16.0 * s, -10.0, 26.0 * s);
        tilted(b, vec3(0.170, 0.172 * s, 0.642), vec3(0.028, 0.052, 0.060), turn, Paint::Accent, 0.012)
    });
    f.tail_parts([0.050, 0.046, 0.042, 0.038, 0.034, 0.030], [Paint::Accent; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 44.0,
                eye_el: 9.0,
                eye_size: vec2(0.026, 0.031),
                nose_el: -7.0,
                nose_size: vec3(0.014, 0.018, 0.013),
                mouth: Mouth::Whisker,
                mouth_el: -16.5,
                cheek: vec2(58.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, Stride { froude: 1.3, ..BOUND }],
                brisk: 1.12,
                lift: 0.075,
                supple: 0.9,
                sway: 0.03,
                max_speed: 3.5,
                max_turn: 5.0,
                thrust: 13.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.15, floppy: 0.3 },
            voice_hz: 1050.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("hooded", [0x8F8AA6, 0xFFFAF5, 0x6F6A88, 0xF8BDBF], Pattern::Hooded),
    coat("dove", [0xD3CEDC, 0xFAF7FC, 0xB0A8C0, 0xF7C0C8], Pattern::Countershade),
    coat("champagne", [0xF6E0CC, 0xFFFAF3, 0xDDBDA4, 0xFAC0BC], Pattern::Plain),
    coat("caramel", [0xE2AE84, 0xFFF7EB, 0xBE8864, 0xF7B8AE], Pattern::Hooded),
    coat("agouti", [0xBFA392, 0xF6EADF, 0x96796E, 0xF2B4AE], Pattern::Countershade),
];

const BRUX: Mood = Mood::Trick(0);
const WASH: Mood = Mood::Trick(1);
const FLOP: Mood = Mood::Trick(2);
const TREAT: Mood = Mood::Trick(3);
const LOOKOUT: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Rat",
    ground: "#e3b7d6",
    grip: Grip::Belly,
    den: Den { kind: Kind::Box, wide: 0.35 },
    moves: &[
        Move::new(BRUX, "Grind its teeth and boggle", 4.4).heard(Sound::Happy).seen(0.5),
        Move::new(WASH, "Wash behind its ears", 4.2).seen(0.5),
        Move::new(FLOP, "Melt into a puddle", 5.0).seen(0.85),
        Move::new(TREAT, "Eat a blueberry", 5.0).seen(0.45),
        Move::new(LOOKOUT, "Stand up and look", 3.6).seen(0.7),
        Move::new(Mood::Play, "Popcorn", 1.9).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Nap, "Doze on its side", f32::INFINITY).seen(1.05),
        Move::new(Mood::Happy, "Lean into a scratch", 3.4).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn upright() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.66,
        bend_pitch: -0.62,
        neck: 0.28,
        flat: [0.0, 0.8],
        tail_drop: 1.0,
        tail_pitch: 0.30,
        tail_yaw: 0.30,
        tail_sway: 0.26,
        feet: [
            vec3(-0.05, -0.022, 0.255),
            vec3(-0.05, 0.022, 0.255),
            vec3(0.09, 0.020, 0.0),
            vec3(0.09, -0.020, 0.0),
        ],
        ..Posture::STAND
    }
}

fn trailing(p: &mut Posture, t: f32) {
    p.tail_drop = 1.0;
    p.tail_pitch = -0.10;
    p.tail_yaw = 0.55;
    p.tail_sway = 0.30 + 0.05 * wave(t, 0.3);
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let whiskers = 0.030 * wave(t, 6.5) * sometimes(t, 0.27, -0.2);
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(4) { upright() } else { loaf() };
            let p = &mut a.posture;
            if p.pitch == 0.0 {
                trailing(p, t);
                p.bend_yaw = 0.18;
            }
            p.head_pitch = 0.02 + whiskers;
            p.head_yaw = 0.25 * sometimes(t, 0.11, 0.4);
            p.look = 0.7;
            p.ear_spread = [0.3 * flick(t, 3.9, 0.0), 0.3 * flick(t, 5.7, 1.7)];
        }
        BRUX => {
            a.posture = loaf();
            let p = &mut a.posture;
            trailing(p, t);
            let grind = hold(t, [0.3, 0.6, 3.9, 4.2]);
            let boggle = hold(t, [1.5, 1.8, 3.5, 3.8]);
            p.mouth = (0.16 + 0.16 * wave(t, 8.0)) * grind;
            p.head_pitch = -0.06 + 0.030 * wave(t, 8.0) * grind;
            p.head_roll = 0.10 * wave(t, 0.5) * grind + 0.035 * wave(t, 11.0) * boggle;
            p.stretch = 0.97 + 0.012 * wave(t, 11.0) * boggle;
            p.ear_pitch = [-0.30 * grind; 2];
            p.look = 0.3;
            a.eyes = match () {
                _ if boggle > 0.5 && (t * 3.0).fract() < 0.5 => Eyes::Open,
                _ if grind > 0.5 => Eyes::Happy,
                _ => Eyes::Open,
            };
            a.snap = 2.8;
        }
        WASH => {
            a.posture = upright();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.4, 3.6, 4.0]);
            let rub = wave(t, 2.0);
            let ear = hold(t, [1.4, 1.7, 3.3, 3.6]);
            let near = if t < 2.5 { 1.0 } else { -1.0 };
            let up = 0.36 + 0.05 * rub;
            p.feet[0] = vec3(0.10, 0.0, 0.255 + (up - 0.255) * go);
            p.feet[1] = vec3(0.10, 0.0, 0.255 + (up - 0.255) * go);
            let paw = usize::from(near < 0.0);
            p.feet[paw] += vec3(-0.07, 0.05 * near, 0.13 + 0.03 * rub) * ear;
            p.head_pitch = (0.16 + 0.12 * rub) * go;
            p.head_roll = -0.26 * near * ear;
            p.ear_pitch[paw] = (-0.45 + 0.25 * rub) * ear;
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.8;
        }
        FLOP => {
            a.posture = loaf();
            let p = &mut a.posture;
            let melt = ramp(t, 0.2, 1.1);
            trailing(p, t);
            p.stretch = 1.0 - 0.26 * melt + 0.012 * wave(t, 0.7) * melt;
            p.feet = [
                vec3(0.12, 0.05, 0.0) * melt,
                vec3(0.12, -0.05, 0.0) * melt,
                vec3(-0.12, 0.05, 0.0) * melt,
                vec3(-0.12, -0.05, 0.0) * melt,
            ];
            p.neck = 0.35 * melt;
            p.head_pitch = 0.20 * melt;
            p.head_roll = 0.22 * melt;
            p.ear_pitch = [-0.55 * melt, -0.35 * melt];
            p.look = 0.3 * (1.0 - melt);
            a.eyes = if t > 1.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 0.9;
        }
        TREAT => {
            a.posture = upright();
            let p = &mut a.posture;
            let bite = wave(t, 4.2) * hold(t, [0.5, 0.7, 4.3, 4.6]);
            p.prop = hold(t, [0.0, 0.3, 4.6, 4.9]);
            p.feet[0] = vec3(0.150, -0.014, 0.330 + 0.008 * bite);
            p.feet[1] = vec3(0.150, 0.014, 0.330 + 0.008 * bite);
            p.head_pitch = 0.10 + 0.05 * bite;
            p.head_roll = 0.12 * wave(t, 0.3);
            p.mouth = 0.4 * bite.max(0.0);
            p.look = 0.0;
            a.eyes = if (1.8..4.0).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.8;
        }
        LOOKOUT => {
            a.posture = upright();
            let p = &mut a.posture;
            let tall = hold(t, [0.1, 0.5, 2.9, 3.4]);
            p.pitch -= 0.20 * tall;
            p.tail_pitch += 0.20 * tall;
            p.stretch = 1.0 + 0.07 * tall;
            p.head_yaw = 0.65 * (sometimes(t, 0.32, 0.3) - sometimes(t + 1.5, 0.32, 0.3)) * tall;
            p.head_pitch = -0.16 * tall + 0.05 * wave(t, 5.0) * tall;
            p.ear_pitch = [0.2 * tall; 2];
            p.look = 0.2;
            a.snap = 1.6;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let hops = [(0.10, 0.52, 1.0), (0.58, 1.02, -1.0), (1.08, 1.56, 1.0)];
            for (from, to, side) in hops {
                let up = bump(t, from, to);
                p.lift += 0.30 * up;
                p.tuck = p.tuck.max((up * 3.0).min(1.0));
                p.bend_yaw += 0.60 * side * up;
                p.twist += 0.45 * side * up;
                p.roll += 0.22 * side * up;
                p.head_yaw -= 0.30 * side * up;
                p.pitch -= 0.25 * wave((t - from).clamp(0.0, to - from), 1.0 / (to - from));
                p.tail_yaw -= 0.8 * side * up;
            }
            p.yaw = 0.9 * bump(t, 0.10, 1.56);
            p.stretch = 1.0 + 0.05 * p.lift;
            p.ear_pitch = [-1.4 * p.lift; 2];
            p.look = 0.0;
            a.eyes = if (0.1..1.6).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        Mood::Nap => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = -1.05;
            p.bend_yaw = -0.35;
            p.bend_pitch = 0.40;
            p.stretch = 0.95;
            p.head_roll = 0.28;
            p.head_pitch = 0.22;
            p.tail_yaw = -0.35;
            p.tail_pitch = -0.55;
            p.tail_curl = -0.30;
            p.ear_pitch = [-0.5; 2];
            p.feet[2].x = 0.03 + 0.02 * wave(t, 2.5) * sometimes(t, 0.09, 0.7);
            p.feet[3].x = 0.05;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let peer = hold(t, [0.15, 0.40, 0.62, 0.72]);
            let over = ramp(t, 0.74, 1.18);
            p.den = hold(t, [0.0, 0.40, 1.80, 2.12]);
            p.lift = 0.30 * hold(t, [0.0, 0.30, 0.68, 0.78]) + 0.42 * bump(t, 0.72, 1.24);
            p.tuck = hold(t, [0.0, 0.2, 0.66, 0.74]).max(ramp(t, 0.72, 0.80));
            p.pitch = -0.30 * peer - 0.35 * bump(t, 0.72, 0.98) + 1.40 * over;
            p.head_yaw = 0.45 * wave(t, 2.4) * peer;
            p.head_pitch = 1.25 * over;
            p.bend_pitch = 0.30 * over;
            p.sink = 0.10 * ramp(t, 1.05, 1.22) + (c.tall + 0.75) * ramp(t, 1.22, 1.66);
            p.tail_pitch = 0.9 * over;
            p.tail_sway = 0.35 * wave(t, 3.0) * over;
            p.look = 1.0 - ramp(t, 0.5, 0.7);
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.sink -= 0.18 * hold(t, [0.2, 0.45, 1.1, 1.2]);
            p.head_pitch = 0.07 * wave(t, 5.0) * hold(t, [0.45, 0.55, 1.0, 1.1]);
        }
        _ => {
            a.posture = loaf();
            let p = &mut a.posture;
            trailing(p, t);
            let lean = hold(t, [0.1, 0.5, 2.9, 3.3]);
            let kick = wave(t, 6.5) * sometimes(t, 0.6, 0.0);
            p.roll = -0.24 * lean;
            p.bend_yaw = 0.30 * lean;
            p.head_roll = -0.42 * lean + 0.04 * kick;
            p.head_pitch = -0.20 * lean;
            p.feet[2] += vec3(0.03 * kick, 0.05, 0.07 + 0.03 * kick) * lean;
            p.ear_pitch = [-0.6 * lean, -0.2 * lean];
            p.mouth = 0.45 * lean;
            p.look = 0.0;
            a.eyes = Eyes::Happy;
            a.snap = 1.8;
        }
    }
}
