use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.115, 0.0, 0.240),
            waist: vec3(-0.01, 0.0, 0.265),
            neck: vec3(0.090, 0.0, 0.265),
            atlas: vec3(0.125, 0.0, 0.335),
            jaw: vec3(0.19, 0.0, 0.365),
            vertebrae: [7, 13, 6, 4, 28],
        },
        thorax: [vec3(0.055, 0.0, 0.215), vec3(0.110, 0.102, 0.108)],
        belly: [vec3(-0.03, 0.0, 0.215), vec3(0.135, 0.126, 0.124)],
        rump: [vec3(-0.105, 0.0, 0.205), vec3(0.132, 0.136, 0.136)],
        throat: [0.088, 0.090],
        head: [vec3(0.160, 0.0, 0.435), vec3(0.168, 0.192, 0.156)],
        ear: vec3(0.105, 0.115, 0.545),
        tail_from: vec3(-0.225, 0.0, 0.205),
        tail_to: vec3(-0.840, -0.170, 0.205),
        tail_rest: vec2(0.0, 0.30),
        fore: Limb::new(
            vec3(0.07, 0.050, 0.25),
            vec3(0.108, 0.054, 0.0),
            [0.6, 0.9, 0.9, 0.35],
            0.90,
            72.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.115, 0.072, 0.21),
            vec3(-0.045, 0.090, 0.0),
            [0.0, 0.9, 1.05, 0.75],
            0.62,
            20.0,
            0.0,
            vec3(1.0, 0.2, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.050, 0.042, 0.034, 0.032],
            paw: vec3(0.044, 0.036, 0.030),
            toes: 0.010,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.066, 0.056, 0.034, 0.032],
            paw: vec3(0.054, 0.038, 0.030),
            toes: 0.010,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    bare_paws(&mut p, Paint::Accent);
    p.push(cone(
        HEAD,
        [vec3(0.250, 0.0, 0.405), vec3(0.378, 0.0, 0.392)],
        [0.086, 0.036],
        Paint::Light,
        0.05,
    ));
    p.push(ball(JAW, vec3(0.290, 0.0, 0.352), vec3(0.052, 0.044, 0.028), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.185, 0.105, 0.392), vec3(0.105, 0.100, 0.084), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        tilted(
            b,
            vec3(0.090, 0.180 * s, 0.620),
            vec3(0.036, 0.128, 0.124),
            vec3(0.0, -8.0, 14.0 * s),
            Paint::Fur,
            0.012,
        )
    });
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        tilted(
            b,
            vec3(0.112, 0.184 * s, 0.622),
            vec3(0.030, 0.094, 0.090),
            vec3(0.0, -8.0, 14.0 * s),
            Paint::Accent,
            0.012,
        )
    });
    p.push(ball(LUMBAR, vec3(-0.020, 0.0, 0.188), vec3(0.150, 0.100, 0.118), Paint::Light, 0.05));
    f.tail_parts([0.036, 0.034, 0.032, 0.030, 0.028, 0.026], [Paint::Accent; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 40.0,
                eye_el: 3.0,
                eye_size: vec2(0.027, 0.032),
                nose_el: -8.0,
                nose_size: vec3(0.013, 0.016, 0.012),
                mouth: Mouth::Whisker,
                mouth_el: -24.0,
                cheek: vec2(56.0, -17.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, BOUND],
                brisk: 1.25,
                lift: 0.070,
                supple: 0.9,
                max_speed: 3.3,
                max_turn: 5.6,
                thrust: 15.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.5, wag: 0.2, floppy: 0.35 },
            voice_hz: 1250.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("field", [0xC9BFC6, 0xFBF5F2, 0xA397A6, 0xFBC3C8], Pattern::Countershade),
    coat("snow", [0xFFFBF9, 0xFFFFFF, 0xEBD8DA, 0xFCC2CB], Pattern::Plain),
    coat("fawn", [0xF0C79E, 0xFFF5E6, 0xD3A077, 0xFBBFB8], Pattern::Countershade),
    coat("harvest", [0xE8AD80, 0xFFF9F0, 0xC0835E, 0xF6B5AC], Pattern::Socks),
    coat("blueberry", [0xA9B4D6, 0xEFF2FC, 0x8490BC, 0xF3B9CC], Pattern::Countershade),
];

