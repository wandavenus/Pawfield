//! Ladang Hewan animal renderer: the original Pitterpat core engine
//! (github.com/RephlexZero/pitterpat, GNU GPL v3) compiled to a native Android library.
//! Models, SDF surface building, rig and the software rasterizer are
//! upstream `pitterpat-core` unmodified, apart from one addition in
//! the vendored copy: a "silver" wolf coat (the fox silver tones on
//! the wolf pattern). Dudul wears no accessory here. Sprites use the
//! engine's own Ink outline mode.
//!
//! Roaming poses (idle / walk / wave / sleep) are posed by this file
//! like the office wrapper. Tricks are the real upstream ones: each
//! species' own move list from `animals/*.rs` (Awoo, Play bow, Roll
//! in something, ... for the wolf; every species has its own eight
//! plus its den hide), animated by upstream `moves::perform`, with
//! the posture channels spring-smoothed and turned into a rig pose
//! exactly as `pet.rs` does (settle_springs + resting_pose), then
//! blended over the roaming pose with the same posing weight rates.
//! Scatter glyphs (dig dust, bath bubbles) spawn like upstream too.
//! A raw extern "C" surface, wrapped by a thin JNI shim (jni_shim.c).

use pitterpat_core::animals::Species;
use pitterpat_core::glam::{Quat, Vec2, Vec3, vec2, vec3};
use pitterpat_core::model::Model;
use pitterpat_core::moves::{
    CHANNELS, Cue, EMERGING, HIDING, Mood, Posture, TURNS, YAW, perform,
    seconds as move_seconds,
};
use pitterpat_core::raster::{Canvas, Glyph, Outline, PITCH, Shot, Sprite, ground_to_screen};
use pitterpat_core::rig::{Eyes, Pose};
use pitterpat_core::wear::Accessory;
use std::f32::consts::{PI, TAU};
use std::sync::Mutex;

pub const MODE_IDLE: i32 = 0;
pub const MODE_WALK: i32 = 1;
pub const MODE_CODE: i32 = 2;
pub const MODE_COFFEE: i32 = 3;
pub const MODE_READ: i32 = 4;
pub const MODE_BOARD: i32 = 5;
pub const MODE_CATPLAY: i32 = 6;
pub const MODE_SOFA: i32 = 7;
pub const MODE_SHELF: i32 = 8;
pub const MODE_MEETING: i32 = 9;
pub const MODE_ARCADE: i32 = 10;
pub const MODE_GARDEN: i32 = 11;
pub const MODE_BENCH: i32 = 12;
pub const MODE_CHEST: i32 = 13;
pub const MODE_WINDOW: i32 = 14;
pub const MODE_WAVE: i32 = 15;
pub const MODE_SLEEP: i32 = 16;
pub const MODE_AWAKE: i32 = 17;
// Real upstream tricks: 100 + index into the species' own move list
// (habits.moves, the website's "Ask it to" buttons), then the den
// hide / emerge and the wake-up that follows a nap trick.
pub const MODE_TRICK: i32 = 100;
pub const MODE_HIDE: i32 = 108;
pub const MODE_EMERGE: i32 = 109;
pub const MODE_WAKE: i32 = 110;

struct Actor {
    species: Species,
    model: Model,
    canvas: Canvas,
    mug: [u8; 3],
    book: [u8; 3],
    trick: Trick,
    // Scratch for the ink-band pass (distance-to-transparent field).
    edge_dist: Vec<u16>,
}

// The upstream posture spring (flesh.rs), copied because flesh is a
// private module: same pull, same constants at the call site.
#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    speed: f32,
}

impl Spring {
    fn pull(&mut self, to: f32, stiffness: f32, damping: f32, dt: f32) {
        self.speed += ((to - self.at) * stiffness * stiffness
            - 2.0 * damping * stiffness * self.speed)
            * dt;
        self.at += self.speed * dt;
    }
}

struct Puff {
    glyph: Glyph,
    at: Vec2,
    drift: Vec2,
    age: f32,
    life: f32,
    size: f32,
}

struct Trick {
    mood: Option<Mood>,
    clock: f32,
    variant: u32,
    left: bool,
    weight: f32,
    springs: [Spring; CHANNELS],
    eyes: Eyes,
    drift: f32,
    puffs: Vec<Puff>,
    scatter_wait: f32,
    rng: u32,
}

impl Trick {
    fn new(seed: u32) -> Trick {
        let mut springs = [Spring::default(); CHANNELS];
        for (s, v) in springs.iter_mut().zip(Posture::STAND.channels()) {
            s.at = v;
        }
        Trick {
            mood: None,
            clock: 0.0,
            variant: 0,
            left: false,
            weight: 0.0,
            springs,
            eyes: Eyes::Open,
            drift: 0.0,
            puffs: Vec::new(),
            scatter_wait: 0.0,
            rng: seed | 1,
        }
    }

