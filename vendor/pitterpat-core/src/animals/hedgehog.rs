use super::*;
use crate::model::{BALLED_AT, BALLED_UP};
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.15, 0.0, 0.235),
            waist: vec3(-0.01, 0.0, 0.265),
            neck: vec3(0.125, 0.0, 0.250),
            atlas: vec3(0.170, 0.0, 0.300),
            jaw: vec3(0.26, 0.0, 0.300),
            vertebrae: [7, 15, 6, 3, 12],
        },
        thorax: [vec3(0.075, 0.0, 0.212), vec3(0.165, 0.158, 0.150)],
        belly: [vec3(-0.04, 0.0, 0.212), vec3(0.190, 0.185, 0.165)],
        rump: [vec3(-0.150, 0.0, 0.205), vec3(0.160, 0.165, 0.150)],
        throat: [0.125, 0.125],
        head: [vec3(0.225, 0.0, 0.345), vec3(0.165, 0.175, 0.145)],
        ear: vec3(0.215, 0.125, 0.425),
        tail_from: vec3(-0.300, 0.0, 0.165),
        tail_to: vec3(-0.340, 0.0, 0.155),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.10, 0.082, 0.215),
            vec3(0.140, 0.088, 0.0),
            [0.6, 0.9, 0.9, 0.35],
            0.90,
            66.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.15, 0.090, 0.200),
            vec3(-0.115, 0.102, 0.0),
            [0.0, 0.95, 0.95, 0.60],
            0.76,
            24.0,
            0.0,
            vec3(1.0, 0.2, 0.0),
        ),
        fore_flesh: Flesh {
            girth: [0.064, 0.054, 0.045, 0.042],
            paw: vec3(0.052, 0.045, 0.035),
            toes: 0.012,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.090, 0.064, 0.046, 0.043],
            paw: vec3(0.056, 0.046, 0.035),
            toes: 0.012,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    bare_paws(&mut p, Paint::Dark);
    p.push(cone(HEAD, [vec3(0.320, 0.0, 0.320), vec3(0.452, 0.0, 0.330)], [0.086, 0.036], Paint::Fur, 0.06));
    p.push(ball(JAW, vec3(0.350, 0.0, 0.275), vec3(0.056, 0.048, 0.028), Paint::Light, 0.03));
    cheeks(&mut p, vec3(0.255, 0.098, 0.312), vec3(0.110, 0.095, 0.085), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.245, 0.140 * s, 0.440), vec3(0.028, 0.044, 0.044), Paint::Fur, 0.012)
    });
    quills(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 40.0,
                eye_el: 4.0,
                eye_size: vec2(0.027, 0.032),
                nose_el: -3.0,
                nose_size: vec3(0.018, 0.022, 0.018),
                mouth: Mouth::Whisker,
                mouth_el: -14.0,
                cheek: vec2(56.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT],
                lift: 0.055,
                supple: 0.5,
                sway: 0.06,
                max_speed: 2.4,
                max_turn: 4.0,
                thrust: 8.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.85, wag: 0.05, floppy: 0.2 },
            voice_hz: 700.0,
        },
    )
}

struct Row {
    lean: f32,
    around: &'static [f32],
    long: f32,
}

const ROWS: [Row; 5] = [
    Row { lean: 52.0, around: &[-66.0, -30.0, 30.0, 66.0], long: 0.100 },
    Row { lean: 22.0, around: &[-78.0, -47.0, -16.0, 16.0, 47.0, 78.0], long: 0.115 },
    Row { lean: -10.0, around: &[-68.0, -34.0, 0.0, 34.0, 68.0], long: 0.120 },
    Row { lean: -42.0, around: &[-80.0, -48.0, -16.0, 16.0, 48.0, 80.0], long: 0.115 },
    Row { lean: -72.0, around: &[-60.0, 0.0, 60.0], long: 0.105 },
];