const WASH: Mood = Mood::Trick(0);
const SNIFF: Mood = Mood::Trick(1);
const NIBBLE: Mood = Mood::Trick(2);
const FREEZE: Mood = Mood::Trick(3);
const TAIL_WASH: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Mouse",
    ground: "#c3aee6",
    grip: Grip::Cling,
    den: Den { kind: Kind::Burrow, wide: 0.22 },
    moves: &[
        Move::new(WASH, "Wash its face", 4.0).seen(0.45),
        Move::new(SNIFF, "Stand up and sniff", 3.6).seen(0.7),
        Move::new(NIBBLE, "Nibble some cheese", 5.0).seen(0.45),
        Move::new(TAIL_WASH, "Clean its tail", 4.2).seen(0.9),
        Move::new(FREEZE, "Freeze and dart", 2.8).heard(Sound::Call).seen(1.1),
        Move::new(Mood::Play, "Chase its tail", 1.7).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Curl up in its tail", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Squeak with joy", 3.0).heard(Sound::Happy).seen(0.4),
    ],
    perform,
};

fn upright() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.56,
        bend_pitch: -0.72,
        neck: 0.30,
        flat: [0.0, 0.8],
        tail_drop: 1.0,
        tail_pitch: 0.16,
        tail_yaw: 0.35,
        tail_sway: 0.34,
        feet: [
            vec3(-0.03, -0.018, 0.215),
            vec3(-0.03, 0.018, 0.215),
            vec3(0.09, 0.020, 0.0),
            vec3(0.09, -0.020, 0.0),
        ],
        ..Posture::STAND
    }
}

