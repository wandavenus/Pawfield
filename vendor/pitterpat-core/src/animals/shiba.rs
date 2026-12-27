use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.17, 0.0, 0.370),
            waist: vec3(0.0, 0.0, 0.370),
            neck: vec3(0.150, 0.0, 0.410),
            atlas: vec3(0.205, 0.0, 0.510),
            jaw: vec3(0.29, 0.0, 0.550),
            vertebrae: [7, 13, 7, 3, 20],
        },
        thorax: [vec3(0.095, 0.0, 0.325), vec3(0.165, 0.142, 0.155)],
        belly: [vec3(-0.05, 0.0, 0.330), vec3(0.150, 0.130, 0.128)],
        rump: [vec3(-0.170, 0.0, 0.340), vec3(0.138, 0.136, 0.138)],
        throat: [0.130, 0.130],
        head: [vec3(0.245, 0.0, 0.635), vec3(0.200, 0.245, 0.200)],
        ear: vec3(0.225, 0.145, 0.780),
        tail_from: vec3(-0.265, 0.0, 0.425),
        tail_to: vec3(-0.655, 0.0, 0.425),
        tail_rest: vec2(1.35, 0.78),
        fore: Limb::new(
            vec3(0.11, 0.078, 0.40),
            vec3(0.145, 0.082, 0.0),
            [0.7, 1.0, 1.05, 0.45],
            0.92,
            80.0,
            28.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.18, 0.076, 0.33),
            vec3(-0.185, 0.086, 0.0),
            [0.0, 1.0, 1.05, 0.7],
            0.84,
            66.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.078, 0.062, 0.050, 0.046],
            paw: vec3(0.062, 0.052, 0.042),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.098, 0.066, 0.046, 0.044],
            paw: vec3(0.064, 0.052, 0.042),
            toes: 0.014,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.370, 0.0, 0.588), vec3(0.475, 0.0, 0.578)],
        [0.088, 0.056],
        Paint::Light,
        0.04,
    ));
    p.push(cone(
        JAW,
        [vec3(0.340, 0.0, 0.535), vec3(0.440, 0.0, 0.533)],
        [0.060, 0.038],
        Paint::Light,
        0.025,
    ));
    cheeks(&mut p, vec3(0.260, 0.155, 0.565), vec3(0.130, 0.120, 0.110), Paint::Light);
    pointed_ears(&mut p, vec3(0.225, 0.145, 0.780), vec3(0.240, 0.180, 0.895), [0.080, 0.026]);
    p.push(ball(THORAX, vec3(0.170, 0.0, 0.345), vec3(0.100, 0.115, 0.125), Paint::Light, 0.05));
    f.tail_parts([0.055, 0.066, 0.074, 0.074, 0.062, 0.036], [Paint::Fur; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 32.0,
                eye_el: 1.0,
                eye_size: vec2(0.033, 0.039),
                nose_el: -9.0,
                nose_size: vec3(0.020, 0.026, 0.018),
                mouth: Mouth::Whisker,
                mouth_el: -17.0,
                cheek: vec2(54.0, -15.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, GALLOP],
                lift: 0.095,
                supple: 0.7,
                max_speed: 4.2,
                max_turn: 5.0,
                thrust: 14.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.3, wag: 1.0, floppy: 0.35 },
            voice_hz: 380.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("toast", [0xF4B27A, 0xFFF7EA, 0xDD8F56, 0xFFF7EA], Pattern::Mask),
    coat("sesame", [0x8A7D8C, 0xFBF0E2, 0x6A5E70, 0xEFC093], Pattern::Mask),
    coat("cream", [0xFBEBD0, 0xFFFDF7, 0xECD0A6, 0xFFFDF7], Pattern::Mask),
    coat("mochi", [0xF9CBC6, 0xFFF5F2, 0xE8A6A4, 0xFFF5F2], Pattern::Mask),
];

