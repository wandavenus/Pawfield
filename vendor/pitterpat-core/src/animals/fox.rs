use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.18, 0.0, 0.360),
            waist: vec3(-0.01, 0.0, 0.360),
            neck: vec3(0.150, 0.0, 0.400),
            atlas: vec3(0.215, 0.0, 0.500),
            jaw: vec3(0.31, 0.0, 0.530),
            vertebrae: [7, 13, 7, 3, 20],
        },
        thorax: [vec3(0.090, 0.0, 0.325), vec3(0.150, 0.118, 0.132)],
        belly: [vec3(-0.06, 0.0, 0.330), vec3(0.150, 0.112, 0.112)],
        rump: [vec3(-0.180, 0.0, 0.335), vec3(0.130, 0.122, 0.128)],
        throat: [0.118, 0.122],
        head: [vec3(0.245, 0.0, 0.610), vec3(0.190, 0.240, 0.180)],
        ear: vec3(0.225, 0.140, 0.740),
        tail_from: vec3(-0.285, 0.0, 0.375),
        tail_to: vec3(-0.835, 0.0, 0.375),
        tail_rest: vec2(0.20, 0.17),
        fore: Limb::new(
            vec3(0.10, 0.066, 0.39),
            vec3(0.135, 0.070, 0.0),
            [0.7, 1.0, 1.08, 0.5],
            0.93,
            80.0,
            28.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.19, 0.066, 0.33),
            vec3(-0.190, 0.078, 0.0),
            [0.0, 1.0, 1.10, 0.8],
            0.82,
            66.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.066, 0.052, 0.042, 0.040],
            paw: vec3(0.056, 0.046, 0.038),
            toes: 0.012,
            paint: Paint::Dark,
        },
        hind_flesh: Flesh {
            girth: [0.088, 0.056, 0.040, 0.039],
            paw: vec3(0.058, 0.046, 0.038),
            toes: 0.014,
            paint: Paint::Dark,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.355, 0.0, 0.568), vec3(0.515, 0.0, 0.548)],
        [0.080, 0.034],
        Paint::Light,
        0.045,
    ));
    p.push(cone(
        JAW,
        [vec3(0.330, 0.0, 0.520), vec3(0.460, 0.0, 0.516)],
        [0.052, 0.024],
        Paint::Light,
        0.022,
    ));
    both(&mut p, [HEAD, HEAD], |b, s| {
        cone(
            b,
            [vec3(0.300, 0.110 * s, 0.560), vec3(0.225, 0.255 * s, 0.515)],
            [0.105, 0.034],
            Paint::Light,
            0.05,
        )
    });
    pointed_ears(&mut p, vec3(0.225, 0.140, 0.735), vec3(0.215, 0.200, 0.930), [0.105, 0.022]);
    p.push(ball(THORAX, vec3(0.165, 0.0, 0.355), vec3(0.085, 0.090, 0.115), Paint::Light, 0.05));
    let brush = [Paint::Fur, Paint::Fur, Paint::Fur, Paint::Fur, Paint::Light];
    f.tail_parts([0.050, 0.088, 0.118, 0.122, 0.100, 0.034], brush, 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 33.0,
                eye_el: 0.0,
                eye_size: vec2(0.032, 0.040),
                nose_el: -12.5,
                nose_size: vec3(0.019, 0.023, 0.017),
                mouth: Mouth::Whisker,
                mouth_el: -19.0,
                cheek: vec2(54.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, GALLOP],
                lift: 0.10,
                max_speed: 4.6,
                max_turn: 5.4,
                thrust: 16.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.45, wag: 0.4, floppy: 0.3 },
            voice_hz: 720.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("ember", [0xF9A877, 0xFFF8EE, 0x8A6468, 0xFFF8EE], Pattern::Socks),
    coat("arctic", [0xF3F6FC, 0xFFFFFF, 0xC9D4EA, 0xFFFFFF], Pattern::Socks),
    coat("silver", [0x9AA3BE, 0xEEF1F8, 0x6C7494, 0xEEF1F8], Pattern::Socks),
    coat("fennec", [0xFBE2B8, 0xFFFBF0, 0xDDB582, 0xFFFBF0], Pattern::Socks),
];

