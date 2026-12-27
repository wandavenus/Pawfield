use crate::anatomy::{HEAD, LUMBAR, PELVIS, THORAX, is_fore};
use crate::animals::Species;
use crate::daze::Daze;
use crate::flesh::{Rope, Spring};
use crate::gaits::trained;
use crate::glide::Glider;
use crate::leash::Leash;
use crate::loft::{Bob, Loft};
use crate::model::{CELL, Model};
use crate::moves::{
    Act, CHANNELS, Cue, FACING, Grip, HIDING, Mood, Posture, Sound, TURNS, Tap, YAW, leap, perform, scrabble,
    seconds, stir, wave,
};
use crate::policy::Policy;
use crate::raster::{Canvas, Glyph, Outline, PITCH, Shot, Sprite, ground_to_screen};
use crate::rig::{Eyes, Pose};
use crate::sim::{Body, Command, POLICY_HZ, Sim};
use crate::swat::Swat;
use crate::wear::Accessory;
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

mod soar;
use std::sync::Arc;

const TICK: f32 = 1.0 / POLICY_HZ;
const MAX_CATCH_UP: f32 = 0.25;
const ARRIVE: f32 = 0.78;
const RISE: f32 = 4.0;
const LEAVE: f32 = 1.25;

const DRAGGED: f32 = 0.07;
const HELD_FOR: f32 = 0.4;
const DOUBLE: f32 = 0.35;
const BODY_WIDE: f32 = 0.52;
const POUNCE: f32 = 1.25;
const TOYING: f32 = 0.3;
const LIFTING: f32 = 0.34;
const CLEAR: f32 = 0.13;
const FASTEST_THROW: f32 = 5.5;
const DROP: f32 = 13.0;
const NOTCH: f32 = 2.2;
const FLOOR_STOPS: f32 = 0.28;
const SLIPS: f32 = 8.5;
const FOOTING: f32 = 5.0;
const ROLL: f32 = 0.24;
const STROLLING: f32 = 0.42;
const EAGER: f32 = 1.35;
const ERRAND: f32 = 0.6;
const FULL_RATE: f32 = 144.0;
const WHIPS: f32 = 17.0;
const ROOMY: f32 = 1.0;
const STARS: usize = 3;
const AGES: f32 = 20.0;

pub const INSTANT: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub pointer: Option<Vec2>,
    pub clicked: bool,
    pub held: bool,
    pub scroll: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Temper {
    pub speed: f32,
    pub nap_after: f32,
}

impl Default for Temper {
    fn default() -> Self {
        Temper { speed: 1.0, nap_after: 25.0 }
    }
}

#[derive(Clone, Copy, Debug)]
struct Puff {
    glyph: Glyph,
    at: Vec2,
    drift: Vec2,
    age: f32,
    life: f32,
    size: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Travel,
    Face(f32),
    Act(Mood),
    Gone,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    from: Vec2,
    age: f32,
    on: bool,
    moved: bool,
}

impl Press {
    fn drags(&self) -> bool {
        self.moved || (self.on && self.age > HELD_FOR)
    }
}

struct Dice(u32);

impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

pub struct Pet {
    pub model: Arc<Model>,
    pub species: Species,
    pub temper: Temper,
    body: Body,
    policy: Policy,
    on_foot: bool,
    sim: Sim,
    state: State,
    clock: f32,
    length: f32,
    variant: u32,
    turn: f32,
    left: bool,
    posing: f32,
    posture: [Spring; CHANNELS],
    eyes: Eyes,
    look: [Spring; 2],
    ears: [Spring; 2],
    tail: Rope,
    squash: Spring,
    height: [f32; 2],
    away: bool,
    scatter_wait: f32,
    blink: f32,
    still: f32,
    until_trick: f32,
    petting: f32,
    petted: f32,
    thrill: f32,
    pointer: Option<Vec2>,
    pointer_speed: f32,
    dice: Dice,
    puffs: Vec<Puff>,
    puff_wait: f32,
    sounds: Vec<Sound>,
    lag: f32,
    before: Pose,
    after: Pose,
    anchor_before: Vec2,
    anchor_after: Vec2,
    reported: Vec2,
    mend: Option<(Pose, f32)>,
    age: f32,
    grip: Grip,
    press: Option<Press>,
    leash: Leash,
    loft: Loft,
    bob: Bob,
    trail: [Spring; 3],
    swung: Vec2,
    hover: f32,
    taut: f32,
    depth: f32,
    lifted_from: (Loft, Vec2),
    rise: f32,
    drift: Vec2,
    way: Vec2,
    rolls: f32,
    rolled: f32,
    pointer_was: Option<Vec2>,
    pointer_way: Vec2,
    floor: f32,
    footing: f32,
    slide: Vec2,
    daze: Daze,
    stars: f32,
    rush: f32,
    airy: f32,
    bound: f32,
    glider: Glider,
    lean: [Spring; 2],
    smear: Spring,
    pace: Vec2,
    ground: Vec2,
    swat: Swat,
    lunge: [Spring; 2],
    errand: Option<Vec2>,
    since_click: f32,
}

impl Pet {
    pub fn new(species: Species, coat: usize, accessory: Accessory, seed: u32) -> Pet {
        Pet::with_grain(species, coat, accessory, seed, CELL)
    }

    pub fn with_grain(species: Species, coat: usize, accessory: Accessory, seed: u32, grain: f32) -> Pet {
        Pet::with_model(species, Arc::new(Model::build_at(species, coat, accessory, grain)), seed)
    }

    pub fn with_model(species: Species, model: Arc<Model>, seed: u32) -> Pet {
        let body = Body::new(&model.blueprint);
        let sim = Sim::new(&body, Vec3::ZERO, -PI * 0.5);
        let mut posture = [Spring::default(); CHANNELS];
        for (s, v) in posture.iter_mut().zip(Posture::STAND.channels()) {
            s.at = v;
        }
        let rest = Pose::rest(&model.blueprint);
        let mut pet = Pet {
            species,
            temper: Temper::default(),
            policy: trained(species),
            on_foot: false,
            body,
            sim,
            state: State::Act(Mood::Happy),
            clock: 0.0,
            length: seconds(species, Mood::Happy),
            variant: 0,
            turn: 0.0,
            left: false,
            posing: 1.0,
            posture,
            eyes: Eyes::Open,
            look: Default::default(),
            ears: Default::default(),
            tail: Rope::new(rest.rope),
            squash: Spring::resting(1.0),
            height: [rest.position.z; 2],
            away: false,
            scatter_wait: 0.0,
            blink: 2.0,
            still: 0.0,
            until_trick: 6.0,
            petting: 0.0,
            petted: 0.0,
            thrill: 0.0,
            pointer: None,
            pointer_speed: 0.0,
            dice: Dice(seed | 1),
            puffs: Vec::new(),
            puff_wait: 0.0,
            sounds: Vec::new(),
            lag: 0.0,
            before: rest,
            after: rest,
            anchor_before: Vec2::ZERO,
            anchor_after: Vec2::ZERO,
            reported: Vec2::ZERO,
            mend: None,
            age: 0.0,
            grip: species.habits().grip,
            press: None,
            leash: Leash::new(),
            loft: Loft::GROUNDED,
            bob: Bob::hanging(0.2),
            trail: Default::default(),
            swung: Vec2::ZERO,
            hover: 0.0,
            taut: 0.0,
            depth: 0.0,
            lifted_from: (Loft::GROUNDED, Vec2::ZERO),
            rise: 0.0,
            drift: Vec2::ZERO,
            way: Vec2::X,
            rolls: 1.0,
            rolled: 0.0,
            pointer_was: None,
            pointer_way: Vec2::ZERO,
            floor: 0.0,
            footing: 0.0,
            slide: Vec2::ZERO,
            daze: Daze::default(),
            stars: 0.0,
            rush: 0.0,
            airy: 0.0,
            bound: 0.0,
            glider: Glider::DOWN,
            lean: Default::default(),
            smear: Spring::default(),
            pace: Vec2::ZERO,
            ground: Vec2::ZERO,
            swat: Swat::new(Tap::of(species)),
            lunge: Default::default(),
            errand: None,
            since_click: f32::INFINITY,
            model,
        };
        pet.after = pet.compose();
        pet.tail = Rope::new(pet.after.rope);
        pet.before = pet.after;
        pet
    }

    pub fn dress(&mut self, coat: usize, accessory: Accessory) {
        self.wear(Arc::new(Model::build(self.species, coat, accessory)));
    }

    pub fn wear(&mut self, model: Arc<Model>) {
        self.model = model;
    }

