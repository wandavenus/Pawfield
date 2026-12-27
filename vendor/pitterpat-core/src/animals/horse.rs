use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.200, 0.0, 0.470),
            waist: vec3(-0.01, 0.0, 0.470),
            neck: vec3(0.145, 0.0, 0.500),
            atlas: vec3(0.230, 0.0, 0.660),
            jaw: vec3(0.315, 0.0, 0.690),
            vertebrae: [7, 18, 6, 5, 18],
        },
        thorax: [vec3(0.085, 0.0, 0.430), vec3(0.170, 0.142, 0.156)],
        belly: [vec3(-0.055, 0.0, 0.425), vec3(0.175, 0.138, 0.138)],
        rump: [vec3(-0.190, 0.0, 0.438), vec3(0.156, 0.148, 0.154)],
        throat: [0.128, 0.116],
        head: [vec3(0.260, 0.0, 0.752), vec3(0.158, 0.172, 0.158)],
        ear: vec3(0.215, 0.085, 0.880),
        tail_from: vec3(-0.330, 0.0, 0.500),
        tail_to: vec3(-0.740, 0.0, 0.500),
        tail_rest: vec2(-0.95, -0.10),
        fore: Limb::new(
            vec3(0.110, 0.076, 0.470),
            vec3(0.145, 0.080, 0.0),
            [0.7, 1.0, 1.08, 0.55],
            0.94,
            80.0,
            27.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.205, 0.078, 0.430),
            vec3(-0.215, 0.088, 0.0),
            [0.0, 1.0, 1.05, 0.80],
            0.86,
            72.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.080, 0.057, 0.045, 0.044],
            paw: vec3(0.056, 0.052, 0.046),
            toes: 0.010,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.104, 0.064, 0.045, 0.044],
            paw: vec3(0.056, 0.052, 0.046),
            toes: 0.010,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(HEAD, [vec3(0.340, 0.0, 0.712), vec3(0.468, 0.0, 0.658)], [0.110, 0.086], Paint::Fur, 0.05));
    p.push(cone(JAW, [vec3(0.320, 0.0, 0.660), vec3(0.440, 0.0, 0.604)], [0.070, 0.054], Paint::Fur, 0.03));
    pointed_ears(&mut p, vec3(0.215, 0.085, 0.885), vec3(0.225, 0.110, 0.995), [0.054, 0.018]);
    mane(
        &mut p,
        HEAD,
        &[
            (vec3(0.316, 0.012, 0.892), 0.056),
            (vec3(0.262, 0.0, 0.922), 0.062),
            (vec3(0.178, 0.0, 0.898), 0.066),
            (vec3(0.116, 0.0, 0.832), 0.068),
        ],
        Paint::Accent,
    );
    mane(
        &mut p,
        NECK,
        &[
            (vec3(0.088, 0.0, 0.752), 0.066),
            (vec3(0.062, 0.0, 0.676), 0.062),
            (vec3(0.034, 0.0, 0.606), 0.050),
        ],
        Paint::Accent,
    );
    f.tail_parts([0.036, 0.056, 0.068, 0.070, 0.058, 0.022], [Paint::Accent; TAIL_LINKS], 1.0, &mut p);
    hooves(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 45.0,
                eye_el: 4.0,
                eye_size: vec2(0.028, 0.034),
                nose_el: -21.0,
                nose_size: vec3(0.0, 0.042, 0.016),
                mouth: Mouth::Whisker,
                mouth_el: -31.0,
                cheek: vec2(58.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER, GALLOP],
                lift: 0.11,
                supple: 0.8,
                max_speed: 4.0,
                max_turn: 4.6,
                thrust: 17.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.35, wag: 0.4, floppy: 0.35 },
            voice_hz: 260.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("chestnut", [0xD9976F, 0xFFF8EE, 0x7A5850, 0xF7DDB0], Pattern::Blaze),
    coat("bay", [0xB98068, 0xFFF4E8, 0x54434F, 0x6A5360], Pattern::Blaze),
    coat("palomino", [0xF5D092, 0xFFFBF0, 0xA98263, 0xFFFAEE], Pattern::Blaze),
    coat("pinto", [0xFFFAF3, 0xFFFFFF, 0xC08C74, 0x9A7468], Pattern::Holstein),
    coat("moonlight", [0xD5D9EA, 0xFFFFFF, 0x8088A8, 0xF7F7FF], Pattern::Blaze),
];