const GIGGLE: Mood = Mood::Trick(0);
const SNIFF: Mood = Mood::Trick(1);
const ROLL: Mood = Mood::Trick(2);
const FLOP: Mood = Mood::Trick(3);
const SCRATCH: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Fox",
    ground: "#8fcfb4",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Burrow, wide: 0.29 },
    moves: &[
        Move::new(Mood::Play, "Pounce like a mouser", 2.2).heard(Sound::Play).seen(1.35),
        Move::new(GIGGLE, "Giggle", 2.4).heard(Sound::Call).seen(0.5),
        Move::new(SNIFF, "Sniff around", 3.4).seen(1.15),
        Move::new(ROLL, "Roll about", 3.4).seen(1.35),
        Move::new(FLOP, "Wrap up in its tail", 5.0).seen(0.9),
        Move::new(SCRATCH, "Scratch an ear", 2.6).seen(0.7),
        Move::new(Mood::Nap, "Sleep under its tail", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Do a happy dance", 2.6).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let brush = |p: &mut Posture| {
        p.tail_drop = 1.0;
        p.tail_yaw = 1.05;
        p.tail_sway = 0.38;
    };
    match mood {
        Mood::Idle => {
            a.posture = sit();
            let p = &mut a.posture;
            brush(p);
            p.tail_sway += 0.03 * wave(t, 0.3);
            p.ear_spread = [0.3 * wave(t, 0.21).max(0.0), -0.3 * wave(t, 0.17).max(0.0)];
            p.ear_pitch = [0.15 * wave(t, 0.19), 0.15 * wave(t, 0.23)];
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            brush(p);
            p.tail_sway = 0.52;
            p.tail_curl = 0.05;
        }
        FLOP => {
            a.posture = loaf();
            let p = &mut a.posture;
            brush(p);
            p.bend_yaw = -0.7;
            p.head_yaw = 0.35;
            p.head_roll = 0.12 * wave(t, 0.4);
            p.look = 0.4;
            p.tail_curl = 0.06 * wave(t, 0.8);
            a.eyes = if t > 1.4 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.0, 0.25, 0.46, 0.54]);
            let leap = bump(t, 0.50, 1.12);
            let dive = ramp(t, 0.70, 1.05);
            let back = 1.0 - ramp(t, 1.75, 2.0);
            let stuck = ramp(t, 1.05, 1.12) * back;
            p.lift = -0.06 * crouch + 0.66 * leap + 0.12 * stuck;
            p.pitch = 0.12 * crouch - 0.55 * bump(t, 0.50, 0.82) + 1.05 * dive * back;
            p.bend_pitch = -0.25 * bump(t, 0.5, 0.8) + 0.35 * dive * back;
            p.head_pitch = 0.95 * dive * back;
            p.tuck = ramp(t, 0.52, 0.60) * (1.0 - ramp(t, 1.75, 1.9));
            p.look = 0.0;
            p.twist = 0.22 * wave(t, 5.0) * (stuck + 0.5 * crouch);
            p.tail_yaw = 0.7 * wave(t, 5.0) * stuck;
            p.tail_pitch = 0.4 * stuck;
            for f in &mut p.feet[2..] {
                f.x = -0.10 * leap + 0.05 * wave(t, 5.0) * stuck;
            }
            a.drift = if (0.50..1.1).contains(&t) { 1.1 } else { 0.0 };
            a.snap = 3.0;
        }
        SNIFF => {
            let p = &mut a.posture;
            let down = hold(t, [0.0, 0.4, 2.8, 3.3]);
            p.pitch = 0.22 * down;
            p.neck = 0.30 * down;
            p.head_pitch = (0.50 + 0.07 * wave(t, 3.4)) * down;
            p.head_yaw = 0.45 * wave(t, 0.5) * down;
            p.look = 1.0 - down;
            p.tail_yaw = 0.25 * wave(t, 0.8);
            p.feet[0].z = 0.06 * wave(t, 0.9).max(0.0);
            p.ear_pitch = [0.25 * down; 2];
        }
        GIGGLE => {
            a.posture = sit();
            let p = &mut a.posture;
            let ha = hold(t, [0.1, 0.3, 1.9, 2.2]);
            p.head_pitch = (-0.30 + 0.10 * wave(t, 5.0)) * ha;
            p.stretch = 1.0 + 0.03 * wave(t, 5.0) * ha;
            p.mouth = (0.65 + 0.35 * wave(t, 5.0)) * ha;
            p.ear_pitch = [-0.8 * ha; 2];
            p.tail_yaw = 0.7 * wave(t, 2.5) * ha;
            p.look = 0.3;
            a.eyes = if ha > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        SCRATCH => {
            a.posture = sit();
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.45, 2.0, 2.4]);
            let kick = wave(t, 5.5);
            p.roll = 0.20 * go;
            p.feet[3] += vec3(0.16, -0.03, 0.40 + 0.05 * kick) * go;
            p.head_roll = -0.50 * go;
            p.head_yaw = -0.35 * go;
            p.head_pitch = 0.10 * kick * go;
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        ROLL => {
            a.posture = on_back();
            let p = &mut a.posture;
            let side = wave(t, 1.1);
            p.bend_yaw = 0.40 * side;
            p.roll = PI + 0.40 * side;
            p.twist = 0.25 * wave(t - 0.1, 1.1);
            p.tail_yaw = 0.6 * side;
            paddle(p, t, 1.6, 0.05);
            p.mouth = 0.8;
            a.eyes = Eyes::Happy;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let crouch = hold(t, [0.3, 0.5, 0.62, 0.72]);
            let dive = ramp(t, 0.92, 1.28);
            p.den = hold(t, [0.0, 0.45, 1.75, 2.10]);
            p.lift = 0.66 * bump(t, 0.66, 1.40) - 0.06 * crouch;
            p.twist = 0.16 * wave(t, 5.0) * crouch;
            p.pitch = 0.12 * crouch - 0.6 * bump(t, 0.66, 1.0) + 1.45 * dive;
            p.bend_pitch = 0.3 * dive;
            p.head_pitch = 1.2 * dive;
            p.look = 1.0 - ramp(t, 0.6, 0.7);
            p.tuck = ramp(t, 0.66, 0.74);
            p.sink = (c.tall + 0.75) * ramp(t, 1.16, 1.62);
            p.feet[2].x = -0.12 * dive;
            p.feet[3].x = -0.12 * dive;
            a.scatter = (t < 0.4 || (1.2..1.45).contains(&t)).then_some(Glyph::Dust);
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.ear_pitch = [0.3 * wave(t, 2.0); 2];
        }
        _ => {
            let p = &mut a.posture;
            let step = wave(t, 2.6);
            p.feet[0].z = 0.09 * step.max(0.0);
            p.feet[1].z = 0.09 * (-step).max(0.0);
            p.pitch = -0.10;
            p.lift = 0.03 * step.abs();
            p.tail_yaw = 0.8 * wave(t, 3.0);
            p.head_roll = 0.22 * wave(t, 1.3);
            p.ear_pitch = [-0.6; 2];
            p.mouth = 0.6;
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
