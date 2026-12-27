use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.185, 0.0, 0.365),
            waist: vec3(-0.01, 0.0, 0.375),
            neck: vec3(0.150, 0.0, 0.390),
            atlas: vec3(0.205, 0.0, 0.470),
            jaw: vec3(0.285, 0.0, 0.500),
            vertebrae: [7, 13, 6, 4, 16],
        },
        thorax: [vec3(0.070, 0.0, 0.340), vec3(0.165, 0.150, 0.148)],
        belly: [vec3(-0.06, 0.0, 0.335), vec3(0.175, 0.165, 0.155)],
        rump: [vec3(-0.180, 0.0, 0.342), vec3(0.150, 0.148, 0.146)],
        throat: [0.135, 0.120],
        head: [vec3(0.248, 0.0, 0.585), vec3(0.160, 0.172, 0.162)],
        ear: vec3(0.205, 0.145, 0.625),
        tail_from: vec3(-0.335, 0.0, 0.380),
        tail_to: vec3(-0.400, 0.0, 0.350),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.100, 0.082, 0.370),
            vec3(0.130, 0.086, 0.0),
            [0.7, 1.0, 0.95, 0.42],
            0.93,
            80.0,
            25.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.185, 0.084, 0.325),
            vec3(-0.180, 0.092, 0.0),
            [0.0, 1.0, 1.0, 0.68],
            0.85,
            70.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.074, 0.050, 0.042, 0.041],
            paw: vec3(0.050, 0.047, 0.040),
            toes: 0.007,
            paint: Paint::Accent,
        },
        hind_flesh: Flesh {
            girth: [0.090, 0.054, 0.042, 0.041],
            paw: vec3(0.050, 0.047, 0.040),
            toes: 0.007,
            paint: Paint::Accent,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.345, 0.0, 0.545), vec3(0.092, 0.100, 0.078), Paint::Accent, 0.05));
    p.push(ball(JAW, vec3(0.335, 0.0, 0.492), vec3(0.070, 0.074, 0.042), Paint::Accent, 0.03));
    fleece(&mut p);
    side_ears(&mut p, vec3(0.205, 0.145, 0.632), vec3(0.180, 0.268, 0.584), [0.046, 0.031]);
    hooves(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 43.0,
                eye_el: 2.0,
                eye_size: vec2(0.028, 0.034),
                nose_el: -13.0,
                nose_size: vec3(0.012, 0.018, 0.012),
                mouth: Mouth::Whisker,
                mouth_el: -21.0,
                cheek: vec2(56.0, -12.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.085,
                supple: 0.5,
                sway: 0.05,
                max_speed: 3.3,
                max_turn: 4.2,
                thrust: 11.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.7, wag: 0.4, floppy: 0.35 },
            voice_hz: 300.0,
        },
    )
}

fn fleece(parts: &mut Vec<Part>) {
    const ROWS: [(usize, f32, f32, f32); 5] = [
        (THORAX, 0.150, 0.350, 0.110),
        (THORAX, 0.055, 0.350, 0.146),
        (LUMBAR, -0.050, 0.348, 0.158),
        (PELVIS, -0.155, 0.350, 0.150),
        (PELVIS, -0.250, 0.352, 0.105),
    ];
    for (row, (bone, x, z, r)) in ROWS.into_iter().enumerate() {
        for i in 0..7 {
            let turn = (i as f32 - 3.0 + if row % 2 == 0 { 0.0 } else { 0.45 }) * 0.68;
            let out = vec3(0.0, turn.sin(), turn.cos());
            let at = vec3(x, 0.0, z) + out * vec3(1.0, r * 1.16, r * 1.10);
            parts.push(ball(bone, at, vec3(0.066, 0.064, 0.062), Paint::Fur, 0.009));
        }
    }
    const TOPKNOT: [(Vec3, f32); 6] = [
        (vec3(0.262, 0.0, 0.752), 0.066),
        (vec3(0.245, 0.074, 0.730), 0.056),
        (vec3(0.245, -0.074, 0.730), 0.056),
        (vec3(0.170, 0.040, 0.742), 0.064),
        (vec3(0.170, -0.044, 0.738), 0.064),
        (vec3(0.116, 0.0, 0.670), 0.072),
    ];
    for (at, r) in TOPKNOT {
        parts.push(ball(HEAD, at, Vec3::splat(r), Paint::Light, 0.009));
    }
    parts.push(ball(NECK, vec3(0.200, 0.0, 0.420), vec3(0.090, 0.110, 0.075), Paint::Fur, 0.03));
    parts.push(ball(TAIL, vec3(-0.362, 0.0, 0.366), Vec3::splat(0.056), Paint::Fur, 0.016));
}

