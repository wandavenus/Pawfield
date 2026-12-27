use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.19, 0.0, 0.415),
            waist: vec3(-0.01, 0.0, 0.420),
            neck: vec3(0.155, 0.0, 0.460),
            atlas: vec3(0.225, 0.0, 0.555),
            jaw: vec3(0.32, 0.0, 0.590),
            vertebrae: [7, 13, 7, 3, 20],
        },
        thorax: [vec3(0.090, 0.0, 0.375), vec3(0.170, 0.142, 0.165)],
        belly: [vec3(-0.06, 0.0, 0.385), vec3(0.160, 0.122, 0.124)],
        rump: [vec3(-0.190, 0.0, 0.385), vec3(0.138, 0.130, 0.138)],
        throat: [0.150, 0.140],
        head: [vec3(0.255, 0.0, 0.670), vec3(0.195, 0.232, 0.185)],
        ear: vec3(0.230, 0.130, 0.800),
        tail_from: vec3(-0.295, 0.0, 0.440),
        tail_to: vec3(-0.785, 0.0, 0.440),
        tail_rest: vec2(-0.55, 0.12),
        fore: Limb::new(
            vec3(0.11, 0.076, 0.46),
            vec3(0.145, 0.080, 0.0),
            [0.7, 1.0, 1.08, 0.48],
            0.94,
            80.0,
            28.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.20, 0.074, 0.385),
            vec3(-0.205, 0.086, 0.0),
            [0.0, 1.0, 1.05, 0.75],
            0.85,
            68.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.078, 0.058, 0.047, 0.045],
            paw: vec3(0.066, 0.055, 0.043),
            toes: 0.014,
            paint: Paint::Light,
        },
        hind_flesh: Flesh {
            girth: [0.098, 0.062, 0.045, 0.044],
            paw: vec3(0.066, 0.055, 0.043),
            toes: 0.016,
            paint: Paint::Light,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.370, 0.0, 0.632), vec3(0.525, 0.0, 0.612)],
        [0.086, 0.050],
        Paint::Light,
        0.045,
    ));
    p.push(cone(
        JAW,
        [vec3(0.340, 0.0, 0.575), vec3(0.485, 0.0, 0.568)],
        [0.060, 0.036],
        Paint::Light,
        0.022,
    ));
    both(&mut p, [HEAD, HEAD], |b, s| {
        cone(
            b,
            [vec3(0.290, 0.120 * s, 0.610), vec3(0.215, 0.222 * s, 0.560)],
            [0.115, 0.066],
            Paint::Light,
            0.05,
        )
    });
    pointed_ears(&mut p, vec3(0.230, 0.130, 0.800), vec3(0.225, 0.165, 0.945), [0.080, 0.022]);
    p.push(ball(THORAX, vec3(0.165, 0.0, 0.420), vec3(0.115, 0.130, 0.145), Paint::Light, 0.05));
    f.tail_parts([0.052, 0.078, 0.094, 0.094, 0.078, 0.028], [Paint::Fur; TAIL_LINKS], 1.0, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 31.0,
                eye_el: 2.0,
                eye_size: vec2(0.031, 0.038),
                nose_el: -10.0,
                nose_size: vec3(0.022, 0.029, 0.020),
                mouth: Mouth::Whisker,
                mouth_el: -18.0,
                cheek: vec2(54.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.11,
                max_speed: 4.2,
                max_turn: 4.8,
                thrust: 20.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.4, wag: 0.5, floppy: 0.3 },
            voice_hz: 300.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("timber", [0xA9B1C9, 0xF8F7FA, 0x7A83A3, 0xF8F7FA], Pattern::Wolf),
    coat("snow", [0xF1F3FA, 0xFFFFFF, 0xCAD3E8, 0xFFFFFF], Pattern::Wolf),
    coat("dusk", [0x8F87B5, 0xEFE9F8, 0x676092, 0xEFE9F8], Pattern::Wolf),
    coat("sand", [0xE8CBA8, 0xFFF8EC, 0xBE9A78, 0xFFF8EC], Pattern::Wolf),
    // Office Dudul addition: the fox "silver" tones on the wolf pattern.
    coat("silver", [0x9AA3BE, 0xEEF1F8, 0x6C7494, 0xEEF1F8], Pattern::Wolf),
];

