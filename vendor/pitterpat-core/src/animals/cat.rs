use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.17, 0.0, 0.350),
            waist: vec3(0.0, 0.0, 0.350),
            neck: vec3(0.155, 0.0, 0.385),
            atlas: vec3(0.215, 0.0, 0.485),
            jaw: vec3(0.27, 0.0, 0.530),
            vertebrae: [7, 13, 7, 3, 21],
        },
        thorax: [vec3(0.095, 0.0, 0.305), vec3(0.155, 0.128, 0.138)],
        belly: [vec3(-0.05, 0.0, 0.300), vec3(0.155, 0.130, 0.128)],
        rump: [vec3(-0.180, 0.0, 0.310), vec3(0.140, 0.136, 0.138)],
        throat: [0.120, 0.130],
        head: [vec3(0.255, 0.0, 0.610), vec3(0.205, 0.255, 0.205)],
        ear: vec3(0.235, 0.150, 0.755),
        tail_from: vec3(-0.285, 0.0, 0.375),
        tail_to: vec3(-0.755, 0.0, 0.375),
        tail_rest: vec2(1.0, 0.12),
        fore: Limb::new(
            vec3(0.11, 0.072, 0.38),
            vec3(0.150, 0.078, 0.0),
            [0.7, 1.0, 0.98, 0.5],
            0.90,
            78.0,
            25.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.19, 0.072, 0.31),
            vec3(-0.185, 0.088, 0.0),
            [0.0, 1.0, 1.05, 0.8],
            0.80,
            62.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.074, 0.060, 0.050, 0.046],
            paw: vec3(0.060, 0.052, 0.040),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.098, 0.066, 0.046, 0.044],
            paw: vec3(0.064, 0.052, 0.040),
            toes: 0.016,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.430, 0.040 * s, 0.548), vec3(0.052, 0.060, 0.046), Paint::Light, 0.03)
    });
    cheeks(&mut p, vec3(0.275, 0.135, 0.545), vec3(0.120, 0.115, 0.100), Paint::Fur);
    p.push(ball(JAW, vec3(0.395, 0.0, 0.505), vec3(0.055, 0.060, 0.036), Paint::Light, 0.03));
    pointed_ears(&mut p, vec3(0.235, 0.150, 0.745), vec3(0.225, 0.205, 0.905), [0.098, 0.026]);
    f.tail_parts([0.044, 0.043, 0.042, 0.042, 0.042, 0.042], [Paint::Fur; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 33.0,
                eye_el: -4.0,
                eye_size: vec2(0.034, 0.042),
                nose_el: -11.0,
                nose_size: vec3(0.014, 0.019, 0.013),
                mouth: Mouth::Whisker,
                mouth_el: -17.5,
                cheek: vec2(52.0, -20.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, GALLOP],
                lift: 0.085,
                max_speed: 4.0,
                max_turn: 5.0,
                thrust: 14.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.15, floppy: 0.3 },
            voice_hz: 620.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("ginger", [0xFBC58F, 0xFFF6E8, 0xEFA063, 0xFFF6E8], Pattern::Tabby),
    coat("tuxedo", [0x34303E, 0xFFFDFA, 0x24212D, 0xFFFDFA], Pattern::Tuxedo),
    coat("black", [0x34303E, 0x4A4557, 0x24212D, 0x4A4557], Pattern::Plain),
    coat("calico", [0xFFF8EF, 0xFFFFFF, 0x8E7C88, 0xF8BD8A], Pattern::Patches),
    coat("siamese", [0xFAEEDD, 0xFFF9EF, 0xA58579, 0xA58579], Pattern::Points),
    coat("smoke", [0xC2CADF, 0xF4F6FB, 0x98A3C2, 0xF4F6FB], Pattern::Tabby),
    coat("midnight", [0x6B6690, 0x8A85AE, 0x524E74, 0x8A85AE], Pattern::Plain),
    coat("lilac", [0xDCCDF0, 0xF9F4FF, 0xBBA6DC, 0xF9F4FF], Pattern::Tabby),
];

