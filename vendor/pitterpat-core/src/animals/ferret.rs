use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.245, 0.0, 0.245),
            waist: vec3(-0.060, 0.0, 0.260),
            neck: vec3(0.140, 0.0, 0.270),
            atlas: vec3(0.235, 0.0, 0.400),
            jaw: vec3(0.31, 0.0, 0.420),
            vertebrae: [7, 15, 5, 3, 18],
        },
        thorax: [vec3(0.070, 0.0, 0.215), vec3(0.160, 0.108, 0.110)],
        belly: [vec3(-0.090, 0.0, 0.218), vec3(0.170, 0.112, 0.108)],
        rump: [vec3(-0.235, 0.0, 0.210), vec3(0.140, 0.122, 0.118)],
        throat: [0.120, 0.116],
        head: [vec3(0.270, 0.0, 0.500), vec3(0.195, 0.228, 0.168)],
        ear: vec3(0.225, 0.172, 0.590),
        tail_from: vec3(-0.345, 0.0, 0.245),
        tail_to: vec3(-0.665, 0.0, 0.245),
        tail_rest: vec2(-0.42, 0.03),
        fore: Limb::new(
            vec3(0.090, 0.064, 0.245),
            vec3(0.145, 0.072, 0.0),
            [0.7, 0.9, 0.9, 0.42],
            0.88,
            76.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.240, 0.066, 0.210),
            vec3(-0.230, 0.082, 0.0),
            [0.0, 1.0, 1.05, 0.65],
            0.80,
            48.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.060, 0.050, 0.043, 0.040],
            paw: vec3(0.054, 0.046, 0.035),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.084, 0.056, 0.043, 0.040],
            paw: vec3(0.056, 0.046, 0.035),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.440, 0.032 * s, 0.446), vec3(0.072, 0.056, 0.044), Paint::Light, 0.04)
    });
    p.push(ball(JAW, vec3(0.400, 0.0, 0.406), vec3(0.068, 0.058, 0.034), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.265, 0.125, 0.440), vec3(0.115, 0.100, 0.085), Paint::Fur);
    round_ears(&mut p, f.ear, 0.060);
    f.tail_parts([0.046, 0.062, 0.072, 0.072, 0.060, 0.030], [Paint::Fur; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 34.0,
                eye_el: -2.0,
                eye_size: vec2(0.036, 0.030),
                nose_el: -11.0,
                nose_size: vec3(0.015, 0.019, 0.013),
                mouth: Mouth::Whisker,
                mouth_el: -18.0,
                cheek: vec2(56.0, -17.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, BOUND],
                lift: 0.075,
                supple: 2.4,
                max_speed: 3.3,
                max_turn: 5.0,
                thrust: 12.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.95, wag: 0.3, floppy: 0.35 },
            voice_hz: 540.0,
        },
    )
}

fn round_ears(parts: &mut Vec<Part>, at: Vec3, wide: f32) {
    both(parts, [EAR_L, EAR_R], |bone, s| {
        let ends = [mirror(at, s), mirror(at + vec3(-0.006, 0.038, 0.030), s)];
        fin(bone, ends, [wide, wide * 0.92], vec3(1.0, 0.40 * s, 0.1), 0.5, Paint::Fur, 0.03)
    });
}

const COATS: &[Coat] = &[
    coat("sable", [0xCDAE96, 0xFFF6E8, 0x957673, 0xFFF6E8], Pattern::Bandit),
    coat("cream", [0xFFF1D9, 0xFFFDF8, 0xF4DDBD, 0xFFFDF8], Pattern::Bandit),
    coat("cinnamon", [0xF4C29E, 0xFFF7EC, 0xD69A7E, 0xFFF7EC], Pattern::Bandit),
    coat("silver", [0xC9CCDC, 0xFAFAFD, 0x9698B2, 0xFAFAFD], Pattern::Bandit),
];