    fn unit(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.unit() * (hi - lo)
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn trick_mood(species: Species, mode: i32) -> Option<Mood> {
    match mode {
        MODE_HIDE => Some(Mood::Hide),
        MODE_EMERGE => Some(Mood::Emerge),
        MODE_WAKE => Some(Mood::Wake),
        m if (MODE_TRICK..MODE_TRICK + 8).contains(&m) => {
            species.habits().moves.get((m - MODE_TRICK) as usize).map(|mv| mv.mood)
        }
        _ => None,
    }
}

struct Stage {
    actors: Vec<Actor>,
    bytes: Vec<u8>,
    width: usize,
    height: usize,
    anchor: Vec2,
}

static STAGE: Mutex<Option<Stage>> = Mutex::new(None);

fn build_stage() -> Stage {
    // Dudul Wolf silver, no accessory, Steve Fox ember, Alex Bunny
    // oat, Villager Capybara river, Cat ginger.
    let specs = [
        (Species::Wolf, 4, Accessory::None, [0xE0, 0x52, 0x52], [0x2E, 0x8B, 0x8B]),
        (Species::Fox, 0, Accessory::None, [0x4A, 0x90, 0xD9], [0xE0, 0x52, 0x52]),
        (Species::Bunny, 0, Accessory::None, [0xFF, 0x8C, 0x42], [0xC7, 0x92, 0xEA]),
        (Species::Capybara, 0, Accessory::None, [0x7E, 0xC8, 0x50], [0x8A, 0x5A, 0x33]),
        (Species::Cat, 0, Accessory::None, [0xF2, 0x7D, 0x9C], [0x4A, 0x90, 0xD9]),
    ];
    let actors = specs
        .into_iter()
        .enumerate()
        .map(|(i, (species, coat, accessory, mug, book))| Actor {
            species,
            model: Model::build(species, coat, accessory),
            canvas: Canvas::default(),
            mug,
            book,
            trick: Trick::new(0x9E3779B9 ^ (i as u32 + 1).wrapping_mul(0x85EBCA6B)),
            edge_dist: Vec::new(),
        })
        .collect();
    Stage { actors, bytes: Vec::new(), width: 0, height: 0, anchor: Vec2::ZERO }
}

#[derive(Clone, Copy)]
pub struct Params {
    pub scale: f32,
    pub fine: bool,
    pub mode: i32,
    pub t: f32,
    pub yaw: f32,
    pub lift: f32,
    pub sit: f32,
    pub lean: f32,       // forward lean, positive = nose-down crouch
    pub head_yaw: f32,   // positive = turn to the animal's left
    pub head_pitch: f32, // positive = look up
    pub paw_l: f32,      // 0 rest .. ~1.2 raised high
    pub paw_r: f32,
    pub eye_open: f32,
    pub aux: f32, // walk phase, or generic amount
    pub dt: f32,  // seconds since this actor's last render (trick clock)
}

fn paw_target(rest: Vec3, side: f32, raise: f32) -> Vec3 {
    let r = raise.clamp(0.0, 2.0);
    let up = 0.42 * r.min(1.25) + 0.10 * (r - 1.25).max(0.0);
    let fwd = 0.10 * r.min(1.0) + 0.14 * (r - 0.4).clamp(0.0, 0.8) - 0.22 * (r - 1.25).max(0.0);
    rest + vec3(fwd, side * 0.035 * r.min(1.0), up)
}

// Advance one actor's trick state by dt and return its pose, blended
// over `base` by the posing weight. Mirrors pet.rs: begin() picks a
// variant and side, tick() runs perform() + settle_springs() at the
// 60 Hz policy rate, compose() blends running/resting by posing.
fn trick_pose(actor: &mut Actor, base: Pose, p: &Params) -> Pose {
    let want = trick_mood(actor.species, p.mode);
    if want != actor.trick.mood {
        // finish(): fold any whole turns the last trick left in the
        // yaw spring so the next one starts from a clean heading.
        let yaw = actor.trick.springs[YAW].at;
        actor.trick.springs[YAW].at -= (yaw / TAU).round() * TAU;
        actor.trick.mood = want;
        actor.trick.clock = 0.0;
        actor.trick.scatter_wait = 0.0;
        if want.is_some() {
            actor.trick.variant = (actor.trick.unit() * 12.0) as u32;
            // begin(): perform on the side facing the viewer.
            actor.trick.left = p.yaw.cos() < 0.0;
            if want == Some(Mood::Play) {
                puff(actor, Glyph::Spark, 0.15, p.yaw);
            }
        }
    }
    let dt = p.dt.clamp(0.0, 0.25);
    // posing weight: in at 7/s, out at RISE 4/s (pet.rs move_body).
    let rate = if want.is_some() { 7.0 } else { -4.0 };
    actor.trick.weight = (actor.trick.weight + dt * rate).clamp(0.0, 1.0);
    for puff in &mut actor.trick.puffs {
        puff.age += dt;
        puff.at += puff.drift * dt;
    }
    actor.trick.puffs.retain(|puff| puff.age < puff.life);
    if actor.trick.weight <= 0.0 && want.is_none() {
        actor.trick.drift = 0.0;
        return base;
    }
    let steps = ((dt * 60.0).ceil() as usize).clamp(1, 15);
    let tick = dt / steps as f32;
    for _ in 0..steps {
        actor.trick.clock += tick;
        let act = match actor.trick.mood {
            Some(mood) => perform(actor.species, mood, cue(actor, p)),
            None => pitterpat_core::moves::Act::STAND,
        };
        actor.trick.drift = if actor.trick.weight >= 1.0 || act.drift > 0.0 {
            act.drift
        } else {
            0.0
        };
        actor.trick.eyes = act.eyes;
        // settle_springs(), constants verbatim.
        let begun = if actor.trick.mood.is_some() {
            smooth(actor.trick.clock / 0.12)
        } else {
            1.0
        };
        let eager = act.snap * (0.45 + 0.55 * begun);
        for (i, (s, to)) in actor
            .trick
            .springs
            .iter_mut()
            .zip(act.posture.channels())
            .enumerate()
        {
            if TURNS.contains(&i) {
                s.at -= ((s.at - to) / TAU).round() * TAU;
            }
            s.pull(to, (13.0 * eager).min(45.0), 0.85, tick);
        }
        actor.trick.scatter_wait -= tick;
        if let Some(glyph) = act.scatter
            && actor.trick.scatter_wait < 0.0
        {
            actor.trick.scatter_wait = 0.045;
            scatter(actor, glyph);
        }
    }
    let pose = resting_pose(actor, p.yaw);
    let w = smooth(actor.trick.weight);
    let mut blended = base.lerp(&pose, w);
    if w > 0.5 {
        blended.eyes = actor.trick.eyes;
        if actor.trick.eyes == Eyes::Asleep {
            blended.eye_open = 0.05;
        }
    }
    blended.rope = blended.hang(&actor.model.blueprint);
    blended
}

fn cue(actor: &Actor, p: &Params) -> Cue {
    let b = &actor.model.blueprint;
    Cue {
        t: actor.trick.clock,
        // The viewer stands in front: aim mostly toward them, like
        // pet.rs aiming at the pointer gap.
        aim: vec3(0.24, 0.0, b.spine.atlas.z * 0.55),
        variant: actor.trick.variant,
        tall: b.head_centre.z,
        turn: 0.0,
        left: actor.trick.left,
        grip: actor.species.habits().grip,
        strike: 0.0,
    }
    .with_yaw(p.yaw)
}

trait CueYaw {
    fn with_yaw(self, yaw: f32) -> Cue;
}
impl CueYaw for Cue {
    fn with_yaw(mut self, yaw: f32) -> Cue {
        // Rotate the aim into the animal's own frame: the viewer is
        // at engine -y, so in body space they sit at -PI/2 - yaw.
        let a = -PI * 0.5 - yaw;
        self.aim = vec3(a.cos(), a.sin(), 0.0) * 0.24 + Vec3::Z * self.aim.z;
        self
    }
}

// pet.rs resting_pose(), with the field heading in place of the
// sim heading and no pointer look (look springs rest at zero, so
// the p.look terms drop out).
fn resting_pose(actor: &Actor, yaw: f32) -> Pose {
    let b = &actor.model.blueprint;
    let p = Posture::from_channels(&actor.trick.springs.map(|s| s.at));
    let heading = Quat::from_rotation_z(yaw + p.yaw);
    let rotation = heading * Quat::from_rotation_y(p.pitch) * Quat::from_rotation_x(p.roll);
    let under = b.mass.centre.with_z(0.0);
    let base = b.centre - under;
    let mut pose = Pose::rest(b);
    pose.rotation = rotation;
    pose.position = heading * base + Vec3::Z * p.lift;
    pose.bend = vec2(p.bend_pitch, p.bend_yaw);
    pose.twist = p.twist;
    pose.neck = p.neck;
    pose.reach = p.reach;
    pose.flat = p.flat.map(|f| f.clamp(0.0, 1.0));
    pose.stretch = p.stretch;
    pose.head = heading
        * Quat::from_rotation_z(p.head_yaw + p.bend_yaw * 0.5)
        * Quat::from_rotation_x(p.roll)
        * Quat::from_rotation_y(p.head_pitch)
        * Quat::from_rotation_x(p.head_roll);
    pose.ears = [0, 1].map(|i| vec2(p.ear_pitch[i], p.ear_spread[i]));
    for (i, t) in pose.tail.iter_mut().enumerate() {
        let [pitch, yaw] = if i == 0 {
            [p.tail_pitch, p.tail_yaw]
        } else {
            [p.tail_curl, p.tail_sway]
        };
        *t = *t * (1.0 - p.tail_drop) + vec2(pitch, yaw);
    }
    pose.wings = [0, 1].map(|i| vec2(p.wings[i], p.spread[i].clamp(0.0, 1.0)));
    pose.mouth = p.mouth.max(0.0);
    pose.tongue = p.tongue.max(0.0);
    pose.throat = p.throat.max(0.0);
    pose.prop = p.prop.max(0.0);
    pose.den = p.den.max(0.0);
    pose.sink = p.sink.max(0.0);

    let drop = -lowest(actor, &pose) + p.lift.max(0.0);
    pose.position.z += drop * p.settle.clamp(0.0, 1.0);
    pose.position.z -= lowest(actor, &pose).min(0.0);
    pose.position.z -= pose.sink;

    for leg in 0..4 {
        let foot = b.foot(leg) + p.feet[leg];
        let planted = heading * (foot - under);
        let carried = pose.position + rotation * (foot - b.centre);
        pose.feet[leg] = planted.lerp(carried, p.tuck.clamp(0.0, 1.0));
        pose.feet[leg].z = pose.feet[leg].z.max(-pose.sink);
    }
    pose.rope = pose.hang(b);
    pose
}

fn lowest(actor: &Actor, pose: &Pose) -> f32 {
    let b = &actor.model.blueprint;
    let bones = pose.bones(b);
    b.bulk
        .iter()
        .map(|bulk| {
            let m = bones[bulk.bone];
            let (x, r) = (m.matrix3, bulk.radius);
            let reach = vec3(x.x_axis.z * r.x, x.y_axis.z * r.y, x.z_axis.z * r.z).length();
            m.transform_point3(bulk.centre).z - reach
        })
        .fold(f32::MAX, f32::min)
}

// pet.rs scatter() / puff(), same sizes, lives and drifts.
fn scatter(actor: &mut Actor, glyph: Glyph) {
    let turn = actor.trick.range(0.0, TAU);
    let out = Vec2::from_angle(turn) * vec2(1.0, PITCH.sin());
    let wide = actor.model.den.wide * actor.trick.range(0.55, 1.05);
    let (rise, size, life) = match glyph {
        Glyph::Bubble => (actor.trick.range(-0.55, -0.25), actor.trick.range(0.04, 0.09), 0.9),
        _ => (actor.trick.range(-0.35, -0.10), actor.trick.range(0.07, 0.13), 0.55),
    };
    if actor.trick.puffs.len() < 14 {
        let drift = out * 0.45 + vec2(0.0, rise);
        actor.trick.puffs.push(Puff { glyph, at: out * wide, drift, age: 0.0, life, size });
    }
}

fn puff(actor: &mut Actor, glyph: Glyph, size: f32, yaw: f32) {
    let b = &actor.model.blueprint;
    let ahead = Quat::from_rotation_z(yaw) * (b.head_centre - b.mass.centre).with_z(0.0);
    let top = ahead + Vec3::Z * (b.head_centre.z + b.head_radius.z * 0.9);
    let side = actor.trick.range(-0.22, 0.22);
    let at = ground_to_screen(top) + vec2(side + 0.12, -0.10);
    let drift = vec2(actor.trick.range(-0.08, 0.16), actor.trick.range(-0.42, -0.26));
    if actor.trick.puffs.len() < 8 {
        actor.trick.puffs.push(Puff { glyph, at, drift, age: 0.0, life: 1.25, size });
    }
}

fn pose_for(actor: &Actor, idx: usize, p: &Params) -> Pose {
    let b = &actor.model.blueprint;
    let mut pose = Pose::rest(b);
    let t = p.t;
    let seed = idx as f32 * 1.37;
    let sit = p.sit.clamp(0.0, 1.15);
    let sleep = p.mode == MODE_SLEEP;
    let awake = p.mode == MODE_AWAKE;

    // Breathing / squash.
    pose.stretch = if sleep {
        0.80 + (t * 1.6).sin() * 0.022
    } else if p.mode == MODE_WALK && idx == 2 {
        1.0 + (p.aux * 2.0).sin() * 0.045 // bunny hop squash
    } else {
        1.0 + (t * 1.7 + seed).sin() * 0.012
    };

    // Sit / crouch: haunches down, thorax up, hind feet slide forward.
    pose.position.z += p.lift - 0.155 * sit;
    pose.bend.x = p.lean * 0.85 - 0.58 * sit;
    pose.bend.y = (t * 0.5 + seed).sin() * 0.02;
    pose.twist = if p.mode == MODE_WALK {
        (p.aux).sin() * 0.035
    } else {
        (t * 0.9 + seed).sin() * 0.012
    };
    for leg in 2..4 {
        let side = if leg % 2 == 0 { 1.0 } else { -1.0 };
        pose.feet[leg].x += 0.26 * sit;
        pose.feet[leg].y *= 1.0 + 0.38 * sit;
        let _ = side;
    }
    if sleep {
        // Loaf: fore paws tucked forward, head low, tail wrapped round.
        pose.position.z -= 0.045;
        pose.bend.x -= 0.18;
        for leg in 0..2 {
            pose.feet[leg].x += 0.17;
            pose.feet[leg].y *= 0.8;
        }
        for (i, tail) in pose.tail.iter_mut().enumerate() {
            tail.y = 0.42 + i as f32 * 0.10 + (t * 1.2 - i as f32 * 0.5).sin() * 0.05;
            tail.x += 0.25;
        }
    } else {
        // Tail wag, travelling down the links.
        let (rate, amp) = match p.mode {
            MODE_WALK => (7.0, 0.16),
            MODE_WAVE | MODE_SOFA => (6.0, 0.24),
            MODE_AWAKE => (9.0, 0.30),
            _ => (3.4, 0.13),
        };
        for (i, tail) in pose.tail.iter_mut().enumerate() {
            let share = (i as f32 + 1.0) / 5.0;
            tail.y = (t * rate + seed - i as f32 * 0.55).sin() * amp * share;
        }
    }

    // Ears: gentle flop, bouncier on the hop / wave.
    let ear_amp = if p.mode == MODE_WALK || p.mode == MODE_WAVE { 0.10 } else { 0.035 };
    for (i, ear) in pose.ears.iter_mut().enumerate() {
        let ph = if p.mode == MODE_WALK { p.aux * 2.0 } else { t * 2.2 + seed };
        ear.x = (ph - i as f32 * 0.4).sin() * ear_amp;
        ear.y = (ph * 0.7 + i as f32).cos() * ear_amp * 0.5;
    }

    // Head + neck.
    let mut head_pitch = p.head_pitch;
    let mut head_yaw = p.head_yaw;
    if sleep {
        head_pitch = -0.42 + (t * 1.6).sin() * 0.02;
        head_yaw = 0.25;
    } else if awake {
        head_pitch = 0.18 + (t * 5.0).sin() * 0.05;
    } else if p.mode == MODE_WALK {
        head_pitch += (p.aux * 2.0).sin() * 0.03;
    }
    pose.head = Quat::from_rotation_z(head_yaw) * Quat::from_rotation_y(-head_pitch);
    pose.neck = -head_pitch * 0.45 + sit * 0.10;
    pose.reach = if p.mode == MODE_WINDOW { 0.10 } else { 0.0 };

    // Eyes.
    pose.eyes = if sleep {
        Eyes::Asleep
    } else if p.mode == MODE_WAVE || p.mode == MODE_SOFA || awake {
        Eyes::Happy
    } else {
        Eyes::Open
    };
    pose.eye_open = p.eye_open.clamp(0.0, 1.0);
    if p.mode == MODE_WAVE {
        pose.mouth = 0.55;
        pose.tongue = 0.35;
    }

    // Feet: gait or paw raises. Leg order: 0 fore +y, 1 fore -y,
    // 2 hind +y, 3 hind -y. paw_r drives the near fore leg (1).
    if p.mode == MODE_WALK {
        let lands = if idx == 2 {
            [0.0, 0.0, 0.5, 0.5] // bunny bounds
        } else {
            [0.25, 0.75, 0.0, 0.5] // upstream WALK stride landings
        };
        for leg in 0..4 {
            let u = p.aux + lands[leg] * TAU;
            let amp = if idx == 2 { 0.135 } else { 0.15 };
            pose.feet[leg].x += u.sin() * amp;
            pose.feet[leg].z += u.cos().max(0.0) * 0.075;
        }
        pose.bend.x += (p.aux * 2.0).sin() * 0.025;
    } else if !sleep {
        let rest = b.feet();
        let mut raise_r = p.paw_r;
        if p.mode == MODE_WAVE {
            raise_r = 1.85;
        }
        pose.feet[0] = paw_target(rest[0], 1.0, p.paw_l);
        pose.feet[1] = paw_target(rest[1], -1.0, raise_r);
        if p.mode == MODE_WAVE {
            pose.feet[1].y += (t * 10.0 + seed).sin() * 0.055;
            pose.feet[1].z += (t * 10.0 + seed).cos().abs() * 0.03;
        }
        if awake {
            let pat = (t * 6.0).sin().max(0.0) * 0.35;
            pose.feet[1] = paw_target(rest[1], -1.0, 0.45 + pat);
        }
    }

    pose.rope = pose.hang(b);
    pose.turned(b, Quat::from_rotation_z(p.yaw))
}

// ---- held-prop painting into the premultiplied pixel buffer ----

fn blend(canvas: &mut Canvas, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x as usize >= canvas.width || y as usize >= canvas.height {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.003 {
        return;
    }
    let i = y as usize * canvas.width + x as usize;
    let under = canvas.pixels[i].to_le_bytes();
    let mut out = [0u8; 4];
    for k in 0..3 {
        out[k] = (rgb[k] as f32 * a + under[k] as f32 * (1.0 - a)).min(255.0) as u8;
    }
    out[3] = (255.0 * a + under[3] as f32 * (1.0 - a)).min(255.0) as u8;
    canvas.pixels[i] = u32::from_le_bytes(out);
}

/// Fill where sdf(point) < 0, with a 1px antialiased edge.
fn paint(canvas: &mut Canvas, centre: Vec2, reach: f32, rgb: [u8; 3], alpha: f32, sdf: impl Fn(Vec2) -> f32) {
    let x0 = (centre.x - reach).floor() as i32;
    let x1 = (centre.x + reach).ceil() as i32;
    let y0 = (centre.y - reach).floor() as i32;
    let y1 = (centre.y + reach).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = sdf(vec2(x as f32 + 0.5, y as f32 + 0.5));
            let cover = (0.5 - d).clamp(0.0, 1.0);
            if cover > 0.0 {
                blend(canvas, x, y, rgb, alpha * cover);
            }
        }
    }
}

fn rounded_box(p: Vec2, centre: Vec2, half: Vec2, radius: f32) -> f32 {
    let q = (p - centre).abs() - half + Vec2::splat(radius);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - radius
}

fn capsule(p: Vec2, a: Vec2, b: Vec2, radius: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (p - (a + ab * t)).length() - radius
}

fn draw_prop(canvas: &mut Canvas, mug: [u8; 3], book: [u8; 3], p: &Params, pose: &Pose) {
    let s = p.scale;
    let anchor = canvas.anchor + canvas.nudge;
    let to_screen = |v: Vec3| ground_to_screen(v) * s + anchor;
    match p.mode {
        MODE_COFFEE => {
            let paw = to_screen(pose.feet[1]);
            let c = paw + vec2(0.015 * s, -0.055 * s);
            let half = vec2(0.048 * s, 0.056 * s);
            // Handle, body, coffee surface, steam.
            paint(canvas, c + vec2(half.x, 0.0), half.y * 1.2, mug, 1.0, |q| {
                ((q - (c + vec2(half.x + 0.012 * s, 0.0))).length() - 0.034 * s).abs() - 0.011 * s
            });
            paint(canvas, c, half.y * 1.5, mug, 1.0, |q| rounded_box(q, c, half, 0.028 * s));
            paint(canvas, c - vec2(0.0, half.y), half.x * 1.3, [0x4A, 0x2C, 0x14], 1.0, |q| {
                let d = (q - (c - vec2(0.0, half.y - 0.006 * s))) / vec2(half.x * 0.86, 0.016 * s);
                (d.length() - 1.0) * 0.016 * s
            });
            for k in 0..2 {
                let base = c + vec2((k as f32 - 0.5) * 0.045 * s, -half.y - 0.02 * s);
                let sway = (p.t * 2.4 + k as f32 * 1.7).sin() * 0.012 * s;
                paint(canvas, base - vec2(0.0, 0.05 * s), 0.09 * s, [0xFF, 0xFF, 0xFF], 0.38, |q| {
                    capsule(q, base, base + vec2(sway, -0.065 * s), 0.008 * s)
                });
            }
        }
        MODE_READ => {
            let mid = to_screen((pose.feet[0] + pose.feet[1]) * 0.5) + vec2(0.0, -0.045 * s);
            let half = vec2(0.105 * s, 0.125 * s);
            paint(canvas, mid, half.y * 1.6, book, 1.0, |q| rounded_box(q, mid, half, 0.025 * s));
            let page_half = vec2(half.x * 0.86, half.y * 0.88);
            paint(canvas, mid, half.y * 1.6, [0xFF, 0xFD, 0xF4], 1.0, |q| {
                rounded_box(q, mid, page_half, 0.02 * s)
            });
            paint(canvas, mid, half.y * 1.4, book, 0.85, |q| {
                capsule(q, mid - vec2(0.0, page_half.y), mid + vec2(0.0, page_half.y), 0.008 * s)
            });
            for row in 0..3 {
                let y = mid.y + (row as f32 - 1.0) * 0.045 * s;
                for side in [-1.0f32, 1.0] {
                    let a = vec2(mid.x + side * 0.018 * s, y);
                    let bpt = vec2(mid.x + side * 0.075 * s, y);
                    paint(canvas, mid, half.y * 1.4, [0xB9, 0xA8, 0xC8], 0.8, |q| {
                        capsule(q, a, bpt, 0.006 * s)
                    });
                }
            }
        }
        MODE_BOARD => {
            let paw = to_screen(pose.feet[1]);
            let tip = paw + vec2(0.055 * s, -0.115 * s);
            paint(canvas, paw, 0.16 * s, [0xE0, 0x52, 0x52], 1.0, |q| {
                capsule(q, paw + vec2(-0.02 * s, 0.035 * s), tip, 0.020 * s)
            });
            paint(canvas, tip, 0.05 * s, [0xFF, 0xFD, 0xF4], 1.0, |q| {
                capsule(q, tip - vec2(0.014 * s, -0.028 * s), tip + vec2(0.010 * s, -0.022 * s), 0.013 * s)
            });
        }
        _ => {}
    }
}

// The engine canvas is premultiplied RGBA, and so is an Android
// Bitmap (ARGB_8888): copyPixelsFromBuffer takes the bytes as-is.
// The web wrapper un-premultiplied here because Canvas ImageData is
// straight alpha; doing that on Android made every semi-transparent
// pixel composite brighter than the grass under it (white shadow
// pool, white outline halo on device, 2026-12-28). Emit the canvas
// bytes unchanged so r, g, b <= a holds for every pixel.

/// Guarantee the Ink outline band is actually ink-dark in the
/// emitted pixels. On device (Mi 9T, 2026-12-28) the capybara's
/// outline intermittently came out white at night/in rain while
/// host renders of the same engine, pose and tint are clean, and
/// neither the premultiplied fix (1.1) nor the render-scale fix
/// (1.2) cured it. Whatever layer brightens the edge on device,
/// the sprite that leaves this wrapper now satisfies the outline
/// invariant by construction: no pixel within one ink width of
/// transparency is brighter than the model's ink (plus slack).
/// Host pixels already satisfy it (ink band luminance ~61 vs the
/// ~89 threshold at full alpha), so the look is unchanged where
/// the engine already did its job; light belly/muzzle/pond pixels
/// deeper than the band are untouched. Runs before the Zed/puff
/// glyphs and held props are painted, so those keep their own
/// light fills and outlines.
fn enforce_ink_band(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    ink: Vec3,
    scale: f32,
    dist: &mut Vec<u16>,
) {
    if width == 0 || height == 0 || pixels.len() < width * height {
        return;
    }
    // One ink width, matching the engine's INK_WIDTH (0.030).
    let band = (scale * 0.030).floor().clamp(2.0, 6.0) as u16;
    let limit = band * 10;
    let far = limit + 10;
    dist.clear();
    dist.resize(width * height, far);
    for (d, px) in dist.iter_mut().zip(pixels.iter()) {
        if px >> 24 < 128 {
            *d = 0;
        }
    }
    // Two-pass chamfer distance (x10: orthogonal 10, diagonal 14).
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let mut d = dist[i];
            if x > 0 {
                d = d.min(dist[i - 1] + 10);
            }
            if y > 0 {
                d = d.min(dist[i - width] + 10);
                if x > 0 {
                    d = d.min(dist[i - width - 1] + 14);
                }
                if x + 1 < width {
                    d = d.min(dist[i - width + 1] + 14);
                }
            }
            dist[i] = d.min(far);
        }
    }
    for y in (0..height).rev() {
        for x in (0..width).rev() {
            let i = y * width + x;
            let mut d = dist[i];
            if x + 1 < width {
                d = d.min(dist[i + 1] + 10);
            }
            if y + 1 < height {
                d = d.min(dist[i + width] + 10);
                if x + 1 < width {
                    d = d.min(dist[i + width + 1] + 14);
                }
                if x > 0 {
                    d = d.min(dist[i + width - 1] + 14);
                }
            }
            dist[i] = d.min(far);
        }
    }
    let ink_rgb = ink * 255.0;
    let ink_lum = 0.30 * ink_rgb.x + 0.59 * ink_rgb.y + 0.11 * ink_rgb.z;
    for (px, &d) in pixels.iter_mut().zip(dist.iter()) {
        if d == 0 || d > limit {
            continue;
        }
        let a = (*px >> 24) as f32;
        if a < 16.0 {
            continue;
        }
        let (r, g, b) = (
            (*px & 0xFF) as f32,
            ((*px >> 8) & 0xFF) as f32,
            ((*px >> 16) & 0xFF) as f32,
        );
        let lum = 0.30 * r + 0.59 * g + 0.11 * b;
        // Premultiplied threshold: ink luminance scaled by coverage.
        if lum <= (ink_lum + 28.0) * a / 255.0 {
            continue;
        }
        let k = a / 255.0;
        *px = ((a as u32) << 24)
            | ((ink_rgb.z * k) as u32) << 16
            | ((ink_rgb.y * k) as u32) << 8
            | (ink_rgb.x * k) as u32;
    }
}