fn quills(parts: &mut Vec<Part>) {
    let middle = vec3(-0.035, 0.0, 0.230);
    let dome = vec3(0.225, 0.200, 0.185);
    parts.push(ball(
        LUMBAR,
        middle + vec3(0.0, 0.0, 0.030),
        dome * vec3(0.98, 0.97, 0.92),
        Paint::Dark,
        0.03,
    ));
    for row in &ROWS {
        let lean = row.lean.to_radians();
        for around in row.around {
            let round = around.to_radians();
            let out = vec3(lean.sin(), lean.cos() * round.sin(), lean.cos() * round.cos());
            let at = middle + out * dome;
            let bone = if at.x > 0.06 {
                THORAX
            } else if at.x > -0.12 {
                LUMBAR
            } else {
                PELVIS
            };
            let tip = at + (out + vec3(-0.65, 0.0, 0.0)).normalize() * row.long;
            parts.push(cone(bone, [at - out * 0.02, tip], [0.062, 0.022], Paint::Quill, 0.018));
        }
    }
    let crown = vec3(0.170, 0.0, 0.365);
    let cap = vec3(0.125, 0.158, 0.135);
    parts.push(ball(HEAD, crown, cap, Paint::Dark, 0.02));
    for (lean, around) in
        [(26.0f32, -52.0f32), (30.0, -18.0), (30.0, 18.0), (26.0, 52.0), (-14.0, -34.0), (-14.0, 34.0)]
    {
        let (lean, round) = (lean.to_radians(), around.to_radians());
        let out = vec3(lean.sin(), lean.cos() * round.sin(), lean.cos() * round.cos());
        let at = crown + out * cap;
        let tip = at + (out + vec3(-0.75, 0.0, 0.0)).normalize() * 0.095;
        parts.push(cone(HEAD, [at - out * 0.025, tip], [0.056, 0.022], Paint::Quill, 0.018));
    }
}

const COATS: &[Coat] = &[
    coat("classic", [0xF3DCC4, 0xFFF6E9, 0xA58A80, 0xF6E3CB], Pattern::Countershade),
    coat("snowflake", [0xFFF6EE, 0xFFFFFF, 0xD5CFDF, 0xFFFFFF], Pattern::Plain),
    coat("cinnamon", [0xFBE2CC, 0xFFF8EE, 0xDB9F7C, 0xFFE6CC], Pattern::Countershade),
    coat("blackberry", [0xE6D9E8, 0xFBF6FC, 0x8C80A8, 0xD9CDEE], Pattern::Countershade),
];