const AWOO: Mood = Mood::Trick(0);
const SCRATCH: Mood = Mood::Trick(1);
const SNIFF: Mood = Mood::Trick(2);
const DIG: Mood = Mood::Trick(3);
const SHAKE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Wolf",
    ground: "#a9b4e8",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Burrow, wide: 0.32 },
    moves: &[
        Move::new(AWOO, "Awoo", 3.4).heard(Sound::Call).seen(1.1),
        Move::new(Mood::Play, "Play bow", 1.8).heard(Sound::Play).seen(1.2),
        Move::new(SCRATCH, "Roll in something", 3.4).seen(1.35),
        Move::new(SNIFF, "Follow a scent", 3.4).seen(1.15),
        Move::new(DIG, "Dig", 2.8).seen(1.1),
        Move::new(SHAKE, "Shake off the snow", 1.8).seen(1.0),
        Move::new(Mood::Nap, "Sleep nose under tail", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Bounce like a pup", 2.6).heard(Sound::Happy).seen(0.8),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = sit();
            let p = &mut a.posture;
            p.tail_drop = 1.0;
            p.tail_yaw = 0.55 + 0.18 * wave(t, 0.5);
            p.tail_sway = 0.16;
            if c.variant.is_multiple_of(3) {
                p.head_roll = 0.30 * hold(t % 5.0, [0.6, 0.9, 2.4, 2.8]);
            }
            p.ear_pitch = [0.15 * wave(t, 0.19), 0.15 * wave(t, 0.23)];
            p.ear_spread = [0.35 * flick(t, 4.3, 0.0), 0.35 * flick(t, 5.9, 1.4)];
        }
        AWOO => {
            a.posture = sit();
            let p = &mut a.posture;
            let up = hold(t, [0.15, 0.75, 2.6, 3.2]);
            let sing = hold(t, [0.55, 0.85, 2.45, 2.75]);
            p.head_pitch = -(1.02 + 0.03 * wave(t, 4.5) * sing) * up;
            p.neck = -0.42 * up;
            p.pitch -= 0.10 * up;
            p.stretch = 1.0 + (0.05 + 0.008 * wave(t, 5.0)) * sing;
            p.mouth = 0.55 * sing;
            p.ear_pitch = [-0.75 * up; 2];
            p.tail_drop = 1.0;
            p.look = 1.0 - up;
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            p.tail_sway = 0.52;
            p.ear_pitch = [-0.5 + 0.4 * flick(t, 5.0, 0.0), -0.5];
        }
        Mood::Play => {
            let p = &mut a.posture;
            let bow = hold(t, [0.0, 0.2, 1.0, 1.2]);
            let side = bump(t, 1.15, 1.65);
            stretch_out(p, bow);
            p.pitch += 0.08 * bow - 0.15 * side;
            p.lift += 0.26 * side;
            p.tuck = side;
            p.yaw = 0.5 * wave(t, 1.6) * bow;
            p.tail_yaw = 0.6 * wave(t, 4.0);
            p.mouth = 0.8;
            p.tongue = 0.8 * bow;
            a.snap = 2.0;
        }
        SCRATCH => {
            a.posture = on_back();
            let p = &mut a.posture;
            let side = wave(t, 1.0);
            p.roll = PI + 0.45 * side;
            p.twist = 0.35 * wave(t - 0.12, 1.0);
            p.bend_yaw = 0.35 * side;
            p.tail_yaw = 0.5 * side;
            paddle(p, t, 1.3, 0.06);
            p.mouth = 0.7;
            p.tongue = 0.7;
            a.eyes = Eyes::Happy;
        }
        SNIFF => {
            let p = &mut a.posture;
            let down = hold(t, [0.0, 0.5, 2.7, 3.2]);
            p.pitch = 0.14 * down;
            p.neck = 0.45 * down;
            p.head_pitch = (0.42 + 0.05 * wave(t, 3.0)) * down;
            p.head_yaw = 0.55 * wave(t, 0.4) * down;
            p.bend_yaw = 0.25 * wave(t, 0.4) * down;
            p.look = 1.0 - down;
            p.feet[1].z = 0.05 * wave(t, 0.8).max(0.0);
            p.ear_pitch = [0.2 * down; 2];
        }
        DIG => {
            let p = &mut a.posture;
            let busy = hold(t, [0.1, 0.3, 2.2, 2.6]);
            dig(p, t, busy);
            a.scatter = (busy > 0.5).then_some(Glyph::Dust);
            a.snap = 3.0;
        }
        SHAKE => {
            let p = &mut a.posture;
            let s = hold(t, [0.05, 0.3, 1.2, 1.6]);
            p.twist = 0.40 * wave(t, 5.0) * s;
            p.head_roll = 0.50 * wave(t + 0.05, 5.0) * s;
            p.tail_yaw = 0.7 * wave(t - 0.08, 5.0) * s;
            p.look = 1.0 - s;
            a.scatter = (s > 0.6 && t.rem_euclid(0.16) < 0.03).then_some(Glyph::Dust);
            a.eyes = if s > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let round = ramp(t, 0.0, 1.05);
            let down = ramp(t, 0.95, 1.30);
            let step = wave(t, 3.6) * (1.0 - down);
            *p = Posture { settle: down, flat: [down; 2], ..Posture::STAND };
            p.den = hold(t, [0.0, 0.60, 1.80, 2.10]);
            p.yaw = TAU * round;
            p.bend_yaw = 0.95 * hold(t, [0.0, 0.3, 2.0, 2.2]) + 0.3 * down;
            p.head_yaw = 0.35;
            p.head_pitch = 0.25;
            p.look = 0.0;
            for (leg, turn) in [1.0, -1.0, -1.0, 1.0].into_iter().enumerate() {
                p.feet[leg].z = 0.07 * (step * turn).max(0.0);
            }
            p.tail_drop = down;
            p.tail_yaw = 0.8 * down;
            p.tail_sway = 0.40 * down;
            p.tuck = down;
            p.sink = (c.tall + 0.75) * ramp(t, 1.28, 1.78);
            a.scatter = (t < 0.5 || (1.3..1.5).contains(&t)).then_some(Glyph::Dust);
            a.eyes = if t > 1.1 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.ear_pitch = [0.2; 2];
        }
        _ => {
            let p = &mut a.posture;
            let hop = wave(t, 1.6);
            p.lift = 0.12 * hop.abs();
            p.tuck = hop.abs().min(1.0) * 0.8;
            p.pitch = 0.16 * wave(t, 1.6);
            p.tail_yaw = 0.8 * wave(t, 3.6);
            p.head_roll = 0.18 * wave(t, 0.9);
            p.ear_pitch = [-0.4; 2];
            p.mouth = 0.7;
            p.tongue = 0.8;
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