fn wrapped(p: &mut Posture, t: f32) {
    p.tail_drop = 1.0;
    p.tail_yaw = 0.75;
    p.tail_sway = 0.42 + 0.05 * wave(t, 0.4);
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let sniff = 0.035 * wave(t, 6.0) * sometimes(t, 0.31, -0.3);
    let listen = |p: &mut Posture| {
        p.ear_spread = [0.35 * flick(t, 2.9, 0.0), 0.35 * flick(t, 4.3, 1.3)];
        p.ear_pitch = [0.25 * sometimes(t, 0.13, 0.2), 0.25 * sometimes(t, 0.19, 0.4)];
    };
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(3) { upright() } else { loaf() };
            let p = &mut a.posture;
            if p.pitch == 0.0 {
                wrapped(p, t);
            }
            listen(p);
            p.head_pitch = -0.06 + sniff;
            p.look = 0.8;
        }
        WASH => {
            a.posture = upright();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.35, 3.4, 3.8]);
            let rub = wave(t, 2.6);
            let ears = hold(t, [1.7, 1.9, 3.1, 3.3]);
            let high = 0.32 + 0.05 * rub + 0.10 * ears;
            p.feet[0] = vec3(0.09 - 0.03 * ears, -0.010 + 0.04 * ears, 0.215 + (high - 0.215) * go);
            p.feet[1] = vec3(0.09 - 0.03 * ears, 0.010 - 0.04 * ears, 0.215 + (high - 0.215) * go);
            p.head_pitch = (0.22 + 0.12 * rub + 0.14 * ears) * go;
            p.head_roll = 0.10 * wave(t, 0.65) * go;
            p.ear_pitch = [-0.45 * ears * (0.6 + 0.4 * rub); 2];
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.8;
        }
        SNIFF => {
            a.posture = upright();
            let p = &mut a.posture;
            let tall = hold(t, [0.1, 0.5, 3.0, 3.4]);
            p.pitch -= 0.20 * tall;
            p.tail_pitch += 0.20 * tall;
            p.stretch = 1.0 + 0.08 * tall;
            p.head_pitch = -0.30 * tall + 0.07 * wave(t, 5.0) * tall;
            p.head_yaw = 0.5 * wave(t, 0.42) * tall;
            p.head_roll = 0.10 * wave(t, 0.8) * tall;
            p.look = 0.1;
            p.ear_pitch = [0.15; 2];
            listen(p);
            a.snap = 1.6;
        }
        NIBBLE => {
            a.posture = upright();
            let p = &mut a.posture;
            let bite = wave(t, 5.0) * hold(t, [0.5, 0.7, 4.3, 4.6]);
            p.prop = hold(t, [0.0, 0.3, 4.6, 4.9]);
            p.feet[0] = vec3(0.115, -0.014, 0.285 + 0.008 * bite);
            p.feet[1] = vec3(0.115, 0.014, 0.285 + 0.008 * bite);
            p.head_pitch = 0.12 + 0.04 * bite;
            p.head_roll = 0.12 * wave(t, 0.35);
            p.look = 0.0;
            p.mouth = 0.35 * bite.max(0.0);
            p.ear_spread = [0.10 * bite, -0.10 * bite];
            a.eyes = if (2.2..4.0).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.8;
        }
        TAIL_WASH => {
            a.posture = upright();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.6, 3.4, 4.0]);
            let comb = wave(t, 1.6);
            p.bend_yaw = -0.45 * go;
            p.head_yaw = -0.30 * go;
            p.head_pitch = (0.42 + 0.10 * comb) * go;
            p.tail_yaw = 0.35 + 0.95 * go;
            p.tail_sway = 0.34 + 0.14 * go;
            p.tail_curl = 0.10 * go;
            p.feet[0] = vec3(0.06, -0.06, 0.16 + 0.05 * comb);
            p.feet[1] = vec3(0.06, -0.04, 0.16 - 0.05 * comb);
            p.tongue = 0.4 * go * f32::from(u8::from(comb > 0.0));
            p.look = 1.0 - go;
            a.eyes = if go > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        FREEZE => {
            let p = &mut a.posture;
            let dash = hold(t, [0.90, 0.98, 1.22, 1.32]) + hold(t, [1.90, 1.98, 2.18, 2.28]);
            let still = 1.0 - dash;
            p.pitch = -0.06 * still + 0.05 * dash;
            p.lift = -0.030 * still + 0.02 * dash;
            p.stretch = 1.0 - 0.05 * still;
            p.head_pitch = -0.10 * still + 0.012 * wave(t, 9.0) * still;
            p.ear_pitch = [0.22 * still - 0.5 * dash; 2];
            p.look = 0.4 * still;
            p.tail_drop = still;
            p.tail_pitch = 0.05 * still + 0.15 * dash;
            p.bend_pitch = 0.18 * wave(t, 6.0) * dash;
            paddle(p, t, 6.0, 0.075 * dash);
            for (i, f) in p.feet.iter_mut().enumerate() {
                f.z = 0.05 * (t * 6.0 * TAU + i as f32 * 1.3).cos().max(0.0) * dash;
            }
            a.drift = 1.5 * dash;
            a.scatter = (dash > 0.6).then_some(Glyph::Dust);
            a.snap = 3.6;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let spin = ramp(t, 0.08, 1.30);
            let busy = hold(t, [0.0, 0.15, 1.15, 1.35]);
            p.yaw = 2.0 * TAU * spin;
            p.bend_yaw = 0.75 * busy;
            p.head_yaw = 0.45 * busy;
            p.tail_yaw = -0.95 * busy;
            p.tail_sway = -0.30 * busy;
            p.tail_drop = 0.7 * busy;
            p.roll = -0.14 * busy;
            p.lift = 0.05 * wave(t, 4.0).abs() * busy + 0.20 * bump(t, 1.28, 1.60);
            p.tuck = hold(t, [1.28, 1.34, 1.50, 1.60]);
            paddle(p, t, 5.0, 0.05 * busy);
            p.look = 1.0 - busy;
            p.ear_pitch = [-0.5 * busy; 2];
            a.eyes = if t > 0.2 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            p.stretch = 0.94;
            p.tail_yaw = 1.10;
            p.tail_sway = 0.50;
            p.ear_pitch = [-0.75, -0.6];
            p.head_pitch = 0.26 + 0.02 * wave(t, 3.0) * sometimes(t, 0.10, 0.7);
        }
        Mood::Hide => {
            burrow(c, a);
            let p = &mut a.posture;
            let peek = hold(t, [1.05, 1.12, 1.14, 1.2]);
            p.ear_pitch = [-0.7 * ramp(t, 1.1, 1.3); 2];
            p.head_yaw = 0.5 * peek;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.head_pitch = 0.08 * wave(t, 5.0) * hold(t, [0.4, 0.5, 1.0, 1.1]);
            p.ear_pitch = [0.2; 2];
        }
        _ => {
            a.posture = upright();
            let p = &mut a.posture;
            let hop = wave(t, 2.4).max(0.0);
            p.lift = 0.07 * hop;
            p.tuck = 0.7 * hop;
            p.stretch = 1.0 + 0.05 * hop;
            p.head_pitch = -0.16;
            p.head_roll = 0.16 * wave(t, 1.2);
            p.feet[0].z += 0.07 + 0.04 * wave(t, 4.8);
            p.feet[1].z += 0.07 - 0.04 * wave(t, 4.8);
            p.ear_pitch = [-0.25 * hop; 2];
            p.tail_sway = 0.35 * wave(t, 1.2);
            p.mouth = 0.55;
            p.look = 0.0;
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
