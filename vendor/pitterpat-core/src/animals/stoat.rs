use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.270, 0.0, 0.225),
            waist: vec3(-0.080, 0.0, 0.245),
            neck: vec3(0.135, 0.0, 0.260),
            atlas: vec3(0.205, 0.0, 0.440),
            jaw: vec3(0.28, 0.0, 0.475),
            vertebrae: [7, 14, 6, 3, 18],
        },
        thorax: [vec3(0.070, 0.0, 0.200), vec3(0.165, 0.088, 0.094)],
        belly: [vec3(-0.110, 0.0, 0.215), vec3(0.170, 0.082, 0.084)],
        rump: [vec3(-0.270, 0.0, 0.200), vec3(0.135, 0.094, 0.097)],
        throat: [0.097, 0.099],
        head: [vec3(0.235, 0.0, 0.545), vec3(0.180, 0.205, 0.158)],
        ear: vec3(0.195, 0.155, 0.638),
        tail_from: vec3(-0.370, 0.0, 0.225),
        tail_to: vec3(-0.830, 0.0, 0.225),
        tail_rest: vec2(0.62, 0.16),
        fore: Limb::new(
            vec3(0.100, 0.050, 0.235),
            vec3(0.150, 0.056, 0.0),
            [0.7, 0.9, 0.9, 0.42],
            0.88,
            76.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.275, 0.050, 0.205),
            vec3(-0.245, 0.062, 0.0),
            [0.0, 1.0, 1.05, 0.65],
            0.80,
            48.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.050, 0.042, 0.036, 0.034],
            paw: vec3(0.048, 0.040, 0.032),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.066, 0.046, 0.036, 0.034],
            paw: vec3(0.050, 0.040, 0.032),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    both(&mut p, [HEAD, HEAD], |b, s| {
        ball(b, vec3(0.375, 0.032 * s, 0.495), vec3(0.060, 0.052, 0.042), Paint::Light, 0.04)
    });
    p.push(ball(JAW, vec3(0.335, 0.0, 0.458), vec3(0.060, 0.056, 0.032), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.230, 0.105, 0.485), vec3(0.110, 0.092, 0.080), Paint::Light);
    round_ears(&mut p, f.ear, 0.060);
    p.push(cone(
        NECK,
        [vec3(0.165, 0.0, 0.260), vec3(0.230, 0.0, 0.430)],
        [0.064, 0.080],
        Paint::Light,
        0.04,
    ));
    p.push(ball(THORAX, vec3(0.140, 0.0, 0.195), vec3(0.090, 0.066, 0.080), Paint::Light, 0.04));
    let flag = [Paint::Fur, Paint::Fur, Paint::Fur, Paint::Dark, Paint::Dark];
    f.tail_parts([0.034, 0.037, 0.040, 0.044, 0.052, 0.042], flag, 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 35.0,
                eye_el: -1.0,
                eye_size: vec2(0.030, 0.037),
                nose_el: -11.0,
                nose_size: vec3(0.014, 0.020, 0.013),
                mouth: Mouth::Whisker,
                mouth_el: -18.0,
                cheek: vec2(56.0, -17.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, BOUND],
                lift: 0.075,
                brisk: 1.1,
                supple: 2.3,
                max_speed: 3.6,
                max_turn: 5.6,
                thrust: 15.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.3, wag: 0.3, floppy: 0.2 },
            voice_hz: 1180.0,
        },
    )
}

fn round_ears(parts: &mut Vec<Part>, at: Vec3, wide: f32) {
    both(parts, [EAR_L, EAR_R], |bone, s| {
        let ends = [mirror(at, s), mirror(at + vec3(-0.006, 0.036, 0.034), s)];
        fin(bone, ends, [wide, wide * 0.92], vec3(1.0, 0.40 * s, 0.1), 0.5, Paint::Fur, 0.03)
    });
}

const COATS: &[Coat] = &[
    coat("chestnut", [0xD09A78, 0xFFF6DF, 0x6E5560, 0xFFF6DF], Pattern::Bib),
    coat("ermine", [0xFDFCFA, 0xFFFFFF, 0x5F5A70, 0xFFFFFF], Pattern::Bib),
    coat("blossom", [0xF6C3CB, 0xFFF8F4, 0xA67A98, 0xFFF8F4], Pattern::Bib),
    coat("dusk", [0xB7ABDC, 0xFAF6FF, 0x6F6796, 0xFAF6FF], Pattern::Bib),
];

const TWIRL: Mood = Mood::Trick(0);
const PERISCOPE: Mood = Mood::Trick(1);
const FLAG: Mood = Mood::Trick(2);
const SLINK: Mood = Mood::Trick(3);
const TUMBLE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Stoat",
    ground: "#e9c08f",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Burrow, wide: 0.25 },
    moves: &[
        Move::new(Mood::Play, "Pounce", 2.2).heard(Sound::Play).seen(1.25),
        Move::new(TWIRL, "Do the stoat dance", 3.6).heard(Sound::Call).seen(1.1),
        Move::new(PERISCOPE, "Stand up like a periscope", 3.8).seen(0.7),
        Move::new(FLAG, "Wave its tail flag", 3.0).seen(1.2),
        Move::new(SLINK, "Slink like a ribbon", 3.4).seen(0.85),
        Move::new(TUMBLE, "Turn a somersault", 1.7).seen(1.35),
        Move::new(Mood::Nap, "Curl up, nose to tail", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Trill and sway", 2.8).heard(Sound::Happy).seen(0.55),
    ],
    perform,
};

