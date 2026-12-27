use super::duck::wings;
use super::parrot::feathers;
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.030, 0.066, 0.225),
        vec3(0.020, 0.082, 0.0),
        [0.0, 0.50, 0.80, 0.65],
        0.86,
        62.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.050, 0.034, 0.022, 0.020],
        paw: vec3(0.060, 0.042, 0.020),
        toes: 0.014,
        paint: Paint::Dark,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.090, 0.0, 0.310),
            waist: vec3(-0.030, 0.0, 0.325),
            neck: vec3(0.010, 0.0, 0.390),
            atlas: vec3(0.020, 0.0, 0.440),
            jaw: vec3(0.200, 0.0, 0.462),
            vertebrae: [13, 6, 1, 12, 7],
        },
        thorax: [vec3(0.000, 0.0, 0.345), vec3(0.215, 0.225, 0.200)],
        belly: [vec3(-0.015, 0.0, 0.325), vec3(0.215, 0.225, 0.195)],
        rump: [vec3(-0.070, 0.0, 0.325), vec3(0.165, 0.175, 0.155)],
        throat: [0.165, 0.160],
        head: [vec3(0.025, 0.0, 0.475), vec3(0.232, 0.232, 0.200)],
        ear: vec3(0.02, 0.0, 0.66),
        tail_from: vec3(-0.210, 0.0, 0.340),
        tail_to: vec3(-0.425, 0.0, 0.362),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.060, 0.226, 0.415),
            bones: [0.075, 0.095, 0.095],
            folded: [vec3(-0.70, 0.26, -0.62), vec3(-0.80, -0.02, -0.55), vec3(-0.92, -0.16, -0.38)],
        }),
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.262, 0.0, 0.468), vec3(0.336, 0.0, 0.456)],
        [0.035, 0.013],
        Paint::Accent,
        0.006,
    ));
    p.push(cone(
        JAW,
        [vec3(0.258, 0.0, 0.456), vec3(0.316, 0.0, 0.448)],
        [0.028, 0.012],
        Paint::Accent,
        0.006,
    ));
    feathers(&f, [0.036, 0.036, 0.040, 0.044, 0.044, 0.030], 0.55, &mut p);
    wings(&f, [0.052, 0.070, 0.058, 0.024], 0.44, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 37.0,
                eye_el: 4.0,
                eye_size: vec2(0.027, 0.032),
                nose_el: 0.0,
                nose_size: Vec3::ZERO,
                mouth: Mouth::Beak,
                mouth_el: -8.0,
                cheek: vec2(54.0, -14.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[PERCH_HOP],
                lift: 0.08,
                flutter: 0.75,
                max_speed: 2.6,
                max_turn: 5.0,
                thrust: 10.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.4, wag: 0.5, floppy: 0.3 },
            voice_hz: 1500.0,
        },
    );
    Blueprint { neck_ring: 0.232, ..bird }
}

const COATS: &[Coat] = &[
    coat("robin", [0xD0B096, 0xFFF8EE, 0xA07F6C, 0xFFD58E], Pattern::Robin),
    coat("snow", [0xFFFEFC, 0xFFFFFF, 0x8E8298, 0xFACB95], Pattern::Plain),
    coat("longtail", [0xFFFBFA, 0xFFFFFF, 0x857A92, 0xFACB95], Pattern::Brow),
    coat("bluetit", [0xFCE9A0, 0xFFFFFF, 0x7C92C0, 0xF9CF9A], Pattern::Cap),
    coat("canary", [0xFFEB94, 0xFFFBDD, 0xF6B98A, 0xF8B07C], Pattern::Plain),
];

const PUFF: Mood = Mood::Trick(0);
const SING: Mood = Mood::Trick(1);
const BATH: Mood = Mood::Trick(2);
const TILT: Mood = Mood::Trick(3);
const PECK: Mood = Mood::Trick(4);