pub fn render(idx: usize, p: &Params) -> (usize, usize, Vec2) {
    let mut guard = STAGE.lock().unwrap();
    let stage = guard.get_or_insert_with(build_stage);
    let (width, height, anchor) = {
        let actor = &mut stage.actors[idx];
        let base = pose_for(actor, idx, p);
        let pose = trick_pose(actor, base, p);
        actor.canvas.draw(
            &actor.model,
            &pose,
            // No engine shadow pool: the field draws the one shadow
            // (ellipse radius 0.24 sprite width, alpha 0.26, feather,
            // shrinks while hopping), same as the Space.
            &Shot { scale: p.scale, outline: Outline::Ink, shadow: false, fine: p.fine },
        );
        enforce_ink_band(
            &mut actor.canvas.pixels,
            actor.canvas.width,
            actor.canvas.height,
            actor.model.ink,
            p.scale,
            &mut actor.edge_dist,
        );
        if p.mode == MODE_SLEEP {
            // Drifting Zeds from the engine's own glyph set.
            for k in 0..2 {
                let ph = (p.t * 0.45 + k as f32 * 0.5) % 1.0;
                let at = ground_to_screen(pose.position + vec3(0.30, -0.10, 0.42))
                    + vec2(ph * 0.16, -ph * 0.30);
                actor.canvas.sprite(
                    &Sprite { glyph: Glyph::Zed, at, size: 0.055 + ph * 0.05, alpha: (1.0 - ph) * 0.95 },
                    p.scale,
                );
            }
        }
        for puff in &actor.trick.puffs {
            let t = puff.age / puff.life;
            actor.canvas.sprite(
                &Sprite {
                    glyph: puff.glyph,
                    at: puff.at,
                    size: puff.size * (t * 6.0).min(1.0),
                    alpha: ((1.0 - t) * 3.0).min(1.0),
                },
                p.scale,
            );
        }
        let (mug, book) = (actor.mug, actor.book);
        draw_prop(&mut actor.canvas, mug, book, p, &pose);
        (actor.canvas.width, actor.canvas.height, actor.canvas.anchor)
    };
    stage.width = width;
    stage.height = height;
    stage.anchor = anchor;
    let mut bytes = std::mem::take(&mut stage.bytes);
    bytes.clear();
    bytes.reserve(width * height * 4);
    for px in &stage.actors[idx].canvas.pixels {
        bytes.extend_from_slice(&px.to_le_bytes());
    }
    stage.bytes = bytes;
    (width, height, anchor)
}

