use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.010, 0.064, 0.205),
        vec3(0.020, 0.078, 0.0),
        [0.0, 0.70, 1.00, 0.35],
        0.70,
        30.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.062, 0.044, 0.032, 0.030],
        paw: vec3(0.052, 0.048, 0.026),
        toes: 0.004,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.045, 0.0, 0.225),
            waist: vec3(-0.025, 0.0, 0.310),
            neck: vec3(0.005, 0.0, 0.450),
            atlas: vec3(0.020, 0.0, 0.525),
            jaw: vec3(0.190, 0.0, 0.575),
            vertebrae: [12, 7, 1, 13, 7],
        },
        thorax: [vec3(0.010, 0.0, 0.375), vec3(0.142, 0.158, 0.155)],
        belly: [vec3(0.000, 0.0, 0.285), vec3(0.142, 0.158, 0.145)],
        rump: [vec3(-0.030, 0.0, 0.220), vec3(0.125, 0.135, 0.115)],
        throat: [0.130, 0.130],
        head: [vec3(0.045, 0.0, 0.620), vec3(0.190, 0.205, 0.182)],
        ear: vec3(0.02, 0.0, 0.775),
        tail_from: vec3(-0.120, 0.0, 0.200),
        tail_to: vec3(-0.400, 0.0, 0.075),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.0, 0.142, 0.440),
            bones: [0.100, 0.115, 0.125],
            folded: [vec3(-0.30, 0.42, -1.0), vec3(-0.42, 0.02, -1.0), vec3(-0.75, -0.18, -0.9)],
        }),
    };
    let mut p = f.body();
    both(&mut p, [limb(2, TOES), limb(3, TOES)], |b, s| {
        let toe = mirror(vec3(0.052, 0.058, 0.026), s);
        cone(b, [toe, toe + vec3(0.036, -0.010 * s, -0.002)], [0.026, 0.022], Paint::Accent, 0.014)
    });
    both(&mut p, [limb(2, TOES), limb(3, TOES)], |b, s| {
        let toe = mirror(vec3(0.046, 0.108, 0.026), s);
        cone(b, [toe, toe + vec3(0.034, 0.006 * s, -0.002)], [0.026, 0.022], Paint::Accent, 0.014)
    });
    p.push(ball(HEAD, vec3(0.226, 0.0, 0.628), vec3(0.046, 0.054, 0.052), Paint::Accent, 0.012));
    for (from, to, wide) in [
        (vec3(0.236, 0.0, 0.626), vec3(0.282, 0.0, 0.590), [0.050, 0.040]),
        (vec3(0.282, 0.0, 0.590), vec3(0.292, 0.0, 0.530), [0.040, 0.026]),
        (vec3(0.292, 0.0, 0.530), vec3(0.272, 0.0, 0.486), [0.026, 0.011]),
    ] {
        p.push(cone(HEAD, [from, to], wide, Paint::Accent, 0.02));
    }
    p.push(cone(
        JAW,
        [vec3(0.210, 0.0, 0.556), vec3(0.238, 0.0, 0.540)],
        [0.032, 0.022],
        Paint::Accent,
        0.008,
    ));
    cheeks(&mut p, vec3(0.075, 0.105, 0.570), vec3(0.110, 0.105, 0.100), Paint::Fur);
    for (bone, root, tip) in [
        (EAR_L, vec3(0.055, 0.0, 0.770), vec3(-0.050, 0.0, 0.885)),
        (EAR_R, vec3(0.000, 0.0, 0.775), vec3(-0.130, 0.0, 0.840)),
    ] {
        p.push(cone(bone, [root, tip], [0.040, 0.023], Paint::Light, 0.03));
    }
    feathers(&f, [0.050, 0.046, 0.042, 0.038, 0.032, 0.020], 0.55, &mut p);
    wings(&f, [0.050, 0.066, 0.056, 0.026], 0.44, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 42.0,
                eye_el: 4.0,
                eye_size: vec2(0.029, 0.035),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Beak,
                mouth_el: -14.0,
                cheek: vec2(58.0, -17.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE, Stride { froude: 0.5, rest: 0.0, ..PERCH_HOP }],
                lift: 0.07,
                sway: 0.20,
                flutter: 0.80,
                max_speed: 2.5,
                max_turn: 4.4,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.5, wag: 0.3, floppy: 0.4 },
            voice_hz: 880.0,
        },
    );
    Blueprint { neck_ring: 0.150, ..bird }
}

pub fn feathers(f: &Frame, radii: [f32; TAIL_LINKS + 1], squash: f32, parts: &mut Vec<Part>) {
    let at = f.tail();
    let flat = (at[TAIL_LINKS] - at[0]).cross(Vec3::Y);
    for i in 0..TAIL_LINKS {
        let ends = [at[i], at[i + 1]];
        parts.push(fin(TAIL + i, ends, [radii[i], radii[i + 1]], flat, squash, Paint::Dark, 0.03));
    }
}