const CHASE: Mood = Mood::Trick(0);
const SPLOOT: Mood = Mood::Trick(1);
const TILT: Mood = Mood::Trick(2);
const PAW: Mood = Mood::Trick(3);
const SHAKE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Shiba",
    ground: "#9ccf8f",
    grip: Grip::Belly,
    den: Den { kind: Kind::Burrow, wide: 0.30 },
    moves: &[
        Move::new(CHASE, "Chase its tail", 3.0).heard(Sound::Play),
        Move::new(SPLOOT, "Sploot", 5.0).seen(1.25),
        Move::new(TILT, "Tilt its head", 3.2).heard(Sound::Greet).seen(0.3),
        Move::new(PAW, "Give a paw", 3.4).seen(0.7),
        Move::new(SHAKE, "Shake it off", 1.8).seen(1.0),
        Move::new(Mood::Nap, "Sleep belly up", f32::INFINITY).seen(1.35),
        Move::new(Mood::Play, "Play bow", 1.7).heard(Sound::Call).seen(1.2),
        Move::new(Mood::Happy, "Wag all over", 2.8).heard(Sound::Happy).seen(1.0),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = sit();
            let p = &mut a.posture;
            p.head_roll = 0.30 * (sometimes(t, 0.13, 0.35) - sometimes(t + 3.8, 0.13, 0.35));
            p.tail_yaw = 0.20 * wave(t, 2.2);
            p.tongue = 0.6 * sometimes(t, 0.09, 0.5);
        }
        TILT => {
            a.posture = sit();
            let p = &mut a.posture;
            let side = hold(t, [0.15, 0.32, 1.35, 1.5]) - hold(t, [1.5, 1.68, 2.7, 3.0]);
            p.head_roll = 0.46 * side;
            p.head_yaw = 0.10 * side;
            p.head_pitch = -0.06;
            p.ear_pitch = [0.18; 2];
            a.snap = 2.0;
        }
        SPLOOT => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.feet = [
                vec3(0.17, 0.05, 0.0),
                vec3(0.17, -0.05, 0.0),
                vec3(-0.24, 0.10, 0.0),
                vec3(-0.24, -0.10, 0.0),
            ];
            p.stretch = 0.94;
            p.head_pitch = 0.04;
            p.look = 0.35;
            p.tail_yaw = 0.25 * wave(t, 1.6);
            p.tongue = 0.8 * ramp(t, 0.8, 1.2);
            a.eyes = if t > 1.0 { Eyes::Happy } else { Eyes::Open };
        }
        PAW => {
            a.posture = sit();
            let p = &mut a.posture;
            let give = hold(t, [0.2, 0.5, 2.7, 3.1]);
            p.feet[1] = vec3(0.25, -0.03, 0.27 + 0.04 * wave(t, 1.6)) * give;
            p.twist = 0.12 * give;
            p.head_roll = -0.14 * give;
            p.tail_yaw = 0.4 * wave(t, 3.2);
            p.tongue = 0.7 * give;
            a.snap = 1.6;
        }
        SHAKE => {
            let p = &mut a.posture;
            let s = hold(t, [0.05, 0.3, 1.2, 1.6]);
            p.twist = 0.42 * wave(t, 6.0) * s;
            p.roll = 0.10 * wave(t - 0.03, 6.0) * s;
            p.head_roll = 0.55 * wave(t + 0.04, 6.0) * s;
            p.tail_yaw = 0.6 * wave(t - 0.06, 6.0) * s;
            p.ear_spread = [0.5 * wave(t, 6.0) * s; 2];
            p.look = 1.0 - s;
            a.eyes = if s > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        Mood::Nap => {
            a.posture = on_back();
            let p = &mut a.posture;
            p.roll = PI + 0.30;
            p.tongue = 0.8;
            let dream = flick(t, 4.5, 0.0);
            p.feet[2].x += 0.05 * dream;
            p.feet[3].x -= 0.05 * dream;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let bow = hold(t, [0.0, 0.2, 1.05, 1.25]);
            let hop = bump(t, 1.15, 1.55);
            stretch_out(p, bow);
            p.pitch += 0.10 * bow - 0.25 * hop;
            p.lift += 0.24 * hop;
            p.tuck = hop;
            p.ear_pitch = [0.1; 2];
            p.tail_yaw = 0.65 * wave(t, 5.0);
            p.twist = 0.14 * wave(t, 5.0) * bow;
            p.mouth = 0.8;
            p.tongue = 0.9;
            a.snap = 1.9;
        }
        CHASE => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.5, 2.4, 2.85]);
            p.yaw = TAU * 2.0 * ramp(t, 0.2, 2.7);
            p.bend_yaw = 1.05 * go;
            p.head_yaw = 0.75 * go;
            p.look = 1.0 - go;
            p.tail_yaw = 0.5 * go + 0.3 * wave(t, 4.0);
            let run = wave(t, 4.0) * go;
            for (leg, turn) in [1.0, -1.0, -1.0, 1.0].into_iter().enumerate() {
                p.feet[leg].z = 0.07 * (run * turn).max(0.0);
            }
            p.mouth = 0.7 * go;
            a.snap = 2.0;
        }
        Mood::Hide => {
            a.posture.tongue = 0.6;
            burrow(c, a);
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.tongue = 0.8 * ramp(t, 0.6, 0.8);
        }
        _ => {
            let p = &mut a.posture;
            let wag = wave(t, 4.0);
            p.twist = 0.18 * wag;
            p.bend_yaw = 0.28 * wag;
            p.tail_yaw = 0.8 * wag;
            p.lift = 0.05 * wave(t, 2.0).abs();
            p.head_roll = 0.22 * wave(t, 1.0);
            p.head_pitch = -0.2;
            p.ear_pitch = [-0.55; 2];
            p.tongue = 1.0;
            p.mouth = 0.8;
            a.eyes = Eyes::Happy;
            a.snap = 2.5;
        }
    }
}