// ---- raw FFI surface for the page (classic script, no bindgen) ----

#[unsafe(no_mangle)]
pub extern "C" fn pp_init() -> i32 {
    let mut guard = STAGE.lock().unwrap();
    let stage = guard.get_or_insert_with(build_stage);
    stage.actors.len() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_render(
    idx: i32,
    scale: f32,
    fine: i32,
    mode: i32,
    t: f32,
    yaw: f32,
    lift: f32,
    sit: f32,
    lean: f32,
    head_yaw: f32,
    head_pitch: f32,
    paw_l: f32,
    paw_r: f32,
    eye_open: f32,
    aux: f32,
    dt: f32,
) -> *const u8 {
    let p = Params {
        scale: scale.clamp(24.0, 320.0),
        fine: fine != 0,
        mode,
        t,
        yaw,
        lift,
        sit,
        lean,
        head_yaw,
        head_pitch,
        paw_l,
        paw_r,
        eye_open,
        aux,
        dt,
    };
    render(idx.clamp(0, 4) as usize, &p);
    let guard = STAGE.lock().unwrap();
    guard.as_ref().map_or(std::ptr::null(), |s| s.bytes.as_ptr())
}

// How many moves this actor's species knows (the "Ask it to" list).
#[unsafe(no_mangle)]
pub extern "C" fn pp_move_count(idx: i32) -> i32 {
    let guard = STAGE.lock().unwrap();
    guard
        .as_ref()
        .and_then(|s| s.actors.get(idx.clamp(0, 4) as usize))
        .map_or(0, |a| a.species.habits().moves.len() as i32)
}

// Upstream duration of a trick mode, seconds; -1 for a nap trick,
// which upstream leaves open-ended (the page caps it and wakes).
#[unsafe(no_mangle)]
pub extern "C" fn pp_move_seconds(idx: i32, mode: i32) -> f32 {
    let guard = STAGE.lock().unwrap();
    let Some(actor) = guard
        .as_ref()
        .and_then(|s| s.actors.get(idx.clamp(0, 4) as usize))
    else {
        return 0.0;
    };
    match trick_mood(actor.species, mode) {
        Some(Mood::Hide) => HIDING,
        Some(Mood::Emerge) => EMERGING,
        Some(mood) => {
            let secs = move_seconds(actor.species, mood);
            if secs.is_finite() { secs } else { -1.0 }
        }
        None => 0.0,
    }
}

// Forward drift of the running trick, model units per second, so
// the page can carry the animal along (scent-following, bouncing).
#[unsafe(no_mangle)]
pub extern "C" fn pp_drift(idx: i32) -> f32 {
    let guard = STAGE.lock().unwrap();
    guard
        .as_ref()
        .and_then(|s| s.actors.get(idx.clamp(0, 4) as usize))
        .map_or(0.0, |a| a.trick.drift)
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_width() -> i32 {
    STAGE.lock().unwrap().as_ref().map_or(0, |s| s.width as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_height() -> i32 {
    STAGE.lock().unwrap().as_ref().map_or(0, |s| s.height as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_anchor_x() -> f32 {
    STAGE.lock().unwrap().as_ref().map_or(0.0, |s| s.anchor.x)
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_anchor_y() -> f32 {
    STAGE.lock().unwrap().as_ref().map_or(0.0, |s| s.anchor.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    // render() shares one global stage; serialize the tests that
    // drive it so parallel test threads cannot interleave poses.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    // Android Bitmap pixels are premultiplied: every emitted pixel
    // must satisfy r, g, b <= a (one step of rounding slack). The
    // web wrapper's un-premultiply broke this and turned the shadow
    // pool and outline halo white on device (2026-12-28). Sweep all
    // animals, roaming modes, every trick, and several yaws.
    #[test]
    fn emitted_pixels_stay_premultiplied() {
        let _serial = TEST_LOCK.lock().unwrap();
        let modes: Vec<i32> = [MODE_IDLE, MODE_WALK, MODE_SLEEP, MODE_WAVE]
            .into_iter()
            .chain((0..9).map(|i| MODE_TRICK + i))
            .collect();
        for idx in 0..5 {
            for &mode in &modes {
                for yaw in [0.0f32, 0.8, 1.6, 2.6, 3.6, 5.2] {
                    // A few frames so trick weight/puffs engage.
                    for step in 0..4 {
                        let p = Params {
                            scale: 90.0,
                            fine: true,
                            mode,
                            t: 0.4 + step as f32 * 0.35,
                            yaw,
                            lift: 0.0,
                            sit: 0.0,
                            lean: 0.0,
                            head_yaw: 0.0,
                            head_pitch: 0.0,
                            paw_l: 0.0,
                            paw_r: 0.0,
                            eye_open: 1.0,
                            aux: 0.5,
                            dt: 0.05,
                        };
                        let (w, h, _) = render(idx, &p);
                        let guard = STAGE.lock().unwrap();
                        let bytes = &guard.as_ref().unwrap().bytes;
                        assert_eq!(bytes.len(), w * h * 4);
                        for px in bytes.chunks_exact(4) {
                            let (r, g, b, a) =
                                (px[0] as u16, px[1] as u16, px[2] as u16, px[3] as u16);
                            assert!(
                                r <= a + 1 && g <= a + 1 && b <= a + 1,
                                "animal {idx} mode {mode} yaw {yaw}: \
                                 pixel {px:?} is not premultiplied"
                            );
                        }
                    }
                }
            }
        }
    }

    // The device white-outline bug (capybara rim white at night in
    // rain, video 2026-12-28) survived the premultiplied fix and
    // the render-scale fix, so the emitted sprite now guarantees
    // the ink band by construction. Pin it two ways: a synthetic
    // white rim must come out ink-dark while the light interior
    // survives, and every roaming render must satisfy the band
    // invariant at every scale/yaw/sit the field can produce.
    #[test]
    fn ink_band_darkens_white_rim_keeps_interior() {
        // 40x40: transparent border, 3px opaque white rim, light
        // cream interior, one semi-transparent white edge pixel.
        let (w, h) = (40usize, 40usize);
        let mut px = vec![0u32; w * h];
        for y in 4..36 {
            for x in 4..36 {
                let rim = x < 7 || x >= 33 || y < 7 || y >= 33;
                px[y * w + x] = if rim { 0xFFFF_FFFF } else { 0xFFF6_DEC4 };
            }
        }
        px[3 * w + 20] = 0x807F_7F7F; // semi white, premultiplied
        let ink = vec3(0.30, 0.20, 0.24);
        let mut dist = Vec::new();
        enforce_ink_band(&mut px, w, h, ink, 151.0, &mut dist);
        let lum = |p: u32| {
            0.30 * (p & 0xFF) as f32
                + 0.59 * ((p >> 8) & 0xFF) as f32
                + 0.11 * ((p >> 16) & 0xFF) as f32
        };
        assert!(lum(px[5 * w + 20]) < 90.0, "rim still light: {:#x}", px[5 * w + 20]);
        assert!(lum(px[3 * w + 20]) < 45.0, "semi rim still light: {:#x}", px[3 * w + 20]);
        assert_eq!(px[20 * w + 20], 0xFFF6_DEC4, "interior must survive");
        assert_eq!(px[0], 0, "transparent stays transparent");
    }

    #[test]
    fn roaming_sprites_satisfy_ink_band() {
        let _serial = TEST_LOCK.lock().unwrap();
        // Drain any trick puffs left by earlier tests: glyphs are
        // painted after the ink-band pass on purpose and may be
        // light at their edge.
        for idx in 0..5 {
            for _ in 0..40 {
                let p = Params {
                    scale: 90.0,
                    fine: true,
                    mode: MODE_IDLE,
                    t: 0.0,
                    yaw: 0.0,
                    lift: 0.0,
                    sit: 0.0,
                    lean: 0.0,
                    head_yaw: 0.0,
                    head_pitch: 0.0,
                    paw_l: 0.0,
                    paw_r: 0.0,
                    eye_open: 1.0,
                    aux: 0.5,
                    dt: 0.05,
                };
                render(idx, &p);
            }
        }
        for idx in 0..5 {
            for mode in [MODE_IDLE, MODE_WALK] {
                for sit in [0.0f32, 0.85] {
                    for scale in [44.0f32, 78.0, 120.0, 151.0] {
                        for yaw in [0.0f32, 1.57, 3.14, 4.71] {
                            let p = Params {
                                scale,
                                fine: true,
                                mode,
                                t: 1.3,
                                yaw,
                                lift: 0.0,
                                sit,
                                lean: 0.0,
                                head_yaw: 0.2,
                                head_pitch: 0.0,
                                paw_l: 0.0,
                                paw_r: 0.0,
                                eye_open: 1.0,
                                aux: 0.5,
                                dt: 0.05,
                            };
                            let (w, h, _) = render(idx, &p);
                            let guard = STAGE.lock().unwrap();
                            let stage = guard.as_ref().unwrap();
                            let bytes = &stage.bytes;
                            let ink = stage.actors[idx].model.ink * 255.0;
                            let ink_lum =
                                0.30 * ink.x + 0.59 * ink.y + 0.11 * ink.z;
                            let band = (scale * 0.030).floor().clamp(2.0, 6.0);
                            // Brute-force distance to alpha<128.
                            for y in 0..h {
                                for x in 0..w {
                                    let i = (y * w + x) * 4;
                                    let a = bytes[i + 3] as f32;
                                    if a < 16.0 {
                                        continue;
                                    }
                                    let lum = 0.30 * bytes[i] as f32
                                        + 0.59 * bytes[i + 1] as f32
                                        + 0.11 * bytes[i + 2] as f32;
                                    if lum <= (ink_lum + 30.0) * a / 255.0 {
                                        continue;
                                    }
                                    let r = band as i32;
                                    let mut near_transparent = false;
                                    'scan: for dy in -r..=r {
                                        for dx in -r..=r {
                                            if (dx * dx + dy * dy) as f32
                                                > band * band
                                            {
                                                continue;
                                            }
                                            let (nx, ny) =
                                                (x as i32 + dx, y as i32 + dy);
                                            if nx < 0
                                                || ny < 0
                                                || nx >= w as i32
                                                || ny >= h as i32
                                                || bytes[(ny as usize * w
                                                    + nx as usize)
                                                    * 4
                                                    + 3]
                                                    < 128
                                            {
                                                near_transparent = true;
                                                break 'scan;
                                            }
                                        }
                                    }
                                    assert!(
                                        !near_transparent,
                                        "animal {idx} mode {mode} sit {sit} \
                                         scale {scale} yaw {yaw}: light \
                                         pixel lum {lum:.0} a {a:.0} inside \
                                         ink band at {x},{y}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // Screen info pet renders at scale 320; with fine supersampling
    // that is a 1600x1504 SDF raster (~65ms on Mi 9T, sprite updates
    // ~15fps). fine=false quarters the samples; edge AA is analytic
    // (contour distance), so quality must stay: premultiplied, ink
    // band dark, semi-transparent edge pixels present, and pixels
    // close to the fine render of the same pose.
    #[test]
    fn fine_off_big_sprite_keeps_quality() {
        let _serial = TEST_LOCK.lock().unwrap();
        let mk = |fine: bool| Params {
            scale: 320.0,
            fine,
            mode: MODE_IDLE,
            t: 0.4,
            yaw: -1.57,
            lift: 0.0,
            sit: 0.0,
            lean: 0.0,
            head_yaw: 0.0,
            head_pitch: 0.0,
            paw_l: 0.0,
            paw_r: 0.0,
            eye_open: 1.0,
            aux: 0.5,
            dt: 0.0,
        };
        let snap = |fine: bool| {
            let (w, h, _) = render(1, &mk(fine));
            let guard = STAGE.lock().unwrap();
            (w, h, guard.as_ref().unwrap().bytes.clone())
        };
        let (w, h, coarse) = snap(false);
        let (w2, h2, fine) = snap(true);
        assert_eq!((w, h), (w2, h2));
        assert!(w >= 700 && h >= 600, "big canvas expected, got {w}x{h}");
        let mut semi = 0usize;
        let mut diff = 0u64;
        for (a, b) in coarse.chunks_exact(4).zip(fine.chunks_exact(4)) {
            assert!(
                a[0] as u16 <= a[3] as u16 + 1
                    && a[1] as u16 <= a[3] as u16 + 1
                    && a[2] as u16 <= a[3] as u16 + 1,
                "fine=0 pixel not premultiplied: {a:?}"
            );
            if a[3] > 8 && a[3] < 247 {
                semi += 1;
            }
            diff += (0..4).map(|i| a[i].abs_diff(b[i]) as u64).sum::<u64>();
        }
        assert!(semi > 200, "edge AA gone: only {semi} semi pixels");
        let mean = diff as f64 / coarse.len() as f64;
        assert!(mean < 6.0, "fine=0 drifts from fine=1: mean diff {mean:.2}");
    }

}
