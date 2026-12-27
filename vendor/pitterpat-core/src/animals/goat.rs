use super::*;
use glam::{vec2, vec3};

const HORN: Paint = Paint::Fixed(vec3(0.86, 0.78, 0.72));

pub fn blueprint() -> Blueprint {
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.180, 0.0, 0.400),
            waist: vec3(-0.01, 0.0, 0.405),
            neck: vec3(0.150, 0.0, 0.430),
            atlas: vec3(0.215, 0.0, 0.535),
            jaw: vec3(0.295, 0.0, 0.560),
            vertebrae: [7, 13, 6, 4, 14],
        },
        thorax: [vec3(0.080, 0.0, 0.360), vec3(0.160, 0.138, 0.156)],
        belly: [vec3(-0.055, 0.0, 0.358), vec3(0.165, 0.150, 0.146)],
        rump: [vec3(-0.178, 0.0, 0.370), vec3(0.140, 0.134, 0.140)],
        throat: [0.120, 0.112],
        head: [vec3(0.240, 0.0, 0.640), vec3(0.160, 0.176, 0.160)],
        ear: vec3(0.205, 0.145, 0.690),
        tail_from: vec3(-0.300, 0.0, 0.440),
        tail_to: vec3(-0.390, 0.0, 0.535),
        tail_rest: vec2(0.0, 0.0),
        fore: Limb::new(
            vec3(0.105, 0.074, 0.410),
            vec3(0.135, 0.078, 0.0),
            [0.7, 1.0, 1.0, 0.45],
            0.94,
            82.0,
            26.0,
            BACK,
        ),
        hind: Limb::new(
            vec3(-0.185, 0.074, 0.360),
            vec3(-0.190, 0.084, 0.0),
            [0.0, 1.0, 1.03, 0.75],
            0.84,
            70.0,
            0.0,
            AHEAD,
        ),
        fore_flesh: Flesh {
            girth: [0.074, 0.053, 0.043, 0.041],
            paw: vec3(0.050, 0.047, 0.040),
            toes: 0.007,
            paint: Paint::Fur,
        },
        hind_flesh: Flesh {
            girth: [0.092, 0.058, 0.042, 0.041],
            paw: vec3(0.050, 0.047, 0.040),
            toes: 0.007,
            paint: Paint::Fur,
        },
        wing: None,
    };
    let mut p = f.body();
    p.push(cone(
        HEAD,
        [vec3(0.335, 0.0, 0.605), vec3(0.420, 0.0, 0.584)],
        [0.092, 0.070],
        Paint::Light,
        0.045,
    ));
    p.push(cone(
        JAW,
        [vec3(0.310, 0.0, 0.548), vec3(0.395, 0.0, 0.535)],
        [0.062, 0.046],
        Paint::Light,
        0.025,
    ));
    p.push(cone(
        JAW,
        [vec3(0.345, 0.0, 0.500), vec3(0.335, 0.0, 0.405)],
        [0.044, 0.016],
        Paint::Accent,
        0.018,
    ));
    let horn = [vec3(0.232, 0.062, 0.770), vec3(0.190, 0.084, 0.865), vec3(0.105, 0.108, 0.900)];
    for (i, r) in [[0.036, 0.029], [0.029, 0.016]].into_iter().enumerate() {
        both(&mut p, [HEAD, HEAD], |b, s| {
            cone(b, [mirror(horn[i], s), mirror(horn[i + 1], s)], r, HORN, 0.008)
        });
    }
    side_ears(&mut p, vec3(0.205, 0.145, 0.694), vec3(0.200, 0.282, 0.712), [0.050, 0.030]);
    p.push(cone(TAIL, [f.tail_from, f.tail_to], [0.056, 0.026], Paint::Accent, 0.03));
    hooves(&mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 42.0,
                eye_el: 4.0,
                eye_size: vec2(0.029, 0.034),
                nose_el: -13.0,
                nose_size: vec3(0.013, 0.019, 0.013),
                mouth: Mouth::Whisker,
                mouth_el: -20.0,
                cheek: vec2(56.0, -12.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WALK, TROT, CANTER],
                lift: 0.10,
                max_speed: 3.9,
                max_turn: 5.0,
                thrust: 14.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.35, wag: 0.6, floppy: 0.4 },
            voice_hz: 390.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("alpine", [0xFFF8EC, 0xFFFFFF, 0x9A8378, 0xF1DCC3], Pattern::Plain),
    coat("toffee", [0xDDA77F, 0xFFEEDB, 0x7C5E58, 0xFFF1E0], Pattern::Countershade),
    coat("pied", [0xFFFAF2, 0xFFFFFF, 0xA98472, 0xE8D2C0], Pattern::Holstein),
    coat("slate", [0x9EA3B8, 0xF1F2F8, 0x676A84, 0xE6E8F2], Pattern::Countershade),
];

