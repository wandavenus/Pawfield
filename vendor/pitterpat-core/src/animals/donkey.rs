use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.190, 0.0, 0.420),
            waist: vec3(-0.01, 0.0, 0.420),
            neck: vec3(0.145, 0.0, 0.445),
            atlas: vec3(0.215, 0.0, 0.580),
            jaw: vec3(0.300, 0.0, 0.605),
            vertebrae: [7, 18, 5, 5, 16],
        },
        thorax: [vec3(0.080, 0.0, 0.378), vec3(0.168, 0.146, 0.156)],
        belly: [vec3(-0.055, 0.0, 0.368), vec3(0.175, 0.150, 0.148)],
        rump: [vec3(-0.182, 0.0, 0.382), vec3(0.150, 0.144, 0.150)],
        throat: [0.130, 0.120],
        head: [vec3(0.245, 0.0, 0.680), vec3(0.168, 0.182, 0.164)],
        ear: vec3(0.195, 0.082, 0.815),
        tail_from: vec3(-0.315, 0.0, 0.440),
        tail_to: vec3(-0.625, 0.0, 0.440),
        tail_rest: vec2(-1.10, -0.06),
        fore: Limb::new(
            vec3(0.105, 0.078, 0.420),
            vec3(0.138, 0.082, 0.0),
            [0.7, 1.0, 1.03, 0.48],
            0.94,
            80.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.195, 0.080, 0.375),
            vec3(-0.200, 0.090, 0.0),
            [0.0, 1.0, 1.03, 0.74],
            0.85,
            70.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.078, 0.056, 0.046, 0.044],
            paw: vec3(0.054, 0.050, 0.044),
            toes: 0.008,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.100, 0.062, 0.046, 0.044],
            paw: vec3(0.054, 0.050, 0.044),
            toes: 0.008,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.330, 0.0, 0.636), vec3(0.440, 0.0, 0.592)],
        [0.106, 0.088],
        Paint::Light,
        0.05,
    ));
    p.push(cone(JAW, [vec3(0.310, 0.0, 0.582), vec3(0.412, 0.0, 0.542)], [0.070, 0.056], Paint::Light, 0.03));
    pointed_ears(&mut p, vec3(0.195, 0.082, 0.820), vec3(0.170, 0.138, 1.055), [0.066, 0.034]);
    mane(
        &mut p,
        HEAD,
        &[
            (vec3(0.262, 0.0, 0.842), 0.048),
            (vec3(0.190, 0.0, 0.840), 0.050),
            (vec3(0.122, 0.0, 0.790), 0.050),
        ],
        Paint::Accent,
    );
    mane(
        &mut p,
        NECK,
        &[
            (vec3(0.082, 0.0, 0.712), 0.050),
            (vec3(0.052, 0.0, 0.638), 0.048),
            (vec3(0.026, 0.0, 0.570), 0.042),
        ],
        Paint::Accent,
    );
    let tail = [Paint::Fur, Paint::Fur, Paint::Fur, Paint::Accent, Paint::Accent];
    f.tail_parts([0.032, 0.025, 0.022, 0.026, 0.046, 0.026], tail, 1.0, &mut p);
    hooves(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 44.0,
                eye_el: 4.0,
                eye_size: vec2(0.030, 0.036),
                nose_el: -19.0,
                nose_size: vec3(0.0, 0.044, 0.016),
                mouth: Mouth::Whisker,
                mouth_el: -35.0,
                cheek: vec2(58.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.085,
                supple: 0.4,
                max_speed: 3.5,
                max_turn: 4.0,
                thrust: 11.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.3, floppy: 0.6 },
            voice_hz: 230.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("pebble", [0xB9B3C6, 0xFBF6F2, 0x77708C, 0x857D9A], Pattern::Cross),
    coat("cinnamon", [0xCFA488, 0xFFF3E6, 0x85635A, 0x946F63], Pattern::Cross),
    coat("oat", [0xF2E3CC, 0xFFFDF8, 0xA88F7C, 0xC4A78E], Pattern::Cross),
];