const COATS: &[Coat] = &[
    coat("cloud", [0xFFF9EE, 0xFFFDF8, 0xB99A8E, 0xFFDCC8], Pattern::Fleece),
    coat("suffolk", [0xFFF6E8, 0xFFFCF4, 0x64566C, 0x7E6E86], Pattern::Fleece),
    coat("cocoa", [0xC79E88, 0xD6B09A, 0x7F6057, 0xF3D3BC], Pattern::Fleece),
    coat("candyfloss", [0xFFD0DC, 0xFFDDE6, 0xC98FA6, 0xFFF1EA], Pattern::Fleece),
];

const COUNT: Mood = Mood::Trick(0);
const SPRONK: Mood = Mood::Trick(1);
const GRAZE: Mood = Mood::Trick(2);
const BAA: Mood = Mood::Trick(3);
const FLUFF: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Sheep",
    ground: "#b4dba6",
    grip: Grip::Belly,
    den: Den { kind: Kind::Hay, wide: 0.40 },
    moves: &[
        Move::new(COUNT, "Count itself to sleep", 6.0).seen(0.8),
        Move::new(SPRONK, "Spring like a lamb", 2.6).heard(Sound::Play).seen(1.2),
        Move::new(BAA, "Baa", 2.0).heard(Sound::Call).seen(0.8),
        Move::new(GRAZE, "Nibble the grass", 5.0).seen(1.1),
        Move::new(FLUFF, "Fluff up its wool", 2.4).seen(0.9),
        Move::new(Mood::Play, "Butt heads with nobody", 2.2).heard(Sound::Play).seen(1.3),
        Move::new(Mood::Nap, "Be a cloud", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Wag its tail", 2.6).heard(Sound::Happy).seen(1.5),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(2) {
                a.posture = loaf();
            }
            let p = &mut a.posture;
            p.head_roll = 0.05 * wave(t, 1.5) * sometimes(t, 0.17, 0.0);
            p.mouth = 0.25 * wave(t, 1.5).max(0.0) * sometimes(t, 0.17, 0.0);
            p.tail_yaw = 0.6 * flick(t, 3.1, 0.0);
            p.ear_spread = [0.45 * flick(t, 3.7, 0.0), 0.45 * flick(t, 5.1, 1.2)];
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.tuck = 1.0;
            p.neck = 0.45;
            p.head_pitch = 0.30;
            p.stretch = 0.96;
            p.ear_pitch = [0.30; 2];
        }
        COUNT => {
            a.posture = loaf();
            let p = &mut a.posture;
            let sleepy = ramp(t, 0.5, 4.4);
            let nod = bump(t, 1.0, 1.7) + bump(t, 2.2, 2.9) + bump(t, 3.4, 4.1);
            p.head_pitch = -0.12 * nod + 0.36 * sleepy;
            p.neck = 0.40 * sleepy;
            p.look = 1.0 - sleepy;
            a.eyes = if t > 3.6 || nod < 0.3 && t > 1.0 { Eyes::Asleep } else { Eyes::Open };
            a.scatter = (t > 1.0 && t.rem_euclid(1.2) < 0.05).then_some(Glyph::Zed);
            a.snap = 0.8;
        }
        SPRONK => {
            let p = &mut a.posture;
            for from in [0.15, 0.90, 1.65] {
                let up = bump(t, from, from + 0.62);
                p.lift += 0.30 * up;
                p.tuck = p.tuck.max((up * 2.0).min(1.0) * 0.4);
                p.feet[0].x += 0.06 * up;
                p.feet[1].x += 0.06 * up;
                p.feet[2].x -= 0.08 * up;
                p.feet[3].x -= 0.08 * up;
                p.stretch -= 0.10 * bump(t, from + 0.58, from + 0.74);
            }
            p.twist = 0.22 * wave(t, 0.67);
            p.ear_pitch = [-0.3; 2];
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
        GRAZE => {
            let down = hold(t, [0.1, 0.7, 4.2, 4.8]);
            graze(&mut a.posture, t, 0.52, down);
            let p = &mut a.posture;
            p.head_pitch += 0.06 * wave(t, 3.0) * down;
            p.feet[0].x = 0.06 * ramp(t, 2.0, 2.4) * down;
        }
        BAA => {
            let p = &mut a.posture;
            let sing = hold(t, [0.10, 0.28, 0.95, 1.2]);
            p.head_pitch = (-0.30 + 0.03 * wave(t, 9.0)) * sing;
            p.mouth = 0.85 * sing;
            p.stretch = 1.0 + 0.04 * sing;
            p.ear_pitch = [-0.3 * sing; 2];
            p.look = 1.0 - 0.6 * sing;
            a.eyes = if sing > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        FLUFF => {
            let p = &mut a.posture;
            let s = hold(t, [0.10, 0.30, 1.4, 1.8]);
            p.twist = 0.26 * wave(t, 5.0) * s;
            p.stretch = 1.0 - 0.10 * hold(t, [1.4, 1.7, 2.0, 2.3]);
            p.head_roll = 0.30 * wave(t + 0.05, 5.0) * s;
            p.ear_spread = [0.6 * wave(t, 5.0) * s; 2];
            p.look = 1.0 - s;
            a.scatter = (s > 0.6 && t.rem_euclid(0.2) < 0.03).then_some(Glyph::Dust);
            a.eyes = if s > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.2;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let back = hold(t, [0.1, 0.5, 0.75, 0.9]) + hold(t, [1.1, 1.4, 1.55, 1.7]);
            let hit = bump(t, 0.78, 1.10) + bump(t, 1.58, 1.95);
            p.head_pitch = 0.55 * (back + hit).min(1.0);
            p.neck = 0.25 * back;
            p.pitch = -0.10 * back + 0.18 * hit;
            p.lift = 0.06 * hit;
            p.feet[0].x = -0.05 * back + 0.10 * hit;
            p.feet[1].x = -0.05 * back + 0.10 * hit;
            p.look = 1.0 - (back + hit).min(1.0);
            a.drift = 0.12 * hit - 0.06 * back;
            a.snap = 3.0;
        }
        Mood::Hide => {
            plunge(c, a, 0.36);
            let p = &mut a.posture;
            p.pitch *= 0.55;
            p.head_pitch *= 0.5;
            p.ear_pitch = [-0.6 * bump(t, 0.6, 1.2); 2];
            a.scatter = (1.02..1.45).contains(&t).then_some(Glyph::Dust);
        }
        Mood::Emerge => {
            pop_up(c, a);
            a.posture.twist = 0.24 * wave(t, 5.0) * bump(t, 1.4, 1.9);
        }
        _ => {
            let p = &mut a.posture;
            p.tail_yaw = 0.9 * wave(t, 5.0);
            p.twist = 0.09 * wave(t, 5.0);
            p.lift = 0.05 * wave(t, 1.8).max(0.0);
            p.head_pitch = -0.16;
            p.head_yaw = -0.5 * hold(t, [0.3, 0.6, 1.9, 2.3]);
            p.ear_pitch = [-0.2; 2];
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
    }
}