    pub fn race_with(&mut self, policy: Policy) {
        self.policy = policy;
        self.on_foot = true;
    }

    pub fn mood(&self) -> Option<Mood> {
        match self.state {
            State::Act(m) => Some(m),
            _ => None,
        }
    }

    pub fn start(&mut self, mood: Mood) {
        if !matches!(self.mood(), Some(Mood::Held | Mood::Fall | Mood::Tumble)) {
            self.begin(mood);
        }
    }

    pub fn hide(&mut self) {
        self.away = true;
    }

    pub fn emerge(&mut self) {
        self.away = false;
    }

    pub fn tuck_away(&mut self) {
        self.state = State::Gone;
        self.sounds.clear();
        self.puffs.clear();
        self.stand_still();
        self.loft = Loft::GROUNDED;
        self.glider = Glider::DOWN;
        self.stars = 0.0;
        self.after = self.compose();
        self.before = self.after;
    }

    pub fn hidden(&self) -> bool {
        self.state == State::Gone
    }

    pub fn set_off(&mut self) {
        self.state = State::Travel;
        self.clock = 0.0;
    }

    pub fn heading(&self) -> f32 {
        self.sim.heading()
    }

    pub fn wanted_fps(&self) -> f32 {
        let glued = self.leash.taut;
        match self.state {
            State::Gone => 2.0,
            State::Act(Mood::Held) => FULL_RATE,
            _ if glued && self.leash.velocity.length() > 0.02 => FULL_RATE,
            _ if self.is_stirred() => 60.0,
            _ if !self.puffs.is_empty() && self.mood() != Some(Mood::Nap) => 60.0,
            State::Travel | State::Face(_) => 60.0,
            State::Act(Mood::Nap) if self.clock > 2.0 => 12.0,
            State::Act(Mood::Idle) if self.clock > 1.5 && !glued => 24.0,
            State::Act(_) => 60.0,
        }
    }

    fn is_stirred(&self) -> bool {
        let jelly = self.lean.iter().chain([&self.smear]).any(|s| s.at.abs() > 0.004 || s.speed.abs() > 0.05);
        jelly
            || self.glider.aloft > 0.0
            || self.floor.abs() > 0.05
            || self.stars > 0.01
            || !self.loft.is_grounded()
    }

    pub fn nudge(&mut self, by: Vec2) {
        self.reported += by;
        if self.leash.taut {
            return;
        }
        self.carry(by);
        self.tail.shift(-by.extend(0.0));
        self.anchor_before += by;
        self.anchor_after += by;
        self.ground += by;
    }