const COATS: &[Coat] = &[
    coat("budgie", [0xB9E49C, 0xFFF0A0, 0x86C6B8, 0xF9BE8E], Pattern::Hood),
    coat("sky", [0xAAD6F8, 0xFFFFFF, 0x94A4DC, 0xF9C99C], Pattern::Hood),
    coat("cockatiel", [0xD3D4E0, 0xFFEFA6, 0xA6A8BE, 0xF9AE88], Pattern::Hood),
    coat("sunset", [0xFFDD8C, 0xFBB394, 0x92CFB0, 0xFFE3C4], Pattern::Hood),
    coat("galah", [0xF8B8C6, 0xFDE4E8, 0xB7B9D0, 0xFFE9CF], Pattern::Hood),
];

const TALK: Mood = Mood::Trick(0);
const HANG: Mood = Mood::Trick(1);
const STRETCH: Mood = Mood::Trick(2);
const CREST: Mood = Mood::Trick(3);
const WAVE: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Parrot",
    ground: "#8ed3c1",
    grip: Grip::Flap,
    den: Den { kind: Kind::Box, wide: 0.31 },
    moves: &[
        Move::new(TALK, "Whistle and chat", 3.0).heard(Sound::Call).seen(0.7),
        Move::new(HANG, "Hang upside down", 4.4).seen(0.2),
        Move::new(STRETCH, "Stretch its wings", 3.6).seen(0.3),
        Move::new(CREST, "Show off its crest", 2.6).heard(Sound::Greet).seen(0.9),
        Move::new(WAVE, "Wave a foot", 2.8).seen(0.3),
        Move::new(Mood::Play, "Flap and squawk", 1.7).heard(Sound::Play).seen(0.5),
        Move::new(Mood::Nap, "Sleep on one foot", f32::INFINITY).seen(0.4),
        Move::new(Mood::Happy, "Bob to the beat", 3.2).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

fn crest(p: &mut Posture, raise: f32) {
    p.ear_pitch = [0.95 * raise, 0.80 * raise];
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            let p = &mut a.posture;
            p.head_roll = 0.40 * sometimes(t, 0.16, 0.5) - 0.32 * sometimes(t, 0.11, 0.6);
            crest(p, 0.7 * sometimes(t, 0.13, 0.55));
            p.roll = 0.04 * wave(t, 0.3);
            p.tail_yaw = 0.35 * flick(t, 5.1, 0.0);
            p.twist = 0.10 * flick(t, 5.1, 0.0);
            a.snap = 1.5;
        }
        Mood::Nap => {
            let p = &mut a.posture;
            let grind = 1.0 - ramp(t, 2.2, 3.0);
            p.mouth = 0.22 * wave(t, 3.2).max(0.0) * grind;
            p.feet[2] = vec3(0.02, -0.02, 0.10);
            p.roll = 0.07 + 0.02 * wave(t, 0.2);
            p.stretch = 0.92;
            p.head_pitch = 0.08;
            p.head_roll = 0.16;
            crest(p, -0.25);
        }
        TALK => {
            let p = &mut a.posture;
            let on = hold(t, [0.05, 0.3, 2.4, 2.8]);
            let whistle = hold(t, [0.15, 0.25, 0.75, 0.9]) + hold(t, [1.9, 2.0, 2.35, 2.5]);
            let chat = hold(t, [1.0, 1.08, 1.7, 1.8]);
            p.mouth = 0.7 * whistle + (0.45 + 0.45 * wave(t, 5.0)) * chat;
            p.head_pitch = -0.22 * whistle + 0.08 * wave(t, 2.5) * chat;
            p.head_roll = 0.45 * chat;
            p.stretch = 1.0 + 0.06 * whistle;
            p.roll = 0.06 * wave(t, 1.25) * chat;
            crest(p, 0.4 * on + 0.6 * whistle);
            flap(p, 0.16 * whistle, 0.0);
            a.eyes = if whistle > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.0;
        }
        HANG => {
            let p = &mut a.posture;
            let over = hold(t, [0.35, 0.85, 3.35, 3.85]);
            let held = hold(t, [0.9, 1.2, 3.0, 3.3]);
            let fly = bump(t, 0.10, 1.0) + bump(t, 3.2, 4.1);
            p.roll = PI * over + 0.16 * wave(t - 0.9, 0.95) * held;
            p.lift = 0.40 * hold(t, [0.10, 0.75, 3.45, 4.0]);
            p.tuck = hold(t, [0.10, 0.25, 3.80, 4.0]);
            p.prop = hold(t, [0.60, 0.85, 3.25, 3.45]);
            p.head_roll = -0.30 * wave(t - 1.1, 0.95) * held;
            p.look = 1.0 - over;
            p.mouth = 0.6 * bump(t, 1.5, 2.0) + 0.6 * bump(t, 2.1, 2.6);
            flap(p, 0.75 * fly.min(1.0) + 0.45 * held, 0.7 * wave(t, 5.0) * fly);
            crest(p, 0.8 * held);
            a.eyes = if held > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.2;
        }
        STRETCH => {
            let p = &mut a.posture;
            let up = hold(t, [0.10, 0.55, 1.15, 1.55]);
            let out = hold(t, [1.65, 2.15, 2.85, 3.35]);
            p.spread = [up + out, up];
            p.wings = [0.75 * up - 0.35 * out, 0.75 * up];
            p.pitch = 0.18 * up;
            p.head_pitch = -0.10 * up;
            p.stretch = 1.0 + 0.06 * up;
            p.roll = 0.12 * out;
            p.feet[2] = vec3(-0.10, 0.07, 0.03) * out;
            p.head_yaw = -0.35 * out;
            p.tail_yaw = -0.35 * out;
            p.look = 1.0 - up.max(out);
            a.eyes = if up.max(out) > 0.7 { Eyes::Happy } else { Eyes::Open };
            a.snap = 1.8;
        }
        CREST => {
            let p = &mut a.posture;
            let up = hold(t, [0.10, 0.22, 0.80, 1.05]) + hold(t, [1.15, 1.28, 2.05, 2.40]);
            crest(p, 1.15 * up);
            p.stretch = 1.0 + 0.09 * up;
            p.head_pitch = -0.16 * up;
            p.head_yaw = 0.35 * hold(t, [1.15, 1.3, 2.0, 2.3]) - 0.20 * hold(t, [0.1, 0.25, 0.8, 1.0]);
            p.mouth = 0.6 * bump(t, 0.15, 0.55) + 0.6 * bump(t, 1.2, 1.6);
            p.look = 1.0 - 0.7 * up;
            flap(p, 0.30 * up, 0.0);
            a.snap = 3.6;
        }
        WAVE => {
            let p = &mut a.posture;
            let up = hold(t, [0.10, 0.45, 2.2, 2.6]);
            p.feet[2] = vec3(0.17, 0.10 + 0.05 * wave(t, 2.2), 0.25 + 0.03 * wave(t + 0.1, 2.2)) * up;
            p.roll = 0.13 * up;
            p.pitch = -0.08 * up;
            p.head_roll = -0.26 * up;
            p.mouth = 0.5 * bump(t, 0.6, 1.0) + 0.5 * bump(t, 1.2, 1.6);
            crest(p, 0.7 * up);
            a.eyes = if up > 0.7 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let fly = hold(t, [0.15, 0.50, 1.05, 1.50]);
            let open = (fly * 4.0).min(1.0);
            p.lift = (0.36 + 0.04 * wave(t, 2.4)) * fly;
            p.tuck = (fly * 5.0).min(1.0);
            p.stretch = 1.0 - 0.10 * bump(t, 0.0, 0.18) - 0.07 * bump(t, 1.45, 1.65);
            flap(p, open, (0.15 + 0.80 * wave(t, 5.0)) * open);
            p.pitch = -0.12 * fly;
            p.roll = 0.12 * wave(t, 1.2) * fly;
            p.tail_pitch = 0.25 * fly;
            p.mouth = 0.9 * open;
            crest(p, open);
            a.snap = 4.0;
        }
        Mood::Hide => {
            let p = &mut a.posture;
            let leap = hold(t, [0.42, 0.52, 1.02, 1.16]);
            p.den = hold(t, [0.0, 0.40, 1.80, 2.12]);
            p.tuck = ramp(t, 0.0, 0.10);
            p.lift = 0.62 * bump(t, 0.0, 1.30);
            flap(p, 0.75 * leap, 0.7 * wave(t, 6.0) * leap);
            p.stretch = 1.0 - 0.10 * bump(t, 1.18, 1.45);
            p.head_yaw = 0.7 * wave(t - 1.2, 2.2) * hold(t, [1.15, 1.22, 1.48, 1.56]);
            crest(p, leap - 0.3 * ramp(t, 1.4, 1.6));
            p.sink = 0.16 * ramp(t, 1.0, 1.2) + (c.tall + 0.7) * ramp(t, 1.50, 1.80);
            p.look = 1.0 - ramp(t, 0.4, 0.6);
            a.snap = 3.4;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.2;
            p.sink -= 0.22 * hold(t, [0.2, 0.45, 1.1, 1.2]);
            let peek = hold(t, [0.45, 0.60, 1.0, 1.1]);
            let out = bump(t, 1.08, 1.70);
            crest(p, peek.max(out));
            flap(p, 0.8 * out, 0.7 * wave(t, 6.0) * out);
        }
        _ => {
            let p = &mut a.posture;
            let beat = (0.5 + 0.5 * wave(t, 2.0)).powi(2);
            let side = wave(t, 0.5).clamp(-0.6, 0.6) / 0.6;
            p.stretch = 1.03 - 0.13 * beat;
            p.pitch = 0.16 * beat;
            p.head_pitch = 0.42 * beat - 0.12;
            p.neck = 0.18 * beat;
            p.roll = 0.13 * side;
            p.head_roll = 0.18 * side;
            p.feet[2].z = 0.05 * (-side).max(0.0) * (1.0 - beat);
            p.feet[3].z = 0.05 * side.max(0.0) * (1.0 - beat);
            crest(p, 1.0 - 0.6 * beat);
            flap(p, 0.22 + 0.12 * beat, 0.0);
            p.look = 0.3;
            a.eyes = Eyes::Happy;
            a.snap = 3.2;
        }
    }
}