const REAR: Mood = Mood::Trick(0);
const APPLE: Mood = Mood::Trick(1);
const NEIGH: Mood = Mood::Trick(2);
const PRANCE: Mood = Mood::Trick(3);
const ROLL: Mood = Mood::Trick(4);
const GRAZE: Mood = Mood::Trick(5);

pub const HABITS: Habits = Habits {
    name: "Horse",
    ground: "#d9bd8b",
    grip: Grip::Belly,
    den: Den { kind: Kind::Hay, wide: 0.42 },
    moves: &[
        Move::new(REAR, "Rear up", 2.6).heard(Sound::Call).seen(1.35),
        Move::new(APPLE, "Crunch an apple", 5.0).seen(0.8),
        Move::new(PRANCE, "Prance on the spot", 3.4).seen(1.1),
        Move::new(NEIGH, "Toss its mane", 2.2).heard(Sound::Greet).seen(0.9),
        Move::new(ROLL, "Roll in the dust", 4.0).seen(1.35),
        Move::new(GRAZE, "Graze", 5.0).seen(1.25),
        Move::new(Mood::Play, "Buck", 2.2).heard(Sound::Play).seen(1.35),
        Move::new(Mood::Nap, "Sleep standing up", f32::INFINITY).seen(1.1),
        Move::new(Mood::Happy, "Whicker and nod", 2.8).heard(Sound::Happy).seen(0.9),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            let p = &mut a.posture;
            p.tail_yaw = 0.60 * flick(t, 2.8, 0.0) + 0.10 * wave(t, 0.4);
            p.ear_pitch = [0.25 * wave(t, 0.21), -0.25 * wave(t, 0.17)];
            p.head_pitch = 0.05 + 0.16 * bump(t % 6.1, 3.0, 3.5);
            let rest = sometimes(t, 0.09, 0.2);
            p.feet[2] = vec3(0.045, 0.0, 0.018) * rest;
            p.roll = 0.04 * rest;
        }
        Mood::Nap => {
            let p = &mut a.posture;
            p.neck = 0.42;
            p.head_pitch = 0.34 + 0.05 * wave(t, 0.2);
            p.lift = -0.02;
            p.feet[2] = vec3(0.05, 0.0, 0.020);
            p.roll = 0.05;
            p.ear_spread = [0.35, -0.35];
            p.tail_yaw = 0.3 * flick(t, 6.0, 0.0);
        }
        REAR => {
            let p = &mut a.posture;
            let up = hold(t, [0.2, 0.6, 1.6, 2.1]);
            rear(p, t, up);
            p.lift -= 0.03 * bump(t, 0.0, 0.25);
            p.mouth = 0.8 * up;
            p.tail_pitch = 0.4 * up;
            p.ear_pitch = [-0.3 * up; 2];
            p.look = 1.0 - up;
            a.snap = 2.4;
        }
        APPLE => {
            let p = &mut a.posture;
            let have = hold(t, [0.2, 0.5, 3.0, 3.3]);
            let crunch = wave(t, 2.0) * hold(t, [1.0, 1.2, 4.2, 4.5]);
            p.prop = have * (1.0 - 0.5 * ramp(t, 1.0, 3.0));
            p.head_pitch = -0.16 * have + 0.05 * crunch;
            p.mouth = 0.35 * crunch.max(0.0);
            p.head_roll = 0.08 * crunch;
            p.ear_pitch = [0.25 * have; 2];
            p.tail_yaw = 0.4 * wave(t, 1.0);
            p.look = 0.5;
            a.eyes = if (1.2..4.6).contains(&t) { Eyes::Happy } else { Eyes::Open };
        }
        PRANCE => {
            let p = &mut a.posture;
            let go = hold(t, [0.0, 0.3, 2.9, 3.3]);
            let beat = wave(t, 1.6);
            p.lift = 0.05 * wave(t, 3.2).max(0.0) * go;
            p.neck = -0.15 * go;
            p.head_pitch = 0.32 * go;
            for (i, f) in p.feet.iter_mut().enumerate() {
                let up = if i == 0 || i == 3 { beat } else { -beat };
                f.z = 0.17 * up.max(0.0) * go;
                f.x = if i < 2 { 0.05 } else { 0.0 } * up.max(0.0) * go;
            }
            p.tail_pitch = 0.55 * go;
            p.tail_yaw = 0.25 * wave(t, 1.6) * go;
            p.look = 1.0 - 0.6 * go;
            a.snap = 2.8;
        }
        NEIGH => {
            let p = &mut a.posture;
            let go = hold(t, [0.05, 0.25, 1.5, 1.9]);
            p.head_yaw = 0.45 * wave(t, 1.6) * go;
            p.head_roll = 0.36 * wave(t + 0.08, 1.6) * go;
            p.head_pitch = (-0.18 + 0.20 * wave(t, 3.2)) * go;
            p.neck = -0.12 * go;
            p.mouth = 0.5 * go;
            p.ear_pitch = [-0.2 * go; 2];
            p.look = 1.0 - go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        ROLL => {
            a.posture = on_back();
            let p = &mut a.posture;
            let side = wave(t, 0.7);
            p.roll = PI + 0.60 * side;
            p.bend_yaw = 0.20 * side;
            p.twist = 0.20 * wave(t - 0.15, 0.7);
            p.neck = 0.55;
            p.head_pitch = 0.75;
            paddle(p, t, 1.0, 0.07);
            p.mouth = 0.4;
            a.eyes = Eyes::Happy;
            a.scatter = (t > 0.6 && t.rem_euclid(0.5) < 0.04).then_some(Glyph::Dust);
        }
        GRAZE => {
            let down = hold(t, [0.1, 0.9, 4.1, 4.8]);
            graze(&mut a.posture, t, 0.95, down);
            let p = &mut a.posture;
            p.pitch += 0.06 * down;
            p.feet[0].x = 0.09 * down;
            p.feet[1].x = -0.05 * down;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let first = bump(t, 0.15, 0.75);
            let last = bump(t, 1.15, 1.85);
            buck(p, 1.15 * first);
            rear(p, t, 0.55 * bump(t, 0.72, 1.18));
            buck(p, 1.25 * last);
            p.tail_pitch = 0.7;
            p.tail_yaw = 0.6 * wave(t, 1.8);
            p.look = 0.4;
            p.ear_pitch = [-0.35; 2];
            a.snap = 3.0;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let leap = bump(t, 0.60, 1.18);
            let down = ramp(t, 0.98, 1.25);
            p.den = hold(t, [0.0, 0.40, 1.80, 2.12]);
            p.lift = 0.42 * leap - 0.05 * hold(t, [0.3, 0.5, 0.56, 0.62]);
            p.pitch = -0.40 * bump(t, 0.55, 0.90) + 0.30 * bump(t, 0.90, 1.25);
            p.tuck = ramp(t, 0.60, 0.72);
            p.settle = down;
            p.look = 1.0 - ramp(t, 0.4, 0.6);
            p.neck = 0.5 * down;
            p.head_pitch = 0.4 * down;
            p.tail_pitch = 0.6 * leap;
            p.sink = 0.12 * down + (c.tall + 0.75) * ramp(t, 1.25, 1.78);
            a.scatter = (1.02..1.4).contains(&t).then_some(Glyph::Dust);
            a.snap = 3.0;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.6;
            p.head_roll = 0.35 * wave(t, 3.0) * bump(t, 1.4, 1.95);
        }
        _ => {
            let p = &mut a.posture;
            let nod = wave(t, 1.5);
            p.head_pitch = 0.05 + 0.26 * nod;
            p.neck = 0.12 * nod;
            p.feet[0] = vec3(0.10 * wave(t, 1.5), 0.0, 0.10 * wave(t + 0.17, 1.5).max(0.0));
            p.tail_yaw = 0.55 * wave(t, 1.2);
            p.tail_pitch = 0.3;
            p.ear_pitch = [0.2; 2];
            p.mouth = 0.25 * wave(t, 6.0).max(0.0);
            p.look = 0.6;
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
    }
}