    pub fn sounds(&mut self) -> std::vec::Drain<'_, Sound> {
        self.sounds.drain(..)
    }

    pub fn update(&mut self, seconds: f32, input: Input) -> Vec2 {
        let pointer = input.pointer.map(|p| self.reported + p);
        let dt = seconds.clamp(0.0, MAX_CATCH_UP);
        let was = self.pointer.or(pointer);
        if let (Some(a), Some(b)) = (self.pointer, pointer) {
            let speed = (b - a).length() / seconds.max(1e-3);
            self.pointer_speed += (speed.min(40.0) - self.pointer_speed) * (dt * 10.0).min(1.0);
            if (b - a).length() > 0.02 {
                self.still = 0.0;
            }
        }
        self.pointer = pointer;
        self.since_click += dt;
        self.feel_press(input.held, dt);
        if input.clicked {
            self.clicked();
        }
        if input.scroll.is_finite() && !matches!(self.state, State::Gone | State::Act(Mood::Held)) {
            self.floor = (self.floor + input.scroll * NOTCH).clamp(-12.0, 12.0);
        }
        let mut ago = self.lag + dt;
        self.lag = ago;
        while self.lag >= TICK {
            self.lag -= TICK;
            ago -= TICK;
            self.pointer = match (was, pointer) {
                (Some(a), Some(b)) => Some(b.lerp(a, (ago / dt.max(1e-6)).clamp(0.0, 1.0))),
                _ => pointer,
            };
            self.tick();
        }
        self.pointer = pointer;
        let part = self.lag / TICK;
        let walked = self.anchor_before.lerp(self.anchor_after, part);
        let at = self.leash.shown(pointer, walked, part, dt);
        let travel = at - self.reported;
        self.reported = at;
        if at.length() > 64.0 {
            self.recentre(at);
        }
        travel
    }

    pub fn pose(&self) -> Pose {
        self.before.lerp(&self.after, self.lag / TICK)
    }

    pub fn has_puffs(&self) -> bool {
        !self.puffs.is_empty() || self.stars > 0.01
    }

    fn circling_stars(&self) -> impl Iterator<Item = Sprite> {
        let count = if self.stars > 0.01 { STARS } else { 0 };
        let b = &self.model.blueprint;
        let bones = (count > 0).then(|| self.pose().bones(b));
        let crown = bones.map_or(Vec3::ZERO, |m| m[HEAD].transform_point3(b.head_centre));
        let middle = ground_to_screen(crown + Vec3::Z * (b.head_radius.z + 0.07));
        let turn = (self.age + self.lag) * TAU * 0.7;
        (0..count).map(move |i| {
            let around = Vec2::from_angle(turn + i as f32 * TAU / STARS as f32);
            let near = 0.85 + 0.2 * around.y;
            Sprite {
                glyph: Glyph::Star,
                at: middle + around * vec2(b.head_radius.y + 0.07, 0.075),
                size: 0.075 * near * self.stars,
                alpha: self.stars,
            }
        })
    }

    pub fn draw(&self, canvas: &mut Canvas, scale: f32, outline: Outline, fine: bool) {
        canvas.draw(&self.model, &self.pose(), &Shot { scale, outline, shadow: true, fine });
        for star in self.circling_stars() {
            canvas.sprite(&star, scale);
        }
        for p in &self.puffs {
            let t = p.age / p.life;
            canvas.sprite(
                &Sprite {
                    glyph: p.glyph,
                    at: p.at,
                    size: p.size * (t * 6.0).min(1.0),
                    alpha: ((1.0 - t) * 3.0).min(1.0),
                },
                scale,
            );
        }
    }

    pub fn draw_portrait(&self, canvas: &mut Canvas, scale: f32, outline: Outline) {
        let b = &self.model.blueprint;
        let mut pose = Pose::rest(b);
        pose.head = Quat::from_rotation_y(-0.25);
        pose = pose.turned(b, Quat::from_rotation_z(-PI * 0.42));
        canvas.draw(&self.model, &pose, &Shot { scale, outline, shadow: false, fine: true });
    }

    fn recentre(&mut self, by: Vec2) {
        self.carry(-by);
        self.tail.shift(by.extend(0.0));
        self.anchor_before -= by;
        self.anchor_after -= by;
        self.reported -= by;
        self.ground -= by;
        self.leash.shift(by);
        self.daze.shift(by);
        self.swat.shift(by);
        let moved = [&mut self.pointer, &mut self.pointer_was, &mut self.errand];
        moved.into_iter().flatten().for_each(|p| *p -= by);
        if let Some(press) = &mut self.press {
            press.from -= by;
        }
    }

    fn carry(&mut self, by: Vec2) {
        let by = by.extend(0.0);
        self.sim.position += by;
        for f in &mut self.sim.feet {
            *f += by;
        }
    }

    fn swivel(&mut self, by: f32) {
        let turn = Quat::from_rotation_z(by);
        let s = &mut self.sim;
        s.rotation = (turn * s.rotation).normalize();
        s.velocity = turn * s.velocity;
        s.spin = turn * s.spin;
        for (f, v) in s.feet.iter_mut().zip(&mut s.feet_velocity) {
            *f = s.position + turn * (*f - s.position);
            *v = turn * *v;
        }
    }

    fn feel_press(&mut self, held: bool, dt: f32) {
        let Some(at) = self.pointer.filter(|_| held) else {
            self.press = None;
            return;
        };
        let on = self.is_under(at);
        let press = self.press.get_or_insert(Press { from: at, age: 0.0, on, moved: false });
        press.age += dt;
        press.moved |= flattened(at - press.from).length() > DRAGGED;
    }

    fn is_under(&self, at: Vec2) -> bool {
        let b = &self.model.blueprint;
        let tall = (b.head_centre.z + b.head_radius.z * 0.6) * PITCH.cos();
        let at = flattened(at - self.reported);
        let near = at - Vec2::Y * at.y.clamp(0.1, tall.max(0.2));
        near.length() < BODY_WIDE && self.state != State::Gone && !self.after.is_sunk()
    }

    fn clicked(&mut self) {
        let near = self.gap().is_some_and(|g| g.length() < LEAVE);
        let quick = self.since_click < DOUBLE;
        self.since_click = 0.0;
        self.still = 0.0;
        match self.state {
            State::Act(
                Mood::Play
                | Mood::Hide
                | Mood::Emerge
                | Mood::Held
                | Mood::Fall
                | Mood::Tumble
                | Mood::Dizzy
                | Mood::Shake,
            )
            | State::Gone => {}
            State::Act(Mood::Nap) => self.begin(Mood::Wake),
            _ if quick && near => self.begin(Mood::Play),
            State::Act(Mood::Tap) => self.swat.next = self.pointer,
            _ => {
                let spot = self.pointer.unwrap_or(self.reported);
                if !self.reach_for(spot) {
                    self.errand = Some(spot);
                    self.thrill = 2.5;
                    self.puff(Glyph::Bang, 0.13);
                }
            }
        }
    }

    fn reach_for(&mut self, spot: Vec2) -> bool {
        let b = &self.model.blueprint;
        let away = spot - self.sim.position.truncate();
        let heading = self.sim.heading() + if self.posing > 0.5 { self.posture[YAW].at } else { 0.0 };
        let Some(plan) = self.swat.plan(b, away, heading, self.leash.taut) else {
            return false;
        };
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
        self.errand = None;
        self.begin(Mood::Tap);
        self.turn = wrap(plan.facing - self.sim.heading());
        self.left = plan.paw == 1;
        self.swat.aim(spot, plan, wrap(plan.facing - heading));
        self.length = self.swat.seconds();
        true
    }

    fn gap(&self) -> Option<Vec2> {
        self.pointer.map(|p| p - self.sim.position.truncate())
    }

    fn begin(&mut self, mood: Mood) {
        let was = self.state;
        self.state = State::Act(mood);
        self.clock = 0.0;
        self.length = seconds(self.species, mood);
        self.variant = (self.dice.unit() * 12.0) as u32;
        self.puff_wait = 0.25;
        self.scatter_wait = 0.0;
        let known = self.species.habits().known(mood);
        let view = known.map_or(FACING, |m| m.view);
        let across = self.sim.heading().cos();
        let toward = self.gap().map_or(1.0, |g| g.x);
        self.left = if across.abs() < 0.2 { toward < 0.0 } else { across < 0.0 };
        let toward = if self.left { -1.0 } else { 1.0 };
        self.turn = wrap(toward * view - PI * 0.5 - self.sim.heading());
        let heard = known.and_then(|m| m.sound);
        self.sounds.extend(heard);
        match mood {
            Mood::Play => self.puff(Glyph::Spark, 0.15),
            Mood::Held => self.sounds.push(Sound::Call),
            Mood::Wake => self.sounds.push(Sound::Yawn),
            Mood::Idle => {
                self.until_trick = self.dice.range(4.0, 10.0);
                if !matches!(was, State::Act(_)) {
                    self.sounds.push(Sound::Greet);
                }
            }
            _ => {}
        }
    }

    fn scatter(&mut self, glyph: Glyph) {
        let turn = self.dice.range(0.0, TAU);
        let out = Vec2::from_angle(turn) * vec2(1.0, PITCH.sin());
        let wide = self.model.den.wide * self.dice.range(0.55, 1.05);
        let (rise, size, life) = match glyph {
            Glyph::Bubble => (self.dice.range(-0.55, -0.25), self.dice.range(0.04, 0.09), 0.9),
            _ => (self.dice.range(-0.35, -0.10), self.dice.range(0.07, 0.13), 0.55),
        };
        if self.puffs.len() < 14 {
            let drift = out * 0.45 + vec2(0.0, rise);
            self.puffs.push(Puff { glyph, at: out * wide, drift, age: 0.0, life, size });
        }
    }

    fn puff(&mut self, glyph: Glyph, size: f32) {
        let b = &self.model.blueprint;
        let ahead = Quat::from_rotation_z(self.sim.heading()) * (b.head_centre - b.mass.centre).with_z(0.0);
        let top = ahead + Vec3::Z * (b.head_centre.z + b.head_radius.z * 0.9);
        let side = self.dice.range(-0.22, 0.22);
        let at = ground_to_screen(top) + vec2(side + 0.12, -0.10);
        let drift = vec2(self.dice.range(-0.08, 0.16), self.dice.range(-0.42, -0.26));
        if self.puffs.len() < 8 {
            self.puffs.push(Puff { glyph, at, drift, age: 0.0, life: 1.25, size });
        }
    }

    fn tick(&mut self) {
        self.clock += TICK;
        self.age = (self.age + TICK) % AGES;
        self.footing -= TICK;
        self.still += TICK;
        self.thrill -= TICK;
        self.petted -= TICK;
        self.puff_wait -= TICK;
        for p in &mut self.puffs {
            p.age += TICK;
            p.at += p.drift * TICK;
        }
        self.puffs.retain(|p| p.age < p.life);
        self.blink -= TICK;
        if self.blink < -0.13 {
            self.blink = self.dice.range(1.6, 5.5);
        }

        self.feel_motion();
        self.think();
        self.hold_leash();
        let act = self.act();
        self.move_body(&act);
        self.settle_springs(&act);
        self.tap_spot();
        self.fly();

        self.scatter_wait -= TICK;
        if let Some(glyph) = act.scatter
            && self.scatter_wait < 0.0
        {
            self.scatter_wait = 0.045;
            self.scatter(glyph);
        }

        self.before = self.after;
        self.anchor_before = self.anchor_after;
        self.anchor_after = self.sim.position.truncate();
        self.after = self.compose();
        self.sway_flesh();
        self.pointer_was = self.pointer;
    }

    fn sway_flesh(&mut self) {
        let z = self.after.position.z;
        let [last, older] = self.height;
        let push = ((z - 2.0 * last + older) / (TICK * TICK)).clamp(-50.0, 50.0);
        self.height = [z, last];
        let dangling = self.mood() == Some(Mood::Held);
        self.squash.pull(1.0 - if dangling { 0.0 } else { 0.003 * push }, 26.0, 0.35, TICK);
        if !dangling {
            self.after.stretch *= self.squash.at.clamp(0.82, 1.14);
        }

        let goal = self.after.rope.map(|p| p + self.ground.extend(0.0));
        self.depth = match self.mood() {
            _ if self.after.is_sunk() => f32::NEG_INFINITY,
            Some(Mood::Held) => -1.0,
            _ => (self.depth.max(-1.0) + TICK * 2.6).min(0.0),
        };
        self.tail.follow(goal, self.depth, TICK);
        self.after.rope = self.tail.seen_from(self.ground);

        let pace = (self.sim.velocity.truncate().length() / self.body.gait.max_speed).max(self.airy * 1.3);
        let loose = 0.4 + self.model.blueprint.temperament.floppy;
        self.ears[0].pull(-0.40 * pace * loose - 0.012 * push * loose, 22.0 - 6.0 * loose, 0.30, TICK);
        self.ears[1].pull(-0.05 * self.sim.spin.z * loose, 20.0, 0.35, TICK);
    }

    fn think(&mut self) {
        let gap = self.gap();
        let roaming = self.leash.taut && self.leash.roam > STROLLING;
        let far = if self.leash.taut { roaming } else { gap.is_some_and(|g| g.length() > LEAVE) };
        let stroked = gap.is_some_and(|g| {
            let up = self.model.blueprint.head_centre.z * 0.55;
            let on = vec2(g.x, (g.y - up / PITCH.tan()) * 0.5);
            on.length() < 0.5
        }) && (0.4..9.0).contains(&self.pointer_speed);
        self.petting = (self.petting + if stroked { TICK } else { -TICK * 0.6 }).clamp(0.0, 1.5);

        if self.away && !matches!(self.state, State::Act(Mood::Hide | Mood::Emerge) | State::Gone) {
            if let State::Act(mood) = self.state {
                self.finish(mood);
            }
            self.begin(Mood::Hide);
        }
        if !self.away && self.is_upset() {
            return;
        }
        match self.state {
            State::Gone => {
                if !self.away {
                    self.begin(Mood::Emerge);
                }
            }
            State::Travel => {
                let Some(g) = gap else {
                    self.state = State::Face(self.camera_side());
                    return;
                };
                if let Some(spot) = self.errand {
                    let moved_on = self.pointer.is_some_and(|p| p.distance(spot) > ERRAND);
                    if moved_on {
                        self.errand = None;
                    } else if self.reach_for(spot) {
                        return;
                    }
                }
                let there = if self.leash.taut { !roaming && self.clock > 0.15 } else { g.length() < ARRIVE };
                if there {
                    self.state = State::Face(self.camera_side());
                    self.clock = 0.0;
                }
            }
            State::Face(to) => {
                if far {
                    self.state = State::Travel;
                } else if wrap(to - self.sim.heading()).abs() < 0.22 || self.clock > 1.6 {
                    self.begin(Mood::Idle);
                }
            }
            State::Act(mood) => {
                let resting = matches!(mood, Mood::Idle | Mood::Nap);
                if self.petting > 0.55 && self.petted < 0.0 && resting {
                    self.petting = 0.0;
                    self.petted = 4.0;
                    self.begin(Mood::Happy);
                    return;
                }
                if self.clock > self.length {
                    if mood == Mood::Hide {
                        self.state = State::Gone;
                        self.puffs.clear();
                        return;
                    }
                    self.finish(mood);
                    self.begin(match mood {
                        Mood::Tumble if self.stars > 0.0 => Mood::Dizzy,
                        Mood::Tumble => Mood::Shake,
                        _ => Mood::Idle,
                    });
                    return;
                }
                let committed = matches!(
                    mood,
                    Mood::Hide | Mood::Emerge | Mood::Held | Mood::Fall | Mood::Tumble | Mood::Dizzy
                );
                if roaming && (!committed || (mood == Mood::Dizzy && self.clock > 0.9)) {
                    self.finish(mood);
                    self.state = State::Travel;
                    self.clock = 0.0;
                    return;
                }
                match mood {
                    Mood::Tap => {
                        if let Some(next) = self.swat.next
                            && self.swat.is_done_with_spot(self.clock)
                            && !self.reach_for(next)
                        {
                            self.errand = self.swat.next.take();
                        }
                    }
                    Mood::Nap if far && self.still < 0.5 => self.begin(Mood::Wake),
                    Mood::Idle | Mood::Trick(_) | Mood::Happy if far => {
                        self.finish(mood);
                        self.state = State::Travel;
                        self.clock = 0.0;
                    }
                    Mood::Idle if self.still > self.nap_delay() => self.begin(Mood::Nap),
                    Mood::Idle => {
                        self.until_trick -= TICK;
                        if self.until_trick < 0.0 {
                            let habits = self.species.habits();
                            let pick = self.dice.unit() * habits.tricks().count() as f32;
                            if let Some(trick) = habits.tricks().nth(pick as usize) {
                                self.begin(trick.mood);
                            }
                        }
                    }
                    _ => {}
                }
                if self.puff_wait < 0.0 {
                    match mood {
                        Mood::Nap => {
                            self.puff_wait = 1.5;
                            self.puff(Glyph::Zed, 0.085);
                        }
                        Mood::Happy => {
                            self.puff_wait = 0.5;
                            self.puff(Glyph::Heart, 0.10);
                        }
                        Mood::Trick(_) => {
                            self.puff_wait = 0.8;
                            match self.species.habits().known(mood).and_then(|m| m.sound) {
                                Some(Sound::Call) => self.puff(Glyph::Note, 0.10),
                                Some(Sound::Happy) => self.puff(Glyph::Heart, 0.09),
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn stand_still(&mut self) {
        self.drift = Vec2::ZERO;
        self.rush = 0.0;
        self.airy = 0.0;
        self.floor = 0.0;
        self.taut = 0.0;
        self.lean = Default::default();
        self.smear = Spring::default();
        self.lunge = Default::default();
        self.leash.release();
    }

    fn feel_motion(&mut self) {
        let moved = match (self.pointer_was, self.pointer) {
            (Some(a), Some(b)) => b - a,
            _ => Vec2::ZERO,
        };
        self.pointer_way += (moved / TICK - self.pointer_way) * (1.0 - (-TICK / 0.05f32).exp());
        let watching = !matches!(self.state, State::Gone | State::Act(Mood::Nap));
        self.daze.watch(self.pointer.filter(|_| watching), TICK);
        self.floor *= (-TICK / FLOOR_STOPS).exp();
        if self.floor.abs() < 0.01 {
            self.floor = 0.0;
        }
        let dizzy = matches!(self.state, State::Act(Mood::Tumble | Mood::Dizzy)) && self.stars > 0.0;
        let seated = self.mood() == Some(Mood::Dizzy) && self.clock < crate::moves::DIZZY - 0.9;
        let up = if seated {
            1.0
        } else if dizzy {
            0.02
        } else {
            0.0
        };
        self.stars += (up - self.stars) * (1.0 - (-TICK * 7.0f32).exp());
        if self.stars < 0.01 && !dizzy {
            self.stars = 0.0;
        }
    }

    fn is_upset(&mut self) -> bool {
        let State::Act(mood) = self.state else {
            return self.is_grabbed() || self.is_tripped();
        };
        match mood {
            Mood::Hide | Mood::Emerge => false,
            Mood::Held => {
                if self.press.is_none() || self.pointer.is_none() {
                    self.let_go();
                }
                self.press.is_none()
            }
            Mood::Fall | Mood::Tumble => self.is_grabbed(),
            _ => self.is_grabbed() || self.is_tripped(),
        }
    }

    fn is_grabbed(&mut self) -> bool {
        let Some(press) = self.press.filter(|p| p.drags()) else {
            return false;
        };
        let caught = self.gap().is_some_and(|g| g.length() < POUNCE) && self.is_toying();
        let asleep = self.mood() == Some(Mood::Nap);
        if !press.on && (!caught || asleep || self.pointer_way.length() > 14.0) {
            return false;
        }
        let habit = self.species.habits().grip;
        let hangs_on = !press.on && habit != Grip::Flap;
        self.grip = if hangs_on { Grip::Cling } else { habit };
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
        self.lifted_from = (self.loft, Vec2::ZERO);
        self.begin(Mood::Held);
        self.swat.next = None;
        self.errand = None;
        self.drift = Vec2::ZERO;
        self.rush = 0.0;
        self.bob = Bob::hanging(0.2);
        self.swung = flattened(self.pointer_way);
        self.hover = 0.0;
        if let Some(p) = self.pointer {
            self.leash.take(self.anchor_after, p);
            self.lifted_from.1 = self.leash.offset();
        }
        true
    }

    fn let_go(&mut self) {
        let thrown = flattened(self.pointer_way);
        self.drift = vec2(thrown.x, thrown.y * 0.8).clamp_length_max(FASTEST_THROW);
        self.rise = (thrown.y * 0.35).clamp(0.0, 1.7);
        if self.pointer.is_none() || self.pointer_way.length() < 0.4 {
            self.drift = Vec2::ZERO;
        }
        self.finish(Mood::Held);
        self.begin(Mood::Fall);
        self.leash.release();
    }

    fn land(&mut self) {
        self.squash.speed -= (0.8 + self.rise.abs() * 0.55).min(3.0);
        for _ in 0..6 {
            self.scatter(Glyph::Dust);
        }
        let fast = self.drift.length();
        self.rise = 0.0;
        self.finish(Mood::Fall);
        if fast > 3.4 && self.footing < 0.0 {
            self.tumble(self.drift, false);
        } else if self.daze.is_reeling() {
            self.sit_dizzily();
        } else {
            self.begin(Mood::Shake);
        }
    }

    fn is_tripped(&mut self) -> bool {
        let slipped = self.floor.abs() > SLIPS && self.footing < 0.0;
        if slipped {
            self.leave_act();
            self.tumble(Vec2::Y * self.floor, false);
            return true;
        }
        if !self.daze.is_reeling() || self.mood() == Some(Mood::Nap) {
            return false;
        }
        let running = if self.leash.taut { self.leash.velocity } else { self.sim.velocity.truncate() };
        self.leave_act();
        if self.state == State::Travel && running.length() > 0.6 {
            self.tumble(running, true);
        } else {
            self.sit_dizzily();
        }
        true
    }

    fn leave_act(&mut self) {
        if let State::Act(mood) = self.state {
            self.finish(mood);
        }
    }

    fn sit_dizzily(&mut self) {
        self.daze.give_in();
        self.stars = 0.02;
        self.begin(Mood::Dizzy);
    }

    fn tumble(&mut self, along: Vec2, dizzy: bool) {
        self.footing = FOOTING;
        self.begin(Mood::Tumble);
        self.turn = 0.0;
        self.way = along.normalize_or(Vec2::X);
        self.drift = along.clamp_length_max(FASTEST_THROW);
        self.rolls = if along.length() > 3.0 { 2.0 } else { 1.0 };
        self.rolled = 0.0;
        self.length = 0.35 + 0.42 * self.rolls;
        self.rush = 0.0;
        self.errand = None;
        if dizzy {
            self.daze.give_in();
            self.stars = 0.02;
        }
        for _ in 0..3 {
            self.scatter(Glyph::Dust);
        }
    }

    fn hold_leash(&mut self) {
        let hiding = matches!(self.state, State::Gone | State::Act(Mood::Hide | Mood::Emerge));
        let held = self.mood() == Some(Mood::Held);
        let Some(pointer) = self.pointer.filter(|_| held || (self.is_instant() && !hiding)) else {
            if self.leash.taut {
                self.leash.release();
            }
            return;
        };
        if !self.leash.taut {
            self.leash.take(self.anchor_after, pointer);
        }
        if held {
            let hung = vec2(0.0, -self.hover / PITCH.tan());
            let w = smooth(self.clock / LIFTING);
            self.leash.pull(pointer, self.lifted_from.1.lerp(hung, w), TICK);
        } else {
            let beside = self.leash.beside(self.pointer_way * TICK, TICK);
            self.leash.reel(pointer, beside, TICK);
        }
    }

    fn carry_along(&mut self, from: Vec2) {
        let mood = self.mood();
        match mood {
            Some(Mood::Fall | Mood::Held) => {}
            Some(Mood::Tumble) => {
                let late = |t: f32| t - 0.07 * (1.0 - (-t / 0.07).exp());
                let t = (late(self.clock / self.length) / late(1.0)).min(1.0);
                let rolled = self.rolls * TAU * t * (1.9 - 0.9 * t);
                let speed = ((rolled - self.rolled) / TICK * ROLL).max(0.0);
                let was = self.drift.length();
                self.drift = self.way * (was + (speed - was) * (1.0 - (-TICK * 14.0f32).exp()));
                self.rolled = rolled;
            }
            _ => {
                self.drift *= (-TICK * 7.0f32).exp();
                if self.drift.length() < 0.02 {
                    self.drift = Vec2::ZERO;
                }
            }
        }
        if self.state != State::Travel {
            self.rush *= (-TICK * 20.0f32).exp();
        }
        let floor = Vec2::Y * self.floor;
        let ahead = Vec2::from_angle(self.sim.heading());
        let hop = if mood == Some(Mood::Tap) {
            self.swat.hopped(self.clock) - self.swat.hopped(self.clock - TICK)
        } else {
            Vec2::ZERO
        };
        let own = matches!(mood, Some(Mood::Fall | Mood::Tumble));
        let base = if own { from } else { self.sim.position.truncate() };
        let carried = self.drift + ahead * self.rush + if own { Vec2::ZERO } else { floor };
        let taut = self.leash.taut;
        let target = if taut { self.leash.target() } else { base + carried * TICK + hop };
        self.carry(target - self.sim.position.truncate());

        let lunge = if taut
            && mood == Some(Mood::Tap)
            && self.clock < self.swat.strike() + self.swat.kind.seconds()
        {
            self.swat.hopped(self.clock)
        } else {
            Vec2::ZERO
        };
        self.lunge[0].pull(lunge.x, 24.0, 1.0, TICK);
        self.lunge[1].pull(lunge.y, 24.0, 1.0, TICK);

        let slid = target - self.ground;
        let lost = slid - slid.clamp_length_max(8.0 * TICK);
        self.tail.shift(-lost.extend(0.0));
        self.ground = target;

        self.slide = if taut { self.leash.velocity } else { self.drift } + floor;
        let pace = if taut { self.leash.velocity } else { carried }.clamp_length_max(9.0);
        let jerk = (pace - self.pace).clamp_length_max(1.5);
        self.pace += jerk;
        let loose = if own || mood == Some(Mood::Held) { 0.0 } else { 1.0 };
        self.lean[0].speed -= jerk.x * 0.34 * loose;
        self.lean[1].speed -= jerk.y * 0.34 * loose;
        self.lean.iter_mut().for_each(|l| l.pull(0.0, 17.0, 0.32, TICK));
        self.smear.speed += jerk.dot(ahead) * 0.30 * loose;
        self.smear.pull(0.20 * self.airy, 19.0, 0.36, TICK);

        let g = self.body.gait;
        let over = if taut { self.leash.velocity.length() - g.max_speed * 0.95 } else { self.rush };
        let flying = if self.state == State::Travel && !self.glider.up {
            smooth(over / (g.max_speed * 0.6))
        } else {
            0.0
        };
        let rate = if flying > self.airy { 7.0 } else { 6.0 };
        self.airy = (self.airy + (flying - self.airy).clamp(-rate * TICK, rate * TICK)).clamp(0.0, 1.0);
        self.bound = if self.airy > 0.0 { (self.bound + TICK * 1.9).fract() } else { 0.0 };
    }

    fn tap_spot(&mut self) {
        let tapping = (self.mood() == Some(Mood::Tap)).then_some(self.clock);
        if self.swat.step(tapping, TICK) {
            self.squash.speed -= 0.7;
            let at = ground_to_screen((self.swat.spot - self.sim.position.truncate()).extend(0.0));
            for side in [-1.0, 1.0] {
                let drift = vec2(side * self.dice.range(0.15, 0.3), -0.10);
                self.puffs.push(Puff { glyph: Glyph::Dust, at, drift, age: 0.0, life: 0.4, size: 0.055 });
            }
        }
    }

    fn fly(&mut self) {
        match self.mood() {
            Some(Mood::Held) => self.swing(),
            Some(Mood::Fall) => {
                self.rise -= DROP * TICK;
                self.loft.shift.z += self.rise * TICK;
                let keep = (-TICK * 11.0 * smooth(self.clock / 0.15 + 0.1)).exp();
                self.loft.shift.x *= keep;
                self.loft.shift.y *= keep;
                self.loft.turn = self.loft.turn.slerp(Quat::IDENTITY, 1.0 - keep).normalize();
                self.loft.nod += (1.0 - self.loft.nod) * (1.0 - keep);
                self.taut *= keep;
                if self.loft.shift.z <= 0.0 && self.rise < 0.0 {
                    self.loft.shift.z = 0.0;
                    self.land();
                }
            }
            Some(Mood::Tumble) => {
                let t = self.rolled / (self.rolls * TAU);
                let axis = Vec3::Z.cross(self.way.extend(0.0));
                self.loft.nod = 1.0;
                self.loft.turn = Quat::from_axis_angle(axis, self.rolled);
                self.loft.shift = Vec3::ZERO;
                let mut pose = self.stance_pose();
                self.loft.raise(&mut pose);
                let bounce = 0.10 * (self.rolled * 1.5).sin().abs() * (1.0 - t);
                self.loft.shift.z = (-self.lowest(&pose)).max(0.0) + bounce;
                if t >= 1.0 {
                    self.loft.turn = Quat::IDENTITY;
                }
            }
            _ => {
                self.taut *= (-TICK * 10.0f32).exp();
                self.loft.settle(12.0 * smooth(self.clock / 0.2), TICK);
            }
        }
    }

    fn swing(&mut self) {
        let b = &self.model.blueprint;
        let pose = self.stance_pose();
        let bones = pose.bones(b);
        let pivot = match self.grip {
            Grip::Cling => (pose.feet[0] + pose.feet[1]) * 0.5,
            Grip::Scruff | Grip::Flap => {
                let nape = b.spine.neck + vec3(-0.03, 0.0, b.neck_ring * 0.85);
                bones[THORAX].transform_point3(nape)
            }
            Grip::Belly | Grip::Ball | Grip::Shell => {
                let bulk = b.bulk.iter().find(|l| l.bone == LUMBAR);
                let top = bulk.map_or(b.centre, |l| l.centre + Vec3::Z * l.radius.z * 0.85);
                bones[LUMBAR].transform_point3(top)
            }
        };
        let middle = match self.grip {
            Grip::Ball => {
                let tail = bones[PELVIS].transform_point3(b.tail[0]);
                bones[HEAD].transform_point3(b.head_centre).lerp(tail, 0.5)
            }
            _ => bones[LUMBAR].transform_point3(b.mass.centre),
        };
        let weight = middle - pivot;
        let long = weight.length().max(0.12);
        let rest = weight.normalize_or(Vec3::NEG_Z);
        let hang = Quat::from_rotation_arc(rest, Vec3::NEG_Z);

        let moved = match (self.pointer_was, self.pointer) {
            (Some(a), Some(b)) => flattened(b - a) / TICK,
            _ => Vec2::ZERO,
        };
        let jerked = moved - self.swung;
        self.swung = moved;
        let ends = pose.hang(b);
        let tail: f32 = ends.windows(2).map(|w| w[0].distance(w[1])).sum();
        let body = ends[0].distance(pivot) * 1.28;
        let wide = ((ROOMY - tail) / body.max(0.1)).clamp(0.3, 0.73);
        let highest = -(1.0 - wide * wide).sqrt();
        self.bob.swing(long, highest, vec3(jerked.x * 0.7, jerked.y * 0.2, jerked.y * 0.5), TICK);
        self.taut = self.bob.taut(long);
        let dir = self.bob.at.normalize_or(Vec3::NEG_Z);
        for (s, to) in self.trail.iter_mut().zip(dir.to_array()) {
            s.pull(to, 13.0, 0.35, TICK);
        }

        let from = pose.position;
        let about = |turn: Quat| pivot + turn * (from - pivot) - from;
        let mut hung = pose;
        Loft { turn: hang, shift: about(hang), nod: 0.5 }.raise(&mut hung);
        self.dangle(&mut hung, Vec3::NEG_Z);
        let feet = hung.feet.iter().map(|f| f.z - 0.02).fold(f32::MAX, f32::min);
        let high = pivot.z - self.lowest(&hung).min(feet) + CLEAR;
        self.hover = if self.hover == 0.0 { high } else { self.hover + (high - self.hover) * TICK * 4.0 };

        let turn = Quat::from_rotation_arc(rest, dir);
        let grip = vec3(0.0, 0.0, self.hover) - pivot;
        let swung = Loft { turn, shift: about(turn) + grip, nod: 0.5 };
        let x = self.clock / LIFTING;
        self.loft = self.lifted_from.0.lerp(&swung, smooth(x));
        self.loft.shift.z += 0.12 * (x.clamp(0.0, 1.0) * PI).sin();
    }

    fn nap_delay(&self) -> f32 {
        self.temper.nap_after * (1.5 - self.model.blueprint.temperament.sleepy)
    }

    fn camera_side(&self) -> f32 {
        let toward = self.gap().map_or(0.0, |g| g.x.signum());
        -PI * 0.5 + FACING * toward
    }

    fn finish(&mut self, mood: Mood) {
        let act = perform(self.species, mood, self.cue());
        let turned = act.posture.yaw;
        let whole = (turned / TAU).round() * TAU;
        let extra = turned - whole;
        self.posture[YAW].at -= turned;
        if extra.abs() > 0.05 {
            let heading = self.sim.heading() + extra;
            self.sim = Sim::new(&self.body, self.sim.position, heading);
        }
    }

    fn cue(&self) -> Cue {
        let b = &self.model.blueprint;
        let aim =
            self.gap().map(|g| Quat::from_rotation_z(-self.sim.heading()) * g.extend(0.0)).unwrap_or(Vec3::X);
        let reach = vec3(aim.x.max(0.1), aim.y, 0.0).normalize_or(Vec3::X) * 0.24;
        Cue {
            t: self.clock,
            grip: self.grip,
            strike: self.swat.strike(),
            aim: reach + Vec3::Z * b.spine.atlas.z * 0.55,
            variant: self.variant,
            tall: b.head_centre.z,
            turn: self.turn,
            left: self.left,
        }
    }

    fn act(&self) -> Act {
        let mut act = match self.state {
            State::Act(mood) => perform(self.species, mood, self.cue()),
            State::Gone => perform(self.species, Mood::Hide, Cue { t: HIDING, ..self.cue() }),
            _ if self.airy > 0.0 => leap(self.species.is_bird(), self.bound, self.airy),
            _ => Act::STAND,
        };
        match self.mood() {
            Some(Mood::Hide | Mood::Emerge | Mood::Held | Mood::Fall | Mood::Tumble) => {}
            Some(Mood::Nap) => stir(&mut act, (self.slide.length() * 0.35).min(1.0), self.age),
            Some(mood) => {
                if mood == Mood::Tap {
                    let hop = self.swat.hop_height(self.clock);
                    act.posture.lift += hop;
                    act.posture.tuck = act.posture.tuck.max((hop * 14.0).min(1.0));
                }
                let much = smooth((self.slide.length() - 0.25) / 0.9);
                if much > 0.0 {
                    let back = Vec2::from_angle(-self.sim.heading() - act.posture.yaw);
                    let step = self.leash.velocity - Vec2::Y * self.floor;
                    scrabble(&mut act, much, back.rotate(self.slide), back.rotate(step), self.age);
                }
            }
            None => {}
        }
        if self.is_toying() && self.mood().is_none() {
            act.eyes = Eyes::Happy;
        }
        act
    }

    fn move_body(&mut self, act: &Act) {
        let posing = matches!(self.state, State::Act(_) | State::Gone);
        let rise = if self.leash.taut { RISE * 2.0 } else { RISE };
        self.posing = (self.posing + if posing { TICK * 7.0 } else { -TICK * rise }).clamp(0.0, 1.0);
        let from = self.sim.position.truncate();
        if self.glides() {
            self.carry_along(from);
            return;
        }
        if posing {
            let heading = self.sim.heading();
            let step = Quat::from_rotation_z(heading) * Vec3::X * act.drift * TICK;
            if self.posing >= 1.0 || act.drift > 0.0 {
                let at = self.sim.position + step;
                self.sim = Sim::new(&self.body, at, heading);
            } else {
                self.sim.steer(&self.body, Command::default());
                self.sim.step(&self.body, &self.policy);
            }
        } else {
            let g = self.body.gait;
            let goal = match self.state {
                State::Face(to) => Command {
                    forward: 0.0,
                    turn: (wrap(to - self.sim.heading()) * 4.0).clamp(-g.max_turn * 0.8, g.max_turn * 0.8),
                },
                _ => self.chase(),
            };
            let assist = 1.0 - 1.0 / self.zest();
            if assist > 0.0 {
                let off = self.course().map_or(0.0, |way| wrap(way - self.sim.heading()));
                let off =
                    if let State::Face(to) = self.state { wrap(to - self.sim.heading()) * 0.4 } else { off };
                let whip = (WHIPS * TICK) * smooth(self.clock / 0.10 + 0.25);
                self.swivel((off * assist * (1.0 - (-TICK * 17.0).exp())).clamp(-whip, whip));
            }
            self.sim.steer(&self.body, goal);
            self.sim.step(&self.body, &self.policy);
        }
        if self.sim.fallen(&self.body) {
            let heading = if self.sim.rotation.is_finite() { self.sim.heading() } else { 0.0 };
            let at =
                if self.sim.position.is_finite() { self.sim.position } else { self.anchor_after.extend(0.0) };
            if self.after.is_finite() {
                self.mend = Some((self.after, 0.0));
            }
            self.sim = Sim::new(&self.body, at, heading);
        }
        self.carry_along(from);
    }

    fn zest(&self) -> f32 {
        let speed = self.temper.speed.clamp(0.3, INSTANT);
        let own = if speed <= 1.0 { 1.0 } else { 1.0 / (INSTANT - speed).max(0.04) };
        if self.is_toying() { own * EAGER } else { own }
    }

    fn is_instant(&self) -> bool {
        self.temper.speed >= INSTANT - 0.01
    }

    fn is_toying(&self) -> bool {
        self.press.is_some_and(|p| !p.on && p.moved && p.age > TOYING)
    }

    fn course(&self) -> Option<f32> {
        if self.leash.taut {
            let v = self.leash.velocity;
            return (v.length() > 0.3).then(|| v.to_angle());
        }
        self.gap().map(|g| g.to_angle())
    }

    fn chase(&mut self) -> Command {
        let g = self.body.gait;
        let (Some(gap), Some(course)) = (self.gap(), self.course()) else {
            self.rush = 0.0;
            return Command::default();
        };
        let daze = self.daze.amount();
        let unsure = daze * (0.7 * wave(self.age, 0.45) + 0.4 * wave(self.age, 0.75));
        let falter = 1.0 - 0.45 * daze * (0.5 + 0.5 * wave(self.age, 0.6));
        let zest = self.zest();
        let off = wrap(course - self.sim.heading()) + if self.leash.taut { 0.0 } else { unsure };
        let hurry =
            if self.thrill > 0.0 || zest > 1.0 { 1.0 } else { 0.92 } * self.temper.speed.clamp(0.3, 1.0);
        let most = g.max_speed * hurry * falter;
        let ease = (self.clock * 3.0 * zest).min(1.0);
        let wanted = if self.leash.taut {
            self.leash.velocity.length()
        } else {
            ((gap.length() - ARRIVE * 0.75) * 2.4 * zest).clamp(0.35, most * zest)
        };
        let speed = wanted.min(most);
        let ahead = off.cos().max(0.0).powf(1.4);
        let turn = (off * 4.5).clamp(-g.max_turn, g.max_turn);
        let rush = (wanted - most).max(0.0) * ahead * ease;
        let rate = if rush > self.rush { 5.0 * zest } else { 40.0 };
        self.rush += (rush - self.rush) * (1.0 - (-TICK * rate).exp());
        Command { forward: speed * ahead * ease, turn: turn * (1.0 - 0.35 * speed / g.max_speed * ahead) }
    }

    fn settle_springs(&mut self, act: &Act) {
        let want = act.posture.channels();
        let begun = if self.mood().is_some() { smooth(self.clock / 0.12) } else { 1.0 };
        let eager = act.snap * (0.45 + 0.55 * begun);
        for (i, (s, to)) in self.posture.iter_mut().zip(want).enumerate() {
            if TURNS.contains(&i) {
                s.at -= ((s.at - to) / TAU).round() * TAU;
            }
            s.pull(to, (13.0 * eager).min(45.0), 0.85, TICK);
        }
        self.eyes = act.eyes;

        let heading = self.sim.heading();
        let (mut yaw, mut pitch) = (0.0, 0.0);
        if let Some(g) = self.gap() {
            let off = wrap(g.y.atan2(g.x) - heading);
            yaw = off.clamp(-1.0, 1.0) * if off.abs() > 2.4 { 0.3 } else { 1.0 };
            let b = &self.model.blueprint;
            pitch = ((b.head_centre.z - 0.35) / g.length().max(0.4)).atan().clamp(-0.4, 0.38) * 0.45 - 0.20;
        }
        self.look[0].pull(yaw, 11.0, 1.0, TICK);
        self.look[1].pull(pitch, 11.0, 1.0, TICK);

        if let Some((_, age)) = &mut self.mend {
            *age += TICK * 4.0;
            if *age >= 1.0 {
                self.mend = None;
            }
        }
    }

    fn compose(&self) -> Pose {
        let mut pose = self.stance_pose();
        for ear in &mut pose.ears {
            ear.x += self.ears[0].at.clamp(-1.1, 0.6);
            ear.y += self.ears[1].at.clamp(-0.4, 0.4);
        }
        if !self.loft.is_grounded() {
            self.loft.raise(&mut pose);
            if self.mood() != Some(Mood::Held) {
                pose.position.z += (-self.lowest(&pose) - pose.sink).max(0.0);
                pose.feet = pose.feet.map(|f| f.with_z(f.z.max(-pose.sink)));
            }
        }
        self.dangle(&mut pose, Vec3::from(self.trail.map(|s| s.at)));
        let lunge = vec2(self.lunge[0].at, self.lunge[1].at).extend(0.0);
        pose.position += lunge;
        pose.feet = pose.feet.map(|f| f + lunge);
        self.swat.touch(&self.model.blueprint, &mut pose, self.sim.position.truncate(), self.clock);
        pose.eyes = self.eyes;
        pose.eye_open = if self.blink < 0.0 { 0.0 } else { 1.0 };
        if let Some((from, t)) = &self.mend {
            let eyes = pose.eyes;
            pose = from.lerp(&pose, t * t * (3.0 - 2.0 * t));
            pose.eyes = eyes;
        }
        pose.rope = pose.hang(&self.model.blueprint);
        pose
    }

    fn stance_pose(&self) -> Pose {
        let w = smooth(self.posing).max(smooth(self.airy));
        let mut pose = if w <= 0.0 {
            self.running_pose()
        } else if w >= 1.0 {
            self.resting_pose()
        } else {
            self.running_pose().lerp(&self.resting_pose(), w)
        };
        let along = matches!(self.grip, Grip::Scruff | Grip::Cling);
        if self.glider.aloft > 0.0
            && let Some(g) = self.species.glide()
        {
            pose = pose.lerp(&self.soaring_pose(&g), smooth(self.glider.aloft));
        }
        pose.smear = self.smear.at.clamp(-0.22, 0.45) + if along { self.taut } else { 0.0 };
        pose.stretch *= 1.0 + if along { 0.0 } else { self.taut };
        let lean = vec2(self.lean[0].at, self.lean[1].at).clamp_length_max(0.16);
        if lean.length() > 1e-4 {
            let tilt = Quat::from_scaled_axis(Vec3::Z.cross(lean.extend(0.0)) * 1.3);
            pose.position += lean.extend(0.0);
            pose.rotation = tilt * pose.rotation;
            pose.head = Quat::IDENTITY.slerp(tilt, 0.5) * pose.head;
        }
        let daze = self.daze.amount();
        if daze > 0.0 && self.mood() != Some(Mood::Nap) {
            let facing = Quat::from_rotation_z(self.sim.heading());
            let about = |axis: Vec3, much: f32| Quat::from_axis_angle(facing * axis, much * daze);
            pose.head = about(Vec3::X, 0.36 * wave(self.age, 1.1))
                * about(Vec3::Z, 0.24 * wave(self.age, 0.8))
                * pose.head;
            pose.rotation = about(Vec3::X, 0.13 * wave(self.age + 0.2, 1.1)) * pose.rotation;
        }
        pose
    }

    fn dangle(&self, pose: &mut Pose, trail: Vec3) {
        let limp = Posture::from_channels(&self.posture.map(|s| s.at)).limp;
        let w = smooth(self.posing);
        if limp[0].max(limp[1]) * w < 1e-3 {
            return;
        }
        let b = &self.model.blueprint;
        let p = Posture::from_channels(&self.posture.map(|s| s.at));
        let trunk = pose.trunk(b);
        for leg in 0..4 {
            let (hub, much) = if is_fore(leg) { (trunk.thorax, limp[0]) } else { (trunk.pelvis, limp[1]) };
            let hip = hub.transform_point3(b.root(leg));
            let foot = hip + trail * b.limb(leg).long() * 0.92 + pose.rotation * p.feet[leg].with_z(0.0);
            pose.feet[leg] = pose.feet[leg].lerp(foot, (much * w).clamp(0.0, 1.0));
        }
    }

    fn running_pose(&self) -> Pose {
        let b = &self.model.blueprint;
        let s = &self.sim;
        let at = s.position.truncate().extend(0.0);
        let heading = s.heading();
        let mut pose = Pose::rest(b);
        pose.position = s.position - at + s.rotation * (b.centre - self.body.centre);
        pose.rotation = s.rotation;
        let ahead = Quat::from_rotation_z(heading) * Vec3::X;
        pose.feet = std::array::from_fn(|leg| {
            let f = s.feet[leg] - at + ahead * b.limb(leg).heel();
            f.with_z(f.z.max(0.0))
        });
        pose.bend = s.spine + vec2(0.0, (s.spin.z * 0.07).clamp(-0.4, 0.4));
        let pace = s.velocity.truncate().length() / self.body.gait.max_speed;
        if b.biped() {
            let open = 0.10 + self.body.gait.flutter * pace;
            pose.wings = [vec2(open * 0.35 * (s.phase * TAU * 2.0).sin() * pace, open); 2];
        }
        let beat = (s.phase * TAU).sin();
        let wag = beat * (0.10 + 0.30 * b.temperament.wag) * self.sim.velocity.length().min(1.0);
        for (i, t) in pose.tail.iter_mut().enumerate() {
            t.x += if i == 0 { 0.22 * pace } else { 0.0 };
            t.y += wag * (0.35 + 0.2 * i as f32);
        }
        let nod = -s.velocity.z * 0.05;
        pose.head = Quat::from_rotation_z(heading + self.look[0].at * 0.7)
            * Quat::from_rotation_y((self.look[1].at * 0.6 + nod).clamp(-0.5, 0.5));
        pose
    }

    fn resting_pose(&self) -> Pose {
        let b = &self.model.blueprint;
        let p = Posture::from_channels(&self.posture.map(|s| s.at));
        let heading = Quat::from_rotation_z(self.sim.heading() + p.yaw);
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
            * Quat::from_rotation_z(p.head_yaw + p.bend_yaw * 0.5 + self.look[0].at * p.look)
            * Quat::from_rotation_x(p.roll)
            * Quat::from_rotation_y(p.head_pitch + self.look[1].at * p.look)
            * Quat::from_rotation_x(p.head_roll);
        pose.ears = [0, 1].map(|i| vec2(p.ear_pitch[i], p.ear_spread[i]));
        for (i, t) in pose.tail.iter_mut().enumerate() {
            let [pitch, yaw] = if i == 0 { [p.tail_pitch, p.tail_yaw] } else { [p.tail_curl, p.tail_sway] };
            *t = *t * (1.0 - p.tail_drop) + vec2(pitch, yaw);
        }
        pose.wings = [0, 1].map(|i| vec2(p.wings[i], p.spread[i].clamp(0.0, 1.0)));
        pose.mouth = p.mouth.max(0.0);
        pose.tongue = p.tongue.max(0.0);
        pose.throat = p.throat.max(0.0);
        pose.prop = p.prop.max(0.0);
        pose.den = p.den.max(0.0);
        pose.sink = p.sink.max(0.0);

        let drop = -self.lowest(&pose) + p.lift.max(0.0);
        pose.position.z += drop * p.settle.clamp(0.0, 1.0);
        pose.position.z -= self.lowest(&pose).min(0.0);
        pose.position.z -= pose.sink;

        for leg in 0..4 {
            let foot = b.foot(leg) + p.feet[leg];
            let planted = heading * (foot - under);
            let carried = pose.position + rotation * (foot - b.centre);
            pose.feet[leg] = planted.lerp(carried, p.tuck.clamp(0.0, 1.0));
            pose.feet[leg].z = pose.feet[leg].z.max(-pose.sink);
        }
        pose
    }

    fn lowest(&self, pose: &Pose) -> f32 {
        let b = &self.model.blueprint;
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
}

fn flattened(ground: Vec2) -> Vec2 {
    vec2(ground.x, ground.y * PITCH.sin())
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn wrap(a: f32) -> f32 {
    a - (a / TAU).round() * TAU
}

#[cfg(test)]
mod reactions;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anatomy::{Blueprint, GIRDLE, limb};

    fn chase_for(pet: &mut Pet, seconds: f32, fps: f32, target: Vec2) -> Vec2 {
        let mut at = Vec2::ZERO;
        for _ in 0..(seconds * fps) as usize {
            at += pet
                .update(1.0 / fps, Input { pointer: Some(target - at), clicked: false, ..Input::default() });
        }
        at
    }

    fn knees_and_ankles(pose: &Pose, b: &Blueprint) -> [[Vec3; 2]; 4] {
        let bones = pose.bones(b);
        let level = pose.rotation.inverse();
        std::array::from_fn(|leg| {
            let rest = b.standing(leg);
            [2, 3]
                .map(|i| level * (bones[limb(leg, GIRDLE + i)].transform_point3(rest.at[i]) - pose.position))
        })
    }

    #[test]
    fn knees_and_ankles_never_jump_between_frames() {
        for s in Species::ALL {
            let b = s.blueprint();
            for pace in [0.3, 0.5, 0.75, 1.0] {
                let mut pet = Pet::new(s, 0, Accessory::None, 5);
                pet.race_with(trained(s));
                pet.temper.speed = pace;
                pet.set_off();
                let far = Input { pointer: Some(vec2(40.0, 0.0)), ..Input::default() };
                for _ in 0..150 {
                    pet.update(TICK, far);
                }
                let mut last = knees_and_ankles(&pet.after, &b);
                for _ in 0..120 {
                    pet.update(TICK, far);
                    let now = knees_and_ankles(&pet.after, &b);
                    for leg in 0..4 {
                        let [knee, ankle] = [0, 1].map(|i| now[leg][i].distance(last[leg][i]));
                        let who = s.id();
                        assert!(knee < 0.195, "{who} leg {leg} knee jumped {knee} at pace {pace}");
                        assert!(ankle < 0.215, "{who} leg {leg} ankle jumped {ankle} at pace {pace}");
                    }
                    last = now;
                }
            }
        }
    }

    #[test]
    fn every_animal_reaches_the_pointer() {
        for s in Species::ALL {
            let mut pet = Pet::new(s, 0, Accessory::None, 7);
            let target = vec2(6.0, 3.0);
            let at = chase_for(&mut pet, 11.0, 60.0, target);
            assert!(at.distance(target) < 1.6, "{} stopped at {at}", s.id());
        }
    }

    #[test]
    fn frame_rate_does_not_change_where_the_pet_goes() {
        let run = |fps: f32| {
            let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 7);
            chase_for(&mut pet, 4.5, fps, vec2(30.0, 0.0))
        };
        let reference = run(60.0);
        for fps in [10.0, 24.0, 144.0, 240.0] {
            assert!(run(fps).distance(reference) < 0.5, "{fps} fps drifted to {}", run(fps));
        }
    }

    #[test]
    fn a_long_stall_does_not_teleport_the_pet() {
        let mut pet = Pet::new(Species::Fox, 0, Accessory::None, 7);
        chase_for(&mut pet, 4.0, 60.0, vec2(50.0, 0.0));
        let jump =
            pet.update(30.0, Input { pointer: Some(vec2(50.0, 0.0)), clicked: false, ..Input::default() });
        assert!(jump.length() < 2.0);
    }

    #[test]
    fn a_still_pointer_leads_to_a_nap_and_a_moving_one_ends_it() {
        let mut pet = Pet::new(Species::Capybara, 0, Accessory::None, 7);
        chase_for(&mut pet, 40.0, 60.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        chase_for(&mut pet, 3.0, 60.0, vec2(9.0, 0.0));
        assert_ne!(pet.mood(), Some(Mood::Nap));
    }

    #[test]
    fn a_new_target_is_followed_at_once_and_without_a_jolt() {
        for s in Species::ALL {
            let tricks = s.habits().tricks().map(|m| m.mood);
            for mood in tricks.chain([Mood::Idle, Mood::Happy]) {
                for wait in [12, 40, 75, 110, 150] {
                    let mut pet = Pet::new(s, 0, Accessory::None, 7);
                    let jolt = |p: &Pet| {
                        let eyes = (p.before.eyes, p.before.eye_open);
                        Pose { eyes: eyes.0, eye_open: eyes.1, ..p.after }.apart(&p.before)
                    };
                    let mut worst = 0.0f32;
                    pet.begin(mood);
                    for _ in 0..wait {
                        pet.update(
                            TICK,
                            Input { pointer: Some(vec2(0.3, -0.3)), clicked: false, ..Input::default() },
                        );
                    }
                    let mut left = vec2(2.5, 1.5);
                    for i in 0..54 {
                        left -= pet
                            .update(TICK, Input { pointer: Some(left), clicked: i == 0, ..Input::default() });
                        worst = worst.max(jolt(&pet));
                    }
                    let name = format!("{} {mood:?} {wait}", s.id());
                    let begun = (s.blueprint().gait.max_speed * 0.12).min(0.265);
                    let far = if matches!(mood, Mood::Trick(_)) { 3.2 } else { 2.915 - begun };
                    assert!(left.length() < far, "{name} is still {} away", left.length());
                    let most = if matches!(mood, Mood::Trick(_)) { 0.26 } else { 0.2 };
                    assert!(worst < most, "{name} jumps by {worst}");
                }
            }
        }
    }

    #[test]
    fn no_mood_pushes_a_body_through_the_floor() {
        for s in Species::ALL {
            for m in s.habits().moves.iter().map(|m| m.mood).chain([Mood::Idle, Mood::Wake, Mood::Emerge]) {
                let mut pet = Pet::new(s, 0, Accessory::None, 7);
                pet.begin(m);
                for _ in 0..240 {
                    pet.update(
                        TICK,
                        Input { pointer: Some(vec2(0.6, 0.1)), clicked: false, ..Input::default() },
                    );
                    assert!(pet.after.is_finite());
                    let low = pet.lowest(&pet.after) + pet.after.sink;
                    assert!(low > -0.12, "{} {m:?} {low}", s.id());
                }
            }
        }
    }

    #[test]
    fn every_animal_can_vanish_from_anything_it_is_doing_and_come_back() {
        for s in Species::ALL {
            for mood in s.habits().moves.iter().map(|m| m.mood).chain([Mood::Idle, Mood::Wake]) {
                let mut pet = Pet::new(s, 0, Accessory::None, 7);
                pet.begin(mood);
                chase_for(&mut pet, 0.8, 60.0, vec2(0.3, -0.2));
                pet.hide();
                chase_for(&mut pet, HIDING + 0.2, 60.0, vec2(5.0, 0.0));
                assert!(pet.hidden() && !pet.has_puffs() && pet.wanted_fps() < 5.0, "{} {mood:?}", s.id());
                let mut canvas = Canvas::default();
                pet.draw(&mut canvas, 60.0, Outline::Sticker, true);
                assert!(canvas.pixels.iter().all(|p| p >> 24 == 0), "{} can still be seen", s.id());
                pet.emerge();
                chase_for(&mut pet, 2.6, 60.0, vec2(0.3, 0.0));
                assert!(!pet.hidden() && pet.after.sink < 0.02, "{} is stuck", s.id());
            }
        }
    }
}
