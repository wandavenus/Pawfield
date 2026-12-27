use super::*;
use glam::{vec2, vec3};

const HORN: Paint = Paint::Fixed(vec3(0.99, 0.94, 0.83));
const UDDER: Paint = Paint::Fixed(vec3(1.0, 0.76, 0.79));

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.21, 0.0, 0.405),
            waist: vec3(-0.01, 0.0, 0.415),
            neck: vec3(0.165, 0.0, 0.430),
            atlas: vec3(0.225, 0.0, 0.520),
            jaw: vec3(0.300, 0.0, 0.535),
            vertebrae: [7, 13, 6, 5, 18],
        },
        thorax: [vec3(0.090, 0.0, 0.350), vec3(0.185, 0.160, 0.168)],
        belly: [vec3(-0.06, 0.0, 0.340), vec3(0.195, 0.172, 0.162)],
        rump: [vec3(-0.205, 0.0, 0.352), vec3(0.165, 0.158, 0.158)],
        throat: [0.142, 0.132],
        head: [vec3(0.255, 0.0, 0.630), vec3(0.172, 0.190, 0.168)],
        ear: vec3(0.215, 0.155, 0.695),
        tail_from: vec3(-0.352, 0.0, 0.425),
        tail_to: vec3(-0.672, 0.0, 0.425),
        tail_rest: vec2(-1.22, -0.03),
        fore: Limb::new(
            vec3(0.11, 0.086, 0.39),
            vec3(0.145, 0.092, 0.0),
            [0.7, 1.0, 0.95, 0.42],
            0.93,
            80.0,
            25.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.205, 0.088, 0.350),
            vec3(-0.205, 0.098, 0.0),
            [0.0, 1.0, 1.0, 0.70],
            0.85,
            70.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.084, 0.062, 0.050, 0.047],
            paw: vec3(0.057, 0.053, 0.044),
            toes: 0.008,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.104, 0.068, 0.048, 0.046],
            paw: vec3(0.057, 0.053, 0.044),
            toes: 0.008,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.378, 0.0, 0.568), vec3(0.108, 0.136, 0.094), Paint::Accent, 0.045));
    p.push(ball(JAW, vec3(0.362, 0.0, 0.512), vec3(0.088, 0.104, 0.050), Paint::Accent, 0.035));
    p.push(ball(HEAD, vec3(0.262, 0.0, 0.792), vec3(0.062, 0.076, 0.036), Paint::Fur, 0.03));
    both(&mut p, [HEAD, HEAD], |b, s| {
        cone(b, [vec3(0.225, 0.092 * s, 0.770), vec3(0.232, 0.140 * s, 0.850)], [0.036, 0.018], HORN, 0.008)
    });
    side_ears(&mut p, vec3(0.215, 0.155, 0.700), vec3(0.195, 0.292, 0.684), [0.058, 0.034]);
    p.push(ball(PELVIS, vec3(-0.150, 0.0, 0.200), vec3(0.074, 0.082, 0.049), UDDER, 0.012));
    let tail = [Paint::Fur, Paint::Fur, Paint::Fur, Paint::Fur, Paint::Dark];
    f.tail_parts([0.032, 0.025, 0.021, 0.020, 0.036, 0.044], tail, 1.0, &mut p);
    hooves(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 44.0,
                eye_el: 7.0,
                eye_size: vec2(0.030, 0.036),
                nose_el: -14.0,
                nose_size: vec3(0.0, 0.052, 0.017),
                mouth: Mouth::Whisker,
                mouth_el: -29.0,
                cheek: vec2(58.0, -8.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.075,
                supple: 0.4,
                sway: 0.05,
                max_speed: 3.1,
                max_turn: 3.6,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.75, wag: 0.25, floppy: 0.45 },
            voice_hz: 165.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("dairy", [0xFFFCF7, 0xFFFFFF, 0x6E6078, 0xFFC1C6], Pattern::Holstein),
    coat("caramel", [0xE9BD92, 0xFFF1DE, 0x9B7261, 0xFBE3D0], Pattern::Countershade),
    coat("strawberry", [0xFFF9F3, 0xFFFFFF, 0xD99A83, 0xFFC9CB], Pattern::Holstein),
    coat("highland", [0xE8A273, 0xF9CFA6, 0xA86B52, 0xF9D3BD], Pattern::Plain),
];

const CUD: Mood = Mood::Trick(0);
const DAISY: Mood = Mood::Trick(1);
const GRAZE: Mood = Mood::Trick(2);
const MOO: Mood = Mood::Trick(3);
const SWISH: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Cow",
    ground: "#a5d29a",
    grip: Grip::Belly,
    den: Den { kind: Kind::Hay, wide: 0.42 },
    moves: &[
        Move::new(DAISY, "Pick a daisy", 5.5).seen(0.8),
        Move::new(MOO, "Moo", 2.4).heard(Sound::Call).seen(1.0),
        Move::new(CUD, "Lie down and chew", 6.0).seen(0.8),
        Move::new(GRAZE, "Graze", 5.0).seen(1.2),
        Move::new(SWISH, "Swish at a fly", 3.0).seen(1.6),
        Move::new(Mood::Play, "Kick up its heels", 2.6).heard(Sound::Play).seen(1.35),
        Move::new(Mood::Nap, "Doze in the meadow", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Skip like it's spring", 2.8).heard(Sound::Happy).seen(0.9),
    ],
    perform,
};