const BALL: Mood = Mood::Trick(0);
const UNROLL: Mood = Mood::Trick(1);
const HUFF: Mood = Mood::Trick(2);
const SNUFFLE: Mood = Mood::Trick(3);
const WIGGLE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Hedgehog",
    ground: "#d9c08c",
    grip: Grip::Ball,
    den: Den { kind: Kind::Burrow, wide: 0.29 },
    moves: &[
        Move::new(BALL, "Roll into a ball", 5.0).seen(1.1),
        Move::new(UNROLL, "Unroll on its back", 5.4).seen(0.7),
        Move::new(HUFF, "Huff and puff", 3.0).heard(Sound::Call).seen(0.7),
        Move::new(SNUFFLE, "Snuffle about", 4.0).seen(1.2),
        Move::new(WIGGLE, "Wiggle its bottom", 2.6).seen(1.9),
        Move::new(Mood::Play, "Roll like a pine cone", 2.0).heard(Sound::Play).seen(1.35),
        Move::new(Mood::Nap, "Splat and snooze", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Purr", 3.2).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

const CENTRE: f32 = 0.250;
const TIPS: f32 = 0.045;

pub(crate) fn balled(much: f32, turn: f32) -> Posture {
    let (sin, cos) = turn.sin_cos();
    Posture {
        pitch: turn,
        lift: (BALLED_UP + TIPS - CENTRE + BALLED_AT.x * sin - BALLED_AT.z * cos) * much,
        tuck: much,
        prop: much,
        bend_pitch: 1.35 * much,
        neck: 2.2 * much,
        head_pitch: turn + 3.0 * much,
        stretch: 1.0 - 0.04 * much,
        look: 1.0 - much,
        ear_pitch: [-0.5 * much; 2],
        feet: [
            vec3(-0.06, -0.035, 0.12) * much,
            vec3(-0.06, 0.035, 0.12) * much,
            vec3(0.08, -0.040, 0.12) * much,
            vec3(0.08, 0.040, 0.12) * much,
        ],
        ..Posture::STAND
    }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let sniff = 0.05 * wave(t, 4.5) * sometimes(t, 0.24, -0.4);
    match mood {
        Mood::Idle => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.head_pitch = 0.05 + sniff;
            p.head_yaw = 0.30 * wave(t, 0.13);
            p.look = 0.6;
            p.stretch = 1.0 + 0.012 * wave(t, 0.7);
            p.ear_spread = [0.3 * flick(t, 4.7, 0.0), 0.3 * flick(t, 6.1, 2.0)];
        }
        BALL => {
            let shut = hold(t, [0.15, 0.60, 3.6, 4.3]);
            let rock = hold(t, [0.6, 0.7, 1.4, 2.4]);
            let peep = hold(t, [2.7, 2.9, 3.0, 3.2]);
            a.posture = balled(shut, 0.30 * wave(t - 0.6, 0.9) * rock - 0.25 * peep);
            let p = &mut a.posture;
            p.lift += 0.10 * bump(t, 0.20, 0.55);
            p.roll = 0.06 * wave(t, 6.0) * peep;
            p.head_yaw = 0.45 * wave(t, 0.8) * hold(t, [4.0, 4.2, 4.6, 4.9]);
            a.eyes = if shut > 0.35 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.2;
        }
        UNROLL => {
            let shut = ramp(t, 0.0, 0.5) - ramp(t, 1.3, 2.0) + hold(t, [4.4, 4.9, 5.0, 5.4]);
            let over = hold(t, [0.6, 1.3, 4.4, 5.0]);
            let open = (over - shut).max(0.0);
            a.posture = balled(shut, 0.0);
            let p = &mut a.posture;
            p.settle = open;
            p.lift = p.lift * (1.0 - over) + (0.06 + 0.05 * shut) * over;
            p.tuck = shut.max(over);
            p.roll = PI * over + 0.18 * wave(t, 0.6) * open;
            p.head_pitch += 0.50 * open;
            p.bend_pitch += 0.36 * open;
            for (i, f) in p.feet.iter_mut().enumerate() {
                *f += vec3(0.02, 0.0, 0.02 + 0.03 * wave(t + i as f32 * 0.4, 0.8)) * open;
            }
            p.mouth = 0.45 * open;
            p.look = 0.0;
            a.eyes = if open > 0.5 { Eyes::Happy } else { Eyes::Asleep };
            a.snap = 1.8;
        }
        HUFF => {
            a.posture = loaf();
            let p = &mut a.posture;
            let cross = hold(t, [0.1, 0.35, 2.4, 2.8]);
            let puff = bump((t - 0.35).rem_euclid(0.62), 0.0, 0.30) * hold(t, [0.3, 0.4, 2.2, 2.4]);
            p.head_pitch = 0.42 * cross - 0.10 * puff;
            p.neck = 0.25 * cross;
            p.bend_pitch = 0.34 * cross;
            p.stretch = 1.0 + 0.04 * cross + 0.08 * puff;
            p.lift = 0.07 * puff;
            p.ear_pitch = [-0.5 * cross; 2];
            p.look = 0.3 * (1.0 - cross);
            a.scatter = (puff > 0.75).then_some(Glyph::Dust);
            a.snap = 3.4;
        }
        SNUFFLE => {
            let p = &mut a.posture;
            let down = hold(t, [0.0, 0.4, 3.3, 3.8]);
            p.pitch = 0.16 * down;
            p.neck = 0.30 * down;
            p.head_pitch = (0.38 + 0.08 * wave(t, 4.0)) * down;
            p.head_yaw = 0.55 * wave(t, 0.55) * down;
            p.bend_yaw = 0.22 * wave(t, 0.55) * down;
            p.roll = 0.04 * wave(t, 2.2) * down;
            p.look = 1.0 - down;
            for (i, f) in p.feet.iter_mut().enumerate() {
                let beat = t * 2.2 * TAU + if i == 0 || i == 3 { 0.0 } else { PI };
                f.x = 0.035 * beat.sin() * down;
                f.z = 0.035 * beat.cos().max(0.0) * down;
            }
            a.drift = 0.16 * down;
            a.snap = 1.8;
        }
        WIGGLE => {
            let p = &mut a.posture;
            let go = hold(t, [0.1, 0.3, 2.1, 2.4]);
            let shake = wave(t, 2.8) * go;
            p.pitch = 0.16 * go;
            p.bend_yaw = 0.34 * shake;
            p.twist = 0.26 * shake;
            p.roll = 0.10 * shake;
            p.head_yaw = -0.95 * go;
            p.head_pitch = -0.10 * go;
            p.feet[2].z = 0.04 * shake.max(0.0);
            p.feet[3].z = 0.04 * (-shake).max(0.0);
            p.look = 0.0;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Play => {
            let shut = hold(t, [0.05, 0.28, 1.50, 1.75]);
            a.posture = balled(shut, 2.0 * TAU * ramp(t, 0.22, 1.55));
            let p = &mut a.posture;
            p.lift += 0.12 * bump(t, 0.10, 0.36) + 0.05 * bump(t, 0.75, 1.0);
            p.head_roll = 0.22 * wave(t - 1.6, 2.2) * hold(t, [1.65, 1.7, 1.8, 2.0]);
            p.look = 0.0;
            a.drift = 1.2 * hold(t, [0.25, 0.40, 1.30, 1.55]);
            a.eyes = if shut > 0.3 { Eyes::Asleep } else { Eyes::Happy };
            a.snap = 4.0;
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.88;
            p.head_pitch = 0.16 + 0.05 * wave(t, 0.3);
            p.neck = 0.20;
            p.head_roll = 0.10;
            p.feet[0] = vec3(0.10, 0.05, 0.0);
            p.feet[1] = vec3(0.10, -0.05, 0.0);
            p.feet[2] = vec3(-0.16, 0.03, 0.0);
            p.feet[3] = vec3(-0.16, -0.03, 0.0);
            p.ear_pitch = [-0.4; 2];
        }
        Mood::Hide => {
            let shut = ramp(t, 0.35, 0.75);
            a.posture = balled(shut, TAU * ramp(t, 0.80, 1.60));
            let p = &mut a.posture;
            p.den = hold(t, [0.0, 0.50, 1.80, 2.12]);
            p.lift += 0.14 * bump(t, 0.35, 0.85) + 0.12 * bump(t, 0.90, 1.25);
            p.sink = (c.tall + 0.75) * ramp(t, 1.10, 1.62);
            a.scatter = (t < 0.40 || (1.15..1.4).contains(&t)).then_some(Glyph::Dust);
            a.eyes = if shut > 0.4 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.head_pitch = 0.12 * wave(t, 4.0) * hold(t, [0.45, 0.55, 1.0, 1.1]);
        }
        _ => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 1.0 + 0.010 * wave(t, 12.0);
            p.pitch = -0.16;
            p.head_pitch = -0.24;
            p.head_roll = 0.20 * wave(t, 0.7);
            p.feet[0].z = 0.05 * wave(t, 1.4).max(0.0);
            p.feet[1].z = 0.05 * (-wave(t, 1.4)).max(0.0);
            p.mouth = 0.5;
            p.look = 0.0;
            a.eyes = Eyes::Happy;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Input, Pet};
    use crate::wear::Accessory;

    #[test]
    fn a_rolled_up_hedgehog_fits_inside_its_ball() {
        let mut pet = Pet::new(Species::Hedgehog, 0, Accessory::None, 7);
        pet.start(BALL);
        for _ in 0..150 {
            pet.update(1.0 / 60.0, Input::default());
        }
        let b = &pet.model.blueprint;
        let bones = pet.pose().bones(b);
        let middle = bones[LUMBAR].transform_point3(b.centre + BALLED_AT);
        let out = pet.model.body.vertices.iter().map(|v| {
            let on = |i: usize| bones[usize::from(v.bones[i])].transform_point3(v.pos) * v.weights[i];
            (on(0) + on(1) + on(2)).distance(middle)
        });
        let furthest = out.fold(0.0, f32::max);
        assert!(furthest < BALLED_UP + 0.07, "something sticks out by {}", furthest - BALLED_UP);
    }
}