const TIN: Mood = Mood::Trick(0);
const FAINT: Mood = Mood::Trick(1);
const RAMP: Mood = Mood::Trick(2);
const SCREAM: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Goat",
    ground: "#c3d39b",
    grip: Grip::Belly,
    den: Den { kind: Kind::Hay, wide: 0.38 },
    moves: &[
        Move::new(TIN, "Eat a tin can", 5.0).seen(0.7),
        Move::new(FAINT, "Faint", 4.0).heard(Sound::Greet).seen(1.2),
        Move::new(SCREAM, "Scream", 2.0).heard(Sound::Call).seen(0.7),
        Move::new(RAMP, "Reach for a branch", 4.0).seen(1.35),
        Move::new(Mood::Play, "Bounce sideways", 2.4).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Rest, for once", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Headbang", 2.6).heard(Sound::Happy).seen(0.9),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            if c.variant % 3 == 1 {
                a.posture = loaf();
            }
            let p = &mut a.posture;
            p.head_roll = 0.34 * hold(t % 4.6, [0.5, 0.7, 2.2, 2.5]);
            p.mouth = 0.30 * wave(t, 2.0).max(0.0) * sometimes(t, 0.21, 0.2);
            p.tail_yaw = 0.7 * wave(t, 5.0) * sometimes(t, 0.37, 0.5);
            p.ear_spread = [0.45 * flick(t, 2.9, 0.0), 0.45 * flick(t, 4.1, 0.9)];
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.bend_yaw = -1.0;
            p.head_yaw = -0.35;
            p.head_pitch = 0.16;
            p.head_roll = -0.18;
            p.ear_spread = [0.35 * flick(t, 5.0, 0.0), 0.0];
        }
        TIN => {
            let p = &mut a.posture;
            let have = hold(t, [0.1, 0.3, 4.2, 4.5]);
            let bite = wave(t, 2.6) * hold(t, [0.6, 0.8, 3.8, 4.1]);
            p.prop = have * (1.0 - 0.45 * ramp(t, 1.0, 4.0));
            p.mouth = 0.45 * bite.max(0.0);
            p.head_roll = 0.16 * bite;
            p.head_pitch = -0.10 * have;
            p.ear_spread = [0.3 * bite, -0.3 * bite];
            p.tail_yaw = 0.7 * wave(t, 4.0) * have;
            p.look = 1.0 - 0.6 * have;
            a.eyes = if have > 0.5 && t > 2.4 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.2;
        }
        FAINT => {
            let stiff = hold(t, [0.15, 0.25, 2.8, 3.2]);
            let over = hold(t, [0.55, 0.95, 2.6, 3.4]);
            let p = &mut a.posture;
            p.roll = -1.42 * over;
            p.settle = over;
            p.tuck = over;
            p.head_pitch = -0.10 * stiff;
            p.look = 1.0 - stiff;
            p.lift = 0.05 * bump(t, 0.10, 0.35);
            for (i, f) in p.feet.iter_mut().enumerate() {
                f.x += if i < 2 { 0.06 } else { -0.05 } * stiff;
                f.z -= 0.13 * over;
                f.z += 0.012 * wave(t + i as f32 * 0.1, 7.0) * over;
            }
            p.ear_pitch = [-0.5 * stiff; 2];
            p.tongue = 0.6 * over;
            p.mouth = 0.4 * over;
            a.eyes = if over > 0.6 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.4;
        }
        RAMP => {
            let p = &mut a.posture;
            let up = hold(t, [0.2, 0.7, 3.2, 3.7]);
            rear(p, t * 0.4, up);
            p.head_pitch -= 0.55 * up;
            p.mouth = 0.5 * wave(t, 2.0).max(0.0) * up;
            p.tail_yaw = 0.7 * wave(t, 4.0) * up;
            p.look = 1.0 - up;
        }
        SCREAM => {
            let p = &mut a.posture;
            let cry = hold(t, [0.0, 0.08, 0.55, 0.65]) + hold(t, [0.68, 0.76, 1.25, 1.4]);
            p.head_pitch = -0.36 * cry;
            p.neck = -0.20 * cry;
            p.mouth = cry;
            p.tongue = 0.6 * cry;
            p.stretch = 1.0 + 0.07 * cry;
            p.head_yaw = 0.04 * wave(t, 9.0) * cry;
            p.ear_pitch = [-0.6 * cry; 2];
            p.look = 1.0 - cry;
            a.snap = 3.4;
        }
        Mood::Play => {
            let p = &mut a.posture;
            for (i, from) in [0.10, 0.62, 1.14, 1.66].into_iter().enumerate() {
                let up = bump(t, from, from + 0.46);
                let way = if i % 2 == 0 { 1.0 } else { -1.0 };
                p.lift += 0.22 * up;
                p.roll += 0.22 * way * up;
                p.yaw += 0.45 * way * up;
                p.twist += 0.25 * way * up;
                p.tuck = p.tuck.max(up);
            }
            p.head_pitch = 0.22;
            p.tail_pitch = 0.3;
            p.look = 0.4;
            a.snap = 3.4;
        }
        Mood::Hide => {
            plunge(c, a, 0.44);
            let p = &mut a.posture;
            let stuck = hold(t, [1.0, 1.1, 1.35, 1.45]);
            p.yaw = 0.6 * bump(t, 0.6, 1.2);
            p.feet[2].x += 0.10 * wave(t, 6.0) * stuck;
            p.feet[3].x -= 0.10 * wave(t, 6.0) * stuck;
            p.tail_yaw = 0.8 * wave(t, 6.0) * stuck;
            a.scatter = (1.0..1.5).contains(&t).then_some(Glyph::Dust);
        }
        Mood::Emerge => {
            pop_up(c, a);
            let p = &mut a.posture;
            p.mouth = 0.4 * wave(t, 3.0).max(0.0) * hold(t, [0.5, 0.6, 1.1, 1.2]);
            p.yaw = 0.5 * bump(t, 1.1, 1.6);
        }
        _ => {
            let p = &mut a.posture;
            let beat = wave(t, 2.0);
            p.head_pitch = 0.10 + 0.36 * beat;
            p.neck = 0.14 * beat;
            p.pitch = 0.05 * beat;
            p.lift = 0.05 * (-beat).max(0.0);
            p.tail_yaw = 0.8 * wave(t, 4.0);
            p.ear_pitch = [-0.35 * beat; 2];
            p.look = 0.2;
            p.mouth = 0.5;
            p.tongue = 0.5;
            a.eyes = Eyes::Happy;
            a.snap = 3.2;
        }
    }
}