fn chew(p: &mut Posture, t: f32) {
    p.head_roll += 0.07 * wave(t, 1.2);
    p.head_yaw += 0.04 * (t * 1.2 * TAU).cos();
    p.mouth = 0.28 * wave(t, 1.2).max(0.0);
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(3) {
                a.posture = loaf();
            }
            let p = &mut a.posture;
            if c.variant.is_multiple_of(2) {
                chew(p, t);
            }
            p.look = 0.6;
            p.tail_yaw = 0.55 * flick(t, 3.4, 0.0);
            p.ear_spread = [0.40 * flick(t, 4.3, 0.0), 0.40 * flick(t, 5.7, 1.8)];
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.bend_yaw = -0.70;
            p.head_yaw = -0.45;
            p.head_pitch = 0.26;
            p.neck = 0.28;
            p.ear_pitch = [0.25; 2];
            p.tail_yaw = 0.5;
        }
        CUD => {
            a.posture = loaf();
            let p = &mut a.posture;
            chew(p, t);
            p.look = 0.4;
            p.tail_yaw = 0.6 * flick(t, 2.6, 0.0);
            a.eyes = if (1.0..5.0).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        DAISY => {
            let p = &mut a.posture;
            let down = hold(t, [0.1, 0.6, 1.1, 1.6]);
            graze(p, t, 0.55, down);
            p.prop = ramp(t, 0.95, 1.1) * (1.0 - ramp(t, 5.0, 5.3));
            let proud = hold(t, [1.6, 2.0, 4.8, 5.2]);
            p.head_pitch -= 0.14 * proud;
            p.head_roll = 0.20 * wave(t, 0.6) * proud;
            p.ear_spread = [0.25 * wave(t, 1.2) * proud, -0.25 * wave(t, 1.2) * proud];
            a.eyes = if proud > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        GRAZE => {
            let down = hold(t, [0.1, 0.8, 4.2, 4.8]);
            graze(&mut a.posture, t, 0.58, down);
            a.posture.ear_spread = [0.4 * flick(t, 1.9, 0.0), 0.4 * flick(t, 2.7, 1.0)];
        }
        MOO => {
            let p = &mut a.posture;
            let sing = hold(t, [0.10, 0.40, 1.5, 1.9]);
            p.head_pitch = -0.46 * sing;
            p.neck = -0.25 * sing;
            p.mouth = (0.85 + 0.1 * wave(t, 6.0)) * sing;
            p.ear_pitch = [-0.3 * sing; 2];
            p.stretch = 1.0 + 0.04 * sing;
            p.look = 1.0 - sing;
            a.eyes = if sing > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.6;
        }
        SWISH => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.3, 2.4, 2.8]);
            p.tail_yaw = 1.0 * wave(t, 1.8) * go;
            p.tail_pitch = 0.45 * go;
            p.head_yaw = -0.95 * hold(t, [0.7, 1.0, 2.2, 2.6]);
            p.look = 1.0 - go;
            p.ear_spread = [0.6 * wave(t, 3.2) * go, -0.6 * wave(t, 3.2) * go];
            p.twist = 0.07 * wave(t, 7.0) * bump(t, 1.2, 1.9);
            p.feet[2].z = 0.07 * bump(t, 1.7, 2.1);
            a.snap = 2.0;
        }
        Mood::Play => {
            let p = &mut a.posture;
            buck(p, bump(t, 0.25, 0.85));
            buck(p, 0.8 * bump(t, 1.15, 1.75));
            p.lift += 0.10 * bump(t, 0.85, 1.15);
            p.head_roll = 0.22 * wave(t, 1.1);
            p.tail_pitch = 0.9;
            p.tail_yaw = 0.5 * wave(t, 2.0);
            p.look = 0.5;
            p.mouth = 0.5;
            a.snap = 2.6;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let down = ramp(t, 0.40, 0.85);
            *p = Posture { settle: down, flat: [down; 2], ..Posture::STAND };
            chew(p, t);
            p.den = hold(t, [0.0, 0.50, 1.80, 2.10]);
            p.tuck = down;
            p.look = 1.0 - down;
            p.twist = 0.12 * wave(t, 4.0) * hold(t, [0.7, 0.8, 1.2, 1.4]);
            p.ear_pitch = [-0.4 * down; 2];
            p.sink = 0.10 * down + (c.tall + 0.75) * ramp(t, 1.20, 1.75);
            a.eyes = if t > 0.9 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.6;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.5;
            p.lift *= 0.5;
            p.mouth = 0.5 * bump(t, 0.5, 1.1);
        }
        _ => {
            let p = &mut a.posture;
            let beat = wave(t, 1.3);
            p.pitch = 0.20 * beat;
            p.lift = 0.05 + 0.05 * wave(t, 2.6);
            p.feet[0].z = 0.12 * (-beat).max(0.0);
            p.feet[1].z = 0.12 * (-beat).max(0.0);
            p.feet[2].z = 0.12 * beat.max(0.0);
            p.feet[3].z = 0.12 * beat.max(0.0);
            p.tail_yaw = 0.7 * wave(t, 1.3);
            p.tail_pitch = 0.6;
            p.head_roll = 0.12 * wave(t, 0.65);
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
    }
}