const LOAF: Mood = Mood::Trick(0);
const SHRIMP: Mood = Mood::Trick(1);
const BISCUITS: Mood = Mood::Trick(2);
const WASH: Mood = Mood::Trick(3);
const STRETCH: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Cat",
    ground: "#7fc4d6",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Box, wide: 0.30 },
    moves: &[
        Move::new(LOAF, "Loaf", 7.0).seen(1.0),
        Move::new(SHRIMP, "Curl into a shrimp", 6.0).seen(1.35),
        Move::new(BISCUITS, "Make biscuits", 5.0).heard(Sound::Happy).seen(1.0),
        Move::new(Mood::Nap, "Curl up and sleep", f32::INFINITY).seen(0.9),
        Move::new(Mood::Play, "Bat the cursor", 1.7).heard(Sound::Play).seen(0.8),
        Move::new(WASH, "Wash its face", 3.4).seen(0.5),
        Move::new(STRETCH, "Have a big stretch", 2.8).heard(Sound::Yawn).seen(1.25),
        Move::new(Mood::Happy, "Purr", 3.4).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn wrapped(p: &mut Posture, t: f32) {
    p.tail_drop = 1.0;
    p.tail_yaw = 1.40;
    p.tail_sway = 0.30 + 0.05 * wave(t, 0.35);
    p.ear_spread = [0.25 * flick(t, 3.7, 0.0), 0.25 * flick(t, 5.3, 1.1)];
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(2) { sit() } else { loaf() };
            wrapped(&mut a.posture, t);
        }
        LOAF => {
            a.posture = loaf();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            p.stretch = 1.02 + 0.012 * wave(t, 0.5);
            p.head_pitch = -0.06;
            p.look = 0.5;
            if hold(t, [1.4, 1.6, 2.7, 2.9]) + hold(t, [4.2, 4.4, 6.2, 6.4]) > 0.5 {
                a.eyes = Eyes::Asleep;
            }
        }
        SHRIMP => {
            a.posture = on_back();
            let p = &mut a.posture;
            let wriggle = wave(t, 0.45);
            p.roll = PI + 0.38 + 0.12 * wriggle;
            p.bend_pitch = 0.45;
            p.bend_yaw = 1.05 + 0.15 * wriggle;
            p.head_pitch = 0.55;
            p.head_yaw = -1.25;
            p.head_roll = 0.10 * wriggle;
            p.tail_curl = 0.10;
            p.tail_yaw = -0.5;
            p.tail_sway = -0.28;
            p.feet[0] = vec3(-0.02, -0.02, 0.15 + 0.02 * wave(t, 0.9));
            p.feet[1] = vec3(0.01, 0.02, 0.12 - 0.02 * wave(t, 0.9));
            a.eyes = if t > 1.2 { Eyes::Happy } else { Eyes::Open };
        }
        BISCUITS => {
            a.posture = loaf();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            let knead = wave(t, 1.1);
            p.feet[0] = vec3(0.11 + 0.02 * knead, 0.01, 0.055 * knead.max(0.0));
            p.feet[1] = vec3(0.11 - 0.02 * knead, -0.01, 0.055 * (-knead).max(0.0));
            p.pitch = -0.10;
            p.roll = 0.05 * knead;
            p.twist = 0.10 * knead;
            p.head_roll = -0.06 * knead;
            p.head_pitch = 0.06;
            p.look = 0.2;
            a.eyes = Eyes::Happy;
        }
        Mood::Nap => a.posture = curl(),
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = 1.0 - ramp(t, 0.55, 0.7);
            p.pitch = 0.22 * crouch;
            p.lift = -0.055 * crouch;
            p.twist = 0.16 * wave(t, 4.0) * crouch;
            p.bend_yaw = 0.16 * wave(t, 4.0) * crouch;
            p.tail_yaw = 0.5 * wave(t, 3.0) * crouch;
            p.tail_drop = 0.5 * crouch;
            p.ear_pitch = [0.25; 2];
            for (i, start) in [0.62, 0.92, 1.22].into_iter().enumerate() {
                let s = bump(t, start, start + 0.30);
                if s > 0.0 {
                    let paw = i % 2;
                    let turn = if paw == 0 { 1.0 } else { -1.0 };
                    p.feet[paw] = c.aim * s + Vec3::Z * 0.10 * s;
                    p.pitch = -0.22 * s;
                    p.roll = -0.12 * turn * s;
                    p.twist = -0.18 * turn * s;
                    p.head_roll = 0.16 * turn * s;
                }
            }
            a.snap = 2.6;
        }
        WASH => {
            a.posture = sit();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            let up = hold(t, [0.1, 0.4, 2.9, 3.3]);
            let rub = wave(t, 1.5);
            p.feet[1] = vec3(0.17, 0.04, 0.42 + 0.06 * rub) * up;
            p.head_pitch = (0.10 + 0.16 * rub) * up;
            p.head_roll = 0.28 * up;
            p.head_yaw = -0.16 * up;
            p.look = 1.0 - up;
            p.tongue = 0.45 * up * f32::from(u8::from(rub > 0.0));
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        STRETCH => {
            let p = &mut a.posture;
            stretch_out(p, hold(t, [0.0, 0.5, 1.3, 1.7]));
            let arch = hold(t, [1.5, 1.9, 2.2, 2.7]);
            p.bend_pitch += 0.55 * arch;
            p.lift += 0.05 * arch;
            p.tail_curl = 0.1;
            p.mouth = bump(t, 0.3, 1.4);
            p.look = 0.0;
            a.eyes = if (0.3..1.6).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.45, 0.65, 0.75, 0.82]);
            let in_air = ramp(t, 0.78, 0.86);
            p.den = hold(t, [0.0, 0.40, 1.80, 2.12]);
            p.lift = 0.48 * bump(t, 0.78, 1.28) + 0.34 * hold(t, [0.0, 0.3, 0.7, 0.8]) - 0.06 * crouch;
            p.twist = 0.12 * wave(t, 5.0) * crouch;
            p.tuck = in_air.max(hold(t, [0.0, 0.2, 0.7, 0.8]));
            p.pitch = -0.4 * bump(t, 0.75, 1.0) - 0.9 * ramp(t, 1.0, 1.2);
            p.sink = 0.16 * ramp(t, 1.05, 1.25) + (c.tall + 0.7) * ramp(t, 1.45, 1.78);
            p.look = 1.0 - in_air;
            p.ear_pitch = [-0.5 * bump(t, 1.4, 1.8); 2];
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.sink -= 0.22 * hold(t, [0.2, 0.45, 1.1, 1.2]);
        }
        _ => {
            a.posture = sit();
            wrapped(&mut a.posture, t);
            let p = &mut a.posture;
            p.head_pitch = -0.18;
            p.head_roll = 0.22 * wave(t, 0.6);
            p.head_yaw = 0.18 * wave(t, 0.3);
            p.look = 0.4;
            p.stretch = 1.0 + 0.008 * wave(t, 13.0);
            a.eyes = Eyes::Happy;
        }
    }
}