pub const HABITS: Habits = Habits {
    name: "Birb",
    ground: "#c3b1e1",
    grip: Grip::Flap,
    den: Den { kind: Kind::Pond, wide: 0.33 },
    moves: &[
        Move::new(PUFF, "Puff into a ball", 3.4).seen(0.3),
        Move::new(SING, "Sing its heart out", 3.0).heard(Sound::Call).seen(0.75),
        Move::new(BATH, "Splash in a bird bath", 4.2).seen(0.6),
        Move::new(TILT, "Tilt its head", 3.0).seen(0.1),
        Move::new(PECK, "Peck up crumbs", 2.6).seen(1.1),
        Move::new(Mood::Play, "Flutter up", 1.7).heard(Sound::Play).seen(0.5),
        Move::new(Mood::Nap, "Doze as a fluffball", f32::INFINITY).seen(0.5),
        Move::new(Mood::Happy, "Hop for joy", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perched() -> Posture {
    Posture { settle: 1.0, stretch: 0.95, ..Posture::STAND }
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant.is_multiple_of(3) {
                a.posture = perched();
            }
            let p = &mut a.posture;
            p.head_roll = 0.34 * sometimes(t, 0.21, 0.45) - 0.30 * sometimes(t, 0.13, 0.55);
            p.head_yaw = 0.30 * sometimes(t + 1.3, 0.17, 0.5);
            p.tail_pitch = 0.30 * flick(t, 3.1, 0.0).abs();
            flap(p, 0.18 * flick(t, 5.3, 1.0).abs(), 0.0);
            a.snap = 2.2;
        }
        Mood::Nap => {
            a.posture = perched();
            let p = &mut a.posture;
            p.stretch = 0.92;
            p.head_pitch = 0.20;
            p.head_roll = 0.16;
            p.tail_pitch = -0.45;
        }
        PUFF => {
            let p = &mut a.posture;
            let round = hold(t, [0.3, 0.9, 2.3, 2.6]);
            let shake = bump(t, 2.45, 3.25);
            p.settle = round;
            p.stretch = 1.0 + 0.14 * bump(t, 0.0, 0.55) - 0.05 * round;
            p.head_pitch = 0.10 * round;
            p.neck = 0.10 * round;
            p.twist = 0.03 * wave(t, 9.0) * round + 0.36 * wave(t, 6.0) * shake;
            flap(p, 0.10 * round + 0.35 * shake, 0.2 * wave(t, 6.0) * shake);
            p.look = 1.0 - 0.7 * round;
            a.eyes = if round > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        SING => {
            let p = &mut a.posture;
            let up = hold(t, [0.05, 0.35, 2.4, 2.8]);
            let phrase =
                [0.15, 1.05, 1.80].map(|s| hold(t, [s, s + 0.08, s + 0.52, s + 0.64])).iter().sum::<f32>();
            p.head_pitch = -0.34 * up - 0.10 * phrase;
            p.head_yaw = 0.24 * wave(t, 0.55) * up;
            p.pitch = -0.10 * up;
            p.stretch = 1.0 + (0.06 + 0.02 * wave(t, 8.0)) * phrase;
            p.mouth = (0.75 + 0.35 * wave(t, 8.0)) * phrase;
            flap(p, 0.16 * phrase, 0.10 * wave(t, 8.0) * phrase);
            p.tail_pitch = -0.25 * phrase;
            p.look = 1.0 - 0.8 * up;
            a.eyes = if phrase > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        BATH => {
            let p = &mut a.posture;
            let wet = hold(t, [0.45, 0.80, 3.05, 3.35]);
            let splash = hold(t, [0.9, 1.0, 1.5, 1.7]) + hold(t, [2.1, 2.2, 2.75, 2.95]);
            let dip = bump(t, 0.75, 1.15) + bump(t, 1.65, 2.2);
            let shake = bump(t, 3.45, 4.1);
            p.den = hold(t, [0.0, 0.4, 3.35, 3.8]);
            p.lift = 0.14 * bump(t, 0.25, 0.7) + 0.16 * bump(t, 3.0, 3.45);
            p.sink = 0.15 * wet;
            p.pitch = 0.42 * dip;
            p.head_pitch = 0.65 * dip - 0.15 * splash;
            p.look = 1.0 - dip.max(splash).min(1.0);
            p.twist = 0.22 * wave(t, 6.5) * splash + 0.36 * wave(t, 6.0) * shake;
            p.tail_yaw = 0.5 * wave(t, 6.5) * (splash + shake);
            flap(p, 0.85 * splash + 0.35 * shake, (0.10 + 0.65 * wave(t, 6.5)) * splash);
            a.eyes = if splash > 0.4 { Eyes::Happy } else { Eyes::Open };
            a.scatter = (splash > 0.6 && t.rem_euclid(0.16) < 0.05).then_some(Glyph::Bubble);
            a.snap = 3.4;
        }
        TILT => {
            let p = &mut a.posture;
            let one = hold(t, [0.10, 0.26, 1.05, 1.20]);
            let two = hold(t, [1.15, 1.32, 2.35, 2.60]);
            p.head_roll = 0.62 * one - 0.70 * two;
            p.roll = 0.06 * one - 0.08 * two;
            p.head_yaw = 0.12 * one - 0.12 * two;
            p.stretch = 1.0 + 0.04 * (one + two);
            p.lift = 0.07 * bump(t, 1.12, 1.36);
            a.snap = 3.0;
        }
        PECK => {
            let p = &mut a.posture;
            let down = [0.25, 0.65, 1.35, 1.75].map(|s| bump(t, s, s + 0.36)).iter().sum::<f32>();
            p.pitch = 0.78 * down;
            p.head_pitch = 0.80 * down;
            p.tail_pitch = 0.20 * down;
            p.look = 1.0 - down.min(1.0);
            p.lift = 0.09 * bump(t, 1.05, 1.33);
            p.mouth = 0.4 * bump(t, 2.1, 2.3) + 0.4 * bump(t, 2.3, 2.5);
            a.drift = if (1.05..1.33).contains(&t) { 0.5 } else { 0.0 };
            a.eyes = if t > 2.1 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let fly = hold(t, [0.15, 0.55, 1.05, 1.50]);
            let open = (fly * 4.0).min(1.0);
            p.lift = (0.44 + 0.05 * wave(t, 2.6)) * fly;
            p.tuck = (fly * 5.0).min(1.0);
            p.stretch = 1.0 - 0.12 * bump(t, 0.0, 0.18) - 0.08 * bump(t, 1.45, 1.65);
            flap(p, open, (0.10 + 0.85 * wave(t, 7.0)) * open);
            p.pitch = -0.22 * fly;
            p.tail_pitch = -0.3 * fly;
            p.mouth = 0.6 * open;
            a.eyes = if open > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        Mood::Hide => {
            plunge(c, a, 0.32);
            let p = &mut a.posture;
            let up = hold(t, [0.56, 0.66, 0.98, 1.12]);
            flap(p, 0.95 * up, 0.8 * wave(t, 7.0) * up);
            p.head_roll = 0.35 * hold(t, [0.10, 0.22, 0.42, 0.54]);
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.pitch *= 0.4;
            let out = bump(t, 1.08, 1.55);
            let shake = bump(t, 1.45, 1.98);
            p.twist = 0.36 * wave(t, 6.0) * shake;
            flap(p, 0.95 * out + 0.3 * shake, 0.7 * wave(t, 7.0) * out);
            a.scatter = (1.12..1.4).contains(&t).then_some(Glyph::Bubble);
        }
        _ => {
            let p = &mut a.posture;
            let hop = wave(t, 1.25).abs();
            let side = if ((t * 2.5) as u32).is_multiple_of(2) { 1.0 } else { -1.0 };
            p.lift = 0.15 * hop;
            p.tuck = (hop * 2.0).min(0.7);
            p.stretch = 0.92 + 0.12 * hop;
            p.roll = 0.13 * side * hop;
            p.head_roll = -0.16 * side * hop;
            p.tail_yaw = 0.4 * wave(t, 2.5);
            flap(p, 0.55 * hop, 0.5 * wave(t, 5.0) * hop);
            a.eyes = Eyes::Happy;
            a.snap = 3.2;
        }
    }
}