fn upright(tall: f32) -> Posture {
    let paw = vec3(-0.09 - 0.03 * tall, -0.012, 0.29 + 0.09 * tall);
    Posture {
        settle: 1.0 - tall,
        lift: 0.105 * tall,
        pitch: -0.80 - 0.40 * tall,
        bend_pitch: -0.70 + 0.45 * tall,
        neck: 0.35,
        flat: [0.0, 0.8],
        feet: [paw, mirror(paw, -1.0), vec3(0.07, 0.01, 0.0), vec3(0.07, -0.01, 0.0)],
        tail_drop: 1.0,
        tail_pitch: 0.35 + 0.35 * tall,
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let twitch = 0.018 * wave(t, 4.5) * sometimes(t, 0.27, -0.1);
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(2) {
                a.posture = upright(0.0);
                a.posture.tail_yaw = 0.9;
                a.posture.tail_sway = 0.22 + 0.05 * wave(t, 0.4);
            } else {
                a.posture.tail_yaw = 0.22 * wave(t, 0.35);
                a.posture.tail_curl = 0.05 * wave(t, 0.5);
            }
            let p = &mut a.posture;
            p.head_pitch = twitch;
            p.head_roll = 0.16 * sometimes(t, 0.13, 0.4);
            p.ear_spread = [0.2 * flick(t, 3.1, 0.0), 0.2 * flick(t, 4.7, 1.3)];
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            p.bend_yaw = -1.75;
            p.head_yaw = 0.15;
            p.tail_yaw = 1.05;
            p.tail_sway = 0.50;
        }
        PERISCOPE => {
            let up = hold(t, [0.0, 0.45, 3.2, 3.7]);
            a.posture = upright(up);
            let p = &mut a.posture;
            p.stretch = 1.0 + 0.09 * up;
            p.head_yaw = 0.75 * (hold(t, [0.7, 0.9, 1.5, 1.7]) - hold(t, [1.7, 1.95, 2.6, 2.8]));
            p.head_pitch = twitch - 0.05;
            p.look = 0.2;
            p.tail_yaw = 0.18 * wave(t, 0.8);
            a.snap = 1.7;
        }
        TWIRL => {
            let p = &mut a.posture;
            let beat = t / 0.6;
            let hop = (beat.fract() * PI).sin();
            let way = if (beat as usize).is_multiple_of(2) { 1.0 } else { -1.0 };
            let on = hold(t, [0.0, 0.1, 3.4, 3.6]);
            p.lift = 0.24 * hop * on;
            p.tuck = ramp(hop, 0.15, 0.5) * on;
            p.yaw = 2.0 * TAU * ramp(t, 0.1, 3.4);
            p.bend_yaw = 0.75 * way * hop * on;
            p.bend_pitch = 0.45 * hop * on;
            p.twist = 0.55 * way * hop * on;
            p.roll = 0.30 * way * hop * on;
            p.head_roll = -0.25 * way * hop;
            p.head_pitch = -0.15;
            p.tail_yaw = -0.7 * way * hop;
            p.tail_sway = -0.15 * way * hop;
            p.mouth = 0.6 * on;
            p.look = 0.0;
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
        FLAG => {
            let p = &mut a.posture;
            let on = hold(t, [0.0, 0.4, 2.6, 3.0]);
            let swish = wave(t, 1.6);
            p.pitch = 0.16 * on;
            p.bend_pitch = -0.20 * on;
            p.bend_yaw = 0.24 * swish * on;
            p.twist = -0.10 * swish * on;
            p.tail_pitch = 0.55 * on;
            p.tail_yaw = 0.75 * swish * on;
            p.tail_sway = 0.24 * wave(t - 0.12, 1.6) * on;
            p.tail_curl = -0.10 * on;
            p.head_yaw = -0.60 * on;
            p.head_pitch = -0.10 * on;
            p.feet[2].z = 0.04 * swish.max(0.0) * on;
            p.feet[3].z = 0.04 * (-swish).max(0.0) * on;
            a.snap = 2.0;
        }
        SLINK => {
            let p = &mut a.posture;
            let on = hold(t, [0.0, 0.4, 2.9, 3.3]);
            let ripple = wave(t, 0.9);
            p.lift = -0.035 * on;
            p.bend_yaw = 0.80 * ripple * on;
            p.twist = 0.20 * wave(t - 0.15, 0.9) * on;
            p.head_yaw = -0.35 * ripple * on;
            p.neck = 0.30 * on;
            p.head_pitch = 0.10 * on;
            p.tail_drop = 0.75 * on;
            p.tail_yaw = 0.55 * wave(t - 0.25, 0.9) * on;
            p.tail_sway = 0.20 * wave(t - 0.40, 0.9) * on;
            for (i, f) in p.feet.iter_mut().enumerate() {
                let step = wave(t + if i == 0 || i == 3 { 0.0 } else { 0.28 }, 1.8);
                *f = vec3(0.05 * wave(t + 0.14, 1.8), 0.0, 0.05 * step.max(0.0)) * on;
            }
            p.look = 1.0 - 0.7 * on;
            a.drift = 0.35 * on;
            a.snap = 1.8;
        }
        TUMBLE => {
            let p = &mut a.posture;
            let over = ramp(t, 0.35, 1.05);
            let ball = bump(t, 0.30, 1.12);
            p.lift = 0.20 * bump(t, 0.32, 1.10);
            p.pitch = TAU * over;
            p.bend_pitch = 1.15 * ball;
            p.head_pitch = TAU * over + 0.45 * ball;
            p.tuck = hold(t, [0.30, 0.42, 1.0, 1.14]);
            p.settle = 0.6 * ball;
            p.tail_drop = 0.7 * ball;
            p.look = 1.0 - ramp(t, 0.1, 0.3) + ramp(t, 1.1, 1.3);
            p.tail_yaw = 0.5 * wave(t, 3.0) * ramp(t, 1.1, 1.3);
            a.eyes = if t > 0.3 { Eyes::Happy } else { Eyes::Open };
            a.drift = if (0.35..1.0).contains(&t) { 0.7 } else { 0.0 };
            a.snap = 3.4;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.0, 0.25, 0.62, 0.70]);
            let leap = bump(t, 0.66, 1.22);
            let dive = ramp(t, 0.90, 1.18) * (1.0 - ramp(t, 1.45, 1.70));
            let shake = hold(t, [1.20, 1.28, 1.75, 1.95]);
            p.lift = -0.05 * crouch + 0.46 * leap;
            p.pitch = 0.08 * crouch - 0.55 * bump(t, 0.66, 0.98) + 0.50 * dive;
            p.bend_pitch = 0.35 * crouch + 0.75 * leap;
            p.twist = 0.22 * wave(t, 4.5) * crouch;
            p.tail_yaw = 0.55 * wave(t, 4.5) * crouch + 0.4 * wave(t, 3.0) * shake;
            p.tuck = hold(t, [0.66, 0.74, 1.08, 1.20]);
            p.head_pitch = 0.55 * dive;
            p.head_yaw = 0.35 * wave(t, 4.0) * shake;
            p.feet[0].x = 0.08 * dive;
            p.feet[1].x = 0.08 * dive;
            p.look = 1.0 - ramp(t, 0.6, 0.75) + ramp(t, 1.8, 2.1);
            p.ear_pitch = [-0.3 * leap; 2];
            a.drift = if (0.66..1.16).contains(&t) { 1.0 } else { 0.0 };
            a.snap = 3.0;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let down = ramp(t, 0.62, 0.95);
            let peek = bump(t, 1.05, 1.62);
            let gone = ramp(t, 1.45, 1.75);
            let dive = down * (1.0 - ramp(t, 0.95, 1.1));
            p.den = hold(t, [0.0, 0.35, 1.80, 2.10]);
            p.lift = 0.30 * bump(t, 0.45, 0.90);
            p.pitch = -0.3 * bump(t, 0.42, 0.65) + 1.35 * dive - 1.20 * ramp(t, 1.0, 1.1);
            p.bend_pitch = 0.5 * bump(t, 0.42, 0.9);
            p.head_pitch = 1.1 * dive;
            p.head_yaw = 0.6 * wave(t - 1.12, 2.2) * peek;
            p.tuck = ramp(t, 0.44, 0.56);
            p.look = 1.0 - ramp(t, 0.4, 0.5);
            p.sink = (c.tall + 0.70) * down - 0.70 * peek * (1.0 - gone) + 0.05 * gone;
            a.scatter = (0.74..0.98).contains(&t).then_some(Glyph::Dust);
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.head_roll = 0.3 * wave(t, 1.4) * hold(t, [0.4, 0.5, 1.0, 1.1]);
        }
        _ => {
            a.posture = upright(0.35 + 0.15 * wave(t, 1.6));
            let p = &mut a.posture;
            let sway = wave(t, 0.8);
            p.roll = 0.13 * sway;
            p.bend_yaw = 0.30 * sway;
            p.twist = 0.18 * sway;
            p.head_roll = -0.26 * sway;
            p.head_pitch = -0.18;
            p.look = 0.4;
            p.mouth = 0.35 + 0.25 * wave(t, 6.0);
            p.tail_yaw = 0.6 * wave(t, 1.6);
            p.feet[0].z += 0.03 * wave(t, 3.2);
            p.feet[1].z -= 0.03 * wave(t, 3.2);
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
    }
}