const CARROT: Mood = Mood::Trick(0);
const HEEHAW: Mood = Mood::Trick(1);
const REFUSE: Mood = Mood::Trick(2);
const EARS: Mood = Mood::Trick(3);
const KICK: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Donkey",
    ground: "#c9b9d8",
    grip: Grip::Belly,
    den: Den { kind: Kind::Hay, wide: 0.40 },
    moves: &[
        Move::new(CARROT, "Enjoy a carrot", 5.0).seen(0.7),
        Move::new(HEEHAW, "Hee-haw", 2.4).heard(Sound::Call).seen(0.9),
        Move::new(REFUSE, "Refuse to budge", 4.0).seen(1.2),
        Move::new(EARS, "Swivel its ears", 3.0).seen(0.6),
        Move::new(KICK, "Kick behind it", 1.8).seen(1.4),
        Move::new(Mood::Play, "Trot a jig", 2.6).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Nap, "Nod off", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Lean in for a cuddle", 3.4).heard(Sound::Happy).seen(0.8),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant % 4 == 3 {
                a.posture = loaf();
            }
            let p = &mut a.posture;
            p.head_pitch = 0.10;
            p.ear_spread = [0.45 * sometimes(t, 0.19, 0.3), -0.45 * sometimes(t, 0.13, 0.4)];
            p.ear_pitch = [0.40 * flick(t, 4.7, 0.0), 0.40 * flick(t, 6.1, 2.0)];
            p.tail_yaw = 0.5 * flick(t, 3.9, 0.0);
            p.look = 0.7;
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.neck = 0.50;
            p.head_pitch = 0.30 + 0.08 * wave(t, 0.17);
            p.ear_spread = [0.75, -0.75];
            p.ear_pitch = [0.20; 2];
        }
        CARROT => {
            let p = &mut a.posture;
            let have = hold(t, [0.2, 0.4, 3.8, 4.1]);
            let munch = wave(t, 2.2) * hold(t, [0.8, 1.0, 4.2, 4.5]);
            p.prop = have * (1.0 - 0.5 * ramp(t, 1.0, 3.8));
            p.mouth = 0.40 * munch.max(0.0);
            p.head_roll = 0.10 * munch;
            p.ear_pitch = [0.18 * munch, -0.18 * munch];
            p.head_pitch = -0.08 * have;
            p.tail_yaw = 0.5 * wave(t, 1.6) * have;
            p.look = 0.4;
            a.eyes = if (1.0..4.5).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        HEEHAW => {
            let p = &mut a.posture;
            let sing = hold(t, [0.0, 0.12, 1.6, 1.9]);
            let hee = wave(t + 0.02, 2.33);
            p.head_pitch = (-0.46 + 0.22 * hee) * sing;
            p.neck = (-0.18 + 0.12 * hee) * sing;
            p.mouth = (0.65 + 0.35 * hee) * sing;
            p.stretch = 1.0 + 0.05 * hee * sing;
            p.ear_pitch = [-0.55 * sing; 2];
            p.look = 1.0 - sing;
            a.eyes = if sing > 0.4 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 3.2;
        }
        REFUSE => {
            let dig_in = hold(t, [0.2, 0.7, 3.2, 3.7]);
            let p = &mut a.posture;
            p.pitch = -0.26 * dig_in;
            p.settle = 0.35 * dig_in;
            p.feet[0].x = 0.12 * dig_in;
            p.feet[1].x = 0.12 * dig_in;
            p.feet[2].x = 0.10 * dig_in;
            p.feet[3].x = 0.10 * dig_in;
            p.head_pitch = -0.20 * dig_in;
            p.head_yaw = (0.85 + 0.12 * wave(t, 0.8)) * dig_in;
            p.ear_pitch = [-0.75 * dig_in; 2];
            p.look = 1.0 - dig_in;
            a.eyes = if dig_in > 0.8 { Eyes::Asleep } else { Eyes::Open };
        }
        EARS => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.3, 2.4, 2.8]);
            p.ear_pitch = [0.55 * wave(t, 1.3) * go, -0.55 * wave(t, 1.3) * go];
            p.ear_spread = [0.35 * wave(t + 0.19, 1.3) * go, 0.35 * wave(t + 0.19, 1.3) * go];
            p.head_roll = 0.16 * wave(t, 0.65) * go;
            a.snap = 2.0;
        }
        KICK => {
            let p = &mut a.posture;
            buck(p, 1.1 * bump(t, 0.45, 1.05));
            p.head_yaw = -0.7 * hold(t, [0.0, 0.3, 0.45, 0.7]);
            p.look = 0.0;
            p.ear_pitch = [-0.6; 2];
            a.scatter = (0.95..1.1).contains(&t).then_some(Glyph::Dust);
            a.snap = 3.2;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let beat = wave(t, 1.9);
            let go = hold(t, [0.0, 0.2, 2.2, 2.5]);
            p.lift = 0.06 * beat.abs() * go;
            p.yaw = 0.30 * wave(t, 0.48) * go;
            for (i, f) in p.feet.iter_mut().enumerate() {
                let up = if i == 0 || i == 3 { beat } else { -beat };
                f.z = 0.12 * up.max(0.0) * go;
            }
            p.head_pitch = 0.12 * wave(t, 3.8) * go;
            p.ear_pitch = [0.45 * wave(t - 0.05, 3.8) * go; 2];
            p.tail_yaw = 0.7 * wave(t, 1.9) * go;
            p.mouth = 0.5 * go;
            a.snap = 2.8;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let seat = ramp(t, 0.45, 0.90);
            *p = Posture { settle: seat, pitch: -0.55 * seat, flat: [0.0, seat], ..Posture::STAND };
            p.den = hold(t, [0.0, 0.45, 1.80, 2.12]);
            p.feet[2].x = 0.12 * seat;
            p.feet[3].x = 0.12 * seat;
            p.head_yaw = 0.6 * wave(t, 1.2) * hold(t, [0.0, 0.15, 0.7, 0.9]);
            p.ear_pitch = [-0.8 * ramp(t, 1.1, 1.3); 2];
            p.tuck = seat;
            p.look = 0.0;
            p.sink = 0.10 * seat + (c.tall + 0.80) * ramp(t, 1.15, 1.75);
            a.eyes = if t > 1.0 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.6;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.5;
            p.lift *= 0.7;
            p.ear_pitch = [-0.7 * (1.0 - ramp(t, 0.55, 0.75)), -0.7 * (1.0 - ramp(t, 0.80, 1.0))];
        }
        _ => {
            let p = &mut a.posture;
            let lean = ramp(t, 0.1, 0.8);
            p.roll = (0.16 + 0.03 * wave(t, 0.8)) * lean;
            p.head_roll = 0.36 * lean;
            p.head_pitch = -0.10 + 0.08 * wave(t, 0.8);
            p.ear_spread = [0.40 * lean, 0.40 * lean];
            p.tail_yaw = 0.5 * wave(t, 1.2);
            p.look = 0.5;
            a.eyes = Eyes::Happy;
        }
    }
}