const DANCE: Mood = Mood::Trick(0);
const PANCAKE: Mood = Mood::Trick(1);
const SOCK: Mood = Mood::Trick(2);
const SNORKEL: Mood = Mood::Trick(3);
const BARREL: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Ferret",
    ground: "#c3a9dc",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Burrow, wide: 0.28 },
    moves: &[
        Move::new(DANCE, "Weasel war dance", 3.6).heard(Sound::Call).seen(1.2),
        Move::new(SOCK, "Steal a sock", 3.4).heard(Sound::Play).seen(0.9),
        Move::new(PANCAKE, "Flop flat like a speed bump", 5.0).seen(0.85),
        Move::new(SNORKEL, "Snorkel along the floor", 3.2).seen(1.3),
        Move::new(BARREL, "Barrel roll", 2.6).seen(1.3),
        Move::new(Mood::Play, "Bounce and lunge", 2.2).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Nap, "Sleep like a log", f32::INFINITY).seen(1.2),
        Move::new(Mood::Happy, "Dook and wiggle", 2.8).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

fn puddle() -> Posture {
    Posture {
        settle: 1.0,
        flat: [1.0, 0.6],
        stretch: 0.86,
        neck: 0.75,
        tail_pitch: -0.24,
        tail_drop: 1.0,
        feet: [
            vec3(0.10, 0.050, 0.0),
            vec3(0.10, -0.050, 0.0),
            vec3(-0.12, 0.060, 0.0),
            vec3(-0.12, -0.060, 0.0),
        ],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let sniff = 0.020 * wave(t, 3.6) * sometimes(t, 0.21, -0.2);
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(2) {
                a.posture = loaf();
                a.posture.tail_drop = 1.0;
                a.posture.tail_yaw = 0.7;
                a.posture.tail_sway = 0.12;
            }
            let p = &mut a.posture;
            p.stretch = 1.0 + 0.012 * wave(t, 0.4);
            p.head_pitch = sniff + 0.05;
            p.head_roll = 0.10 * wave(t, 0.17);
            if hold(t, [2.6, 2.8, 4.4, 4.6]) + hold(t, [7.6, 7.8, 9.0, 9.2]) > 0.5 {
                a.eyes = Eyes::Asleep;
            }
        }
        Mood::Nap => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = -1.75;
            p.neck = 0.80;
            p.bend_pitch = 0.35;
            p.head_pitch = 0.10;
            p.head_roll = 0.45;
            p.tail_pitch = -0.20;
            p.tail_curl = -0.12;
            p.mouth = 0.30;
            for f in &mut p.feet {
                f.z += 0.012 * wave(t, 0.27);
            }
        }
        DANCE => {
            let p = &mut a.posture;
            let beat = t / 0.40;
            let hop = (beat.fract() * PI).sin();
            let step = beat as usize;
            let way = [1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0][step.min(8)];
            let on = hold(t, [0.0, 0.12, 3.35, 3.6]);
            p.lift = 0.09 * on + 0.18 * hop * on;
            p.tuck = ramp(hop, 0.2, 0.6) * on;
            p.bend_pitch = (1.22 + 0.32 * hop) * on;
            p.yaw = way * (0.35 + 0.35 * beat.fract()) * on;
            p.bend_yaw = 0.45 * way * on;
            p.roll = 0.22 * way * hop * on;
            p.head_pitch = -0.12 * on;
            p.head_roll = 0.30 * way * on;
            p.head_yaw = -0.5 * way * on;
            p.mouth = (0.55 + 0.35 * wave(t, 5.0)) * on;
            p.tail_pitch = 0.75 * on;
            p.tail_yaw = -0.5 * way * on;
            for f in &mut p.feet[..2] {
                f.x = -0.07 * on;
            }
            for f in &mut p.feet[2..] {
                f.x = 0.09 * on;
            }
            p.look = 0.3;
            a.snap = 3.2;
        }
        PANCAKE => {
            let fall = ramp(t, 0.15, 0.42);
            let tired = ramp(t, 1.0, 1.5);
            if fall > 0.0 {
                a.posture = puddle();
            }
            let p = &mut a.posture;
            p.settle = fall;
            p.head_pitch = 0.16 * fall + sniff;
            p.head_roll = 0.16 * tired;
            p.head_yaw = -0.22 * tired;
            p.look = 1.0 - fall;
            p.stretch += 0.015 * wave(t, 0.5) * tired;
            p.tail_yaw = 0.35 * bump(t, 2.6, 3.0);
            a.eyes = if t > 3.9 || (0.5..1.5).contains(&t) { Eyes::Open } else { Eyes::Asleep };
            if t < 0.5 {
                a.eyes = Eyes::Open;
            }
            a.scatter = (0.36..0.44).contains(&t).then_some(Glyph::Dust);
            a.snap = 2.8;
        }
        SOCK => {
            let p = &mut a.posture;
            let bite = hold(t, [0.0, 0.25, 0.40, 0.60]);
            let tug = hold(t, [0.60, 0.75, 1.75, 1.95]);
            let proud = hold(t, [1.95, 2.15, 3.05, 3.35]);
            let yank = wave(t, 3.2);
            p.prop = hold(t, [0.30, 0.42, 3.10, 3.35]);
            p.pitch = 0.18 * bite + (0.14 + 0.05 * yank) * tug;
            p.head_pitch = 0.45 * bite + (0.10 - 0.16 * yank) * tug - 0.24 * proud;
            p.head_yaw = 0.42 * wave(t, 1.6) * tug;
            p.head_roll = 0.30 * wave(t, 3.2) * tug + 0.15 * wave(t, 2.4) * proud;
            p.bend_pitch = (0.45 + 0.20 * yank) * tug + 0.18 * proud;
            p.twist = 0.15 * wave(t, 3.2) * tug;
            p.feet[0].x = 0.07 * tug;
            p.feet[1].x = 0.07 * tug;
            p.feet[2].x = 0.05 * tug;
            p.feet[3].x = 0.05 * tug;
            let step = wave(t, 2.4);
            p.feet[0].z = 0.07 * step.max(0.0) * proud;
            p.feet[1].z = 0.07 * (-step).max(0.0) * proud;
            p.lift = 0.03 * step.abs() * proud;
            p.tail_pitch = 0.65 * proud;
            p.tail_yaw = 0.5 * wave(t, 2.4) * (proud + 0.6 * tug);
            p.look = 0.3 * (1.0 - tug);
            a.eyes = if proud > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.drift = if tug > 0.5 { -0.12 } else { 0.0 };
            a.snap = 2.8;
        }
        SNORKEL => {
            let p = &mut a.posture;
            let on = hold(t, [0.0, 0.35, 2.7, 3.1]);
            let push = wave(t, 1.5);
            p.pitch = 0.42 * on;
            p.lift = -0.02 * on;
            p.bend_pitch = (0.30 + 0.22 * push) * on;
            p.neck = 0.55 * on;
            p.head_pitch = -0.02 * on + sniff;
            p.head_yaw = 0.22 * wave(t, 0.75) * on;
            p.bend_yaw = 0.18 * wave(t, 0.75) * on;
            p.feet[0] = vec3(-0.13, 0.030, 0.0) * on;
            p.feet[1] = vec3(-0.13, -0.030, 0.0) * on;
            p.feet[2] = vec3(0.05 * push, 0.0, 0.05 * wave(t + 0.17, 1.5).max(0.0)) * on;
            p.feet[3] = vec3(-0.05 * push, 0.0, 0.05 * (-wave(t + 0.17, 1.5)).max(0.0)) * on;
            p.flat[0] = on;
            p.look = 1.0 - on;
            p.tail_pitch = 0.30 * on;
            p.tail_yaw = 0.4 * wave(t, 1.5) * on;
            a.drift = 0.45 * on;
            a.snap = 2.0;
        }
        BARREL => {
            let on = hold(t, [0.05, 0.30, 2.10, 2.40]);
            let p = &mut a.posture;
            p.settle = on;
            p.tuck = on;
            p.roll = 2.0 * TAU * ramp(t, 0.25, 2.15);
            p.bend_yaw = 0.25 * wave(t, 1.05) * on;
            p.neck = 0.85 * on;
            p.head_pitch = 0.10 * on;
            p.tail_drop = on;
            p.look = 1.0 - on;
            p.mouth = 0.7 * on;
            for f in &mut p.feet {
                f.z = 0.05 * on;
            }
            paddle(p, t, 2.0, 0.04 * on);
            a.eyes = if on > 0.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        Mood::Play => {
            let p = &mut a.posture;
            for (from, to) in [(0.10, 0.48), (0.52, 0.90)] {
                let hop = bump(t, from, to);
                p.lift += 0.24 * hop;
                p.tuck += ramp(hop, 0.2, 0.6);
                p.bend_pitch += 0.55 * hop;
                p.pitch -= 0.18 * hop;
            }
            let arch = hold(t, [0.0, 0.15, 0.95, 1.1]);
            let lunge = hold(t, [1.10, 1.24, 1.36, 1.62]);
            let wiggle = hold(t, [1.5, 1.7, 2.0, 2.2]);
            p.bend_pitch += 0.40 * arch - 0.30 * lunge;
            p.head_roll = 0.28 * wave(t, 2.6) * arch;
            p.feet[0] += (c.aim * 0.6).with_z(0.10) * lunge;
            p.feet[1] += (c.aim * 0.4).with_z(0.05) * lunge;
            p.pitch -= 0.16 * lunge;
            p.mouth = 0.8 * arch.max(lunge);
            p.tail_pitch = 0.6 * arch;
            p.twist = 0.22 * wave(t, 4.0) * wiggle;
            p.tail_yaw = 0.6 * wave(t, 4.0) * (arch + wiggle);
            a.drift = if arch > 0.6 {
                -0.45
            } else if lunge > 0.5 {
                1.1
            } else {
                0.0
            };
            a.snap = 3.2;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let nose = ramp(t, 0.35, 0.60);
            let stuck = hold(t, [0.65, 0.75, 1.42, 1.50]);
            p.den = hold(t, [0.0, 0.32, 1.86, 2.12]);
            p.lift = 0.20 * bump(t, 0.32, 0.72);
            p.pitch = 1.30 * nose;
            p.head_pitch = 1.2 * nose;
            p.look = 1.0 - ramp(t, 0.2, 0.35);
            p.tuck = ramp(t, 0.34, 0.46);
            p.sink = c.tall * 0.52 * ramp(t, 0.50, 0.72) + (c.tall * 0.48 + 0.72) * ramp(t, 1.46, 1.74);
            p.twist = 0.40 * wave(t, 3.4) * stuck;
            p.bend_yaw = 0.35 * wave(t - 0.08, 3.4) * stuck;
            p.tail_yaw = 0.7 * wave(t, 3.4) * stuck;
            p.tail_pitch = 0.3 * stuck;
            for (f, way) in p.feet[2..].iter_mut().zip([1.0, -1.0]) {
                f.x = (-0.05 + 0.07 * way * wave(t, 3.4)) * stuck;
            }
            a.scatter = ((0.58..0.74).contains(&t) || (1.5..1.62).contains(&t)).then_some(Glyph::Dust);
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.mouth = bump(t, 0.55, 1.05);
            a.eyes = if t < 0.55 { Eyes::Asleep } else { Eyes::Open };
        }
        _ => {
            let p = &mut a.posture;
            let hop = wave(t, 2.4).abs();
            let side = wave(t, 1.2);
            p.lift = 0.05 * hop;
            p.bend_pitch = 0.30 + 0.20 * hop;
            p.bend_yaw = 0.40 * side;
            p.twist = 0.15 * side;
            p.head_yaw = -0.25 * side;
            p.head_roll = 0.24 * side;
            p.head_pitch = -0.16;
            p.look = 0.5;
            p.mouth = 0.45 + 0.35 * wave(t, 5.5);
            p.tail_pitch = 0.6;
            p.tail_yaw = 0.7 * wave(t, 2.4);
            p.feet[0].z = 0.06 * side.max(0.0);
            p.feet[1].z = 0.06 * (-side).max(0.0);
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
