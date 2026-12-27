use crate::anatomy::{Blueprint, GaitStyle};
use crate::policy::{ACT, OBS, Policy};
use glam::{Mat3, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

pub const POLICY_HZ: f32 = 60.0;
const SUBSTEPS: usize = 8;
const DT: f32 = 1.0 / (POLICY_HZ * SUBSTEPS as f32);
const GRAVITY: f32 = 18.0;
const LEG_STIFFNESS: f32 = 260.0;
const LEG_DAMPING: f32 = 7.0;
const LEG_LIMIT: f32 = 60.0;
const GROUND_STIFFNESS: f32 = 700.0;
const GROUND_DAMPING: f32 = 9.0;
const GRIP: f32 = 34.0;
const DRIVE: f32 = 0.24;
const CORNERING: f32 = 0.5;
const RETRACT: f32 = 0.6;
const CATCH: f32 = 0.07;
const SWEEP: f32 = 1.05;
const SHIFT_SECONDS: f32 = 0.35;
const GATHERED: f32 = 0.05;
const SHORTEST_HOP: f32 = 0.36;

#[derive(Clone, Copy, Debug, Default)]
pub struct Command {
    pub forward: f32,
    pub turn: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Conditions {
    pub friction: f32,
    pub mass: f32,
}

impl Default for Conditions {
    fn default() -> Self {
        Conditions { friction: 1.0, mass: 1.0 }
    }
}

#[derive(Clone, Debug)]
pub struct Body {
    pub hips: [Vec3; 4],
    pub feet: [Vec3; 4],
    pub reach: [f32; 4],
    pub centre: Vec3,
    pub leg_mass: f32,
    pub stand: f32,
    pub inertia: Vec3,
    pub biped: bool,
    pub gait: GaitStyle,
    pub sole: f32,
    pub hip: f32,
}

impl Body {
    pub fn new(b: &Blueprint) -> Body {
        let centre = b.mass.centre;
        Body {
            hips: std::array::from_fn(|leg| b.root(leg) - centre),
            feet: std::array::from_fn(|leg| b.foot(leg) - centre - Vec3::X * b.limb(leg).heel()),
            reach: std::array::from_fn(|leg| b.limb(leg).long() * 0.985),
            centre,
            leg_mass: b.mass.leg,
            stand: centre.z,
            inertia: b.mass.inertia.max(Vec3::splat(0.022)),
            biped: b.biped(),
            gait: b.gait,
            sole: if b.biped() { 0.09 } else { 0.07 },
            hip: if b.biped() { b.root(2).z } else { (b.root(0).z + b.root(2).z) * 0.5 },
        }
    }

    pub fn shifts_at(&self, gear: usize) -> f32 {
        (self.gait.strides[gear].froude * GRAVITY * self.hip).sqrt()
    }

    pub fn gear(&self, now: usize, speed: f32) -> usize {
        let last = self.gait.strides.len() - 1;
        if now < last && speed > self.shifts_at(now + 1) * 1.06 {
            now + 1
        } else if now > 0 && speed < self.shifts_at(now) * 0.88 {
            now - 1
        } else {
            now
        }
    }

    pub fn rhythm(&self, command: &Command, gear: f32) -> Rhythm {
        let g = &self.gait;
        let speed = command.forward.abs();
        let last = g.strides.len() - 1;
        let low = (gear.max(0.0) as usize).min(last);
        let high = (low + 1).min(last);
        let (a, b) = (g.strides[low], g.strides[high]);
        let w = smooth(gear - low as f32);
        let mix = |a: f32, b: f32| a + (b - a) * w;
        let hz = |gear: usize| {
            let from = self.shifts_at(gear);
            let to = if gear < last { self.shifts_at(gear + 1) } else { g.max_speed.max(from + 0.1) };
            let [slow, fast] = g.strides[gear].tempo;
            let along = ((speed - from) / (to - from)).clamp(0.0, 1.0);
            (slow + (fast - slow) * along) * g.brisk * (GRAVITY / self.hip).sqrt()
        };
        let hz = mix(hz(low), hz(high));
        let longest = SWEEP * self.hip * hz / speed.max(0.01);
        let gather = b.gather - a.gather;
        Rhythm {
            pace: (speed / g.max_speed).min(1.0),
            moving: (speed / 0.5 + command.turn.abs() / 1.2).min(1.0),
            hz,
            stance: [0, 1].map(|end| mix(a.stance[end], b.stance[end]).min(longest).max(0.20)),
            lands: std::array::from_fn(|leg| a.lands[leg] + wrap(b.lands[leg] - a.lands[leg]) * w),
            lift: mix(a.lift, b.lift) * g.lift,
            bounce: mix(a.bounce, b.bounce),
            rock: mix(a.rock, b.rock),
            arch: mix(a.arch, b.arch) * g.supple,
            gather: if a.arch == 0.0 { b.gather } else { a.gather + wrap(gather) * w },
        }
    }

    pub fn duty(&self, leg: usize, rhythm: &Rhythm) -> f32 {
        rhythm.stance[usize::from(leg >= 2)]
    }

    pub fn carry(&self, rhythm: &Rhythm) -> f32 {
        let legs = self.legs().len() as f32;
        let down: f32 = self.legs().map(|leg| self.duty(leg, rhythm)).sum();
        GRAVITY / LEG_STIFFNESS * (1.0 / down - 1.0 / legs) * rhythm.moving
    }

    pub fn beat(&self, leg: usize, phase: f32, rhythm: &Rhythm) -> f32 {
        (phase - rhythm.lands[leg]).rem_euclid(1.0)
    }

    fn hops(&self) -> bool {
        self.gait.strides[0].rest > 0.0
    }

    pub fn legs(&self) -> std::ops::Range<usize> {
        if self.biped { 2..4 } else { 0..4 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rhythm {
    pub pace: f32,
    pub moving: f32,
    pub hz: f32,
    pub stance: [f32; 2],
    pub lands: [f32; 4],
    pub lift: f32,
    pub bounce: f32,
    pub rock: f32,
    pub arch: f32,
    pub gather: f32,
}

impl Rhythm {
    pub fn nose(&self, phase: f32) -> f32 {
        let push_off = self.gather + self.stance[1] * 0.9;
        self.rock * self.moving * ((phase - push_off) * TAU).cos()
    }
}

#[derive(Clone, Debug)]
pub struct Sim {
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
    pub spin: Vec3,
    pub feet: [Vec3; 4],
    pub feet_velocity: [Vec3; 4],
    pub contact: [f32; 4],
    pub phase: f32,
    pub action: [f32; ACT],
    pub command: Command,
    pub drive: Command,
    pub gear: f32,
    shifting: usize,
    pub rest: f32,
    zeal: f32,
    pub conditions: Conditions,
    pub effort: f32,
    pub slip: f32,
    pub spine: Vec2,
    spine_speed: Vec2,
}

impl Sim {
    pub fn new(body: &Body, at: Vec3, heading: f32) -> Sim {
        let rotation = Quat::from_rotation_z(heading);
        let position = vec3(at.x, at.y, body.stand);
        Sim {
            position,
            rotation,
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
            feet: std::array::from_fn(|i| position + rotation * body.feet[i]),
            feet_velocity: [Vec3::ZERO; 4],
            contact: [0.0; 4],
            phase: if body.hops() { GATHERED } else { 0.0 },
            action: [0.0; ACT],
            command: Command::default(),
            drive: Command::default(),
            gear: 0.0,
            shifting: 0,
            rest: 0.0,
            zeal: 1.0,
            conditions: Conditions::default(),
            effort: 0.0,
            slip: 0.0,
            spine: Vec2::ZERO,
            spine_speed: Vec2::ZERO,
        }
    }

    pub fn heading(&self) -> f32 {
        let f = self.rotation * Vec3::X;
        f.y.atan2(f.x)
    }

    pub fn upright(&self) -> f32 {
        (self.rotation * Vec3::Z).z
    }

    pub fn fallen(&self, body: &Body) -> bool {
        self.upright() < 0.55
            || self.position.z < body.stand * 0.45
            || self.position.z > body.stand + 1.2
            || !self.position.is_finite()
            || !self.rotation.is_finite()
    }

    pub fn observe(&self, body: &Body) -> [f32; OBS] {
        let inv = self.rotation.inverse();
        let up = inv * Vec3::Z;
        let v = inv * self.velocity;
        let w = inv * self.spin;
        let (s, c) = (self.phase * TAU).sin_cos();
        let mut o = [0.0; OBS];
        o[..3].copy_from_slice(&[up.x * 2.0, up.y * 2.0, 1.0 - up.z]);
        o[3..6].copy_from_slice(&(v * 0.4).to_array());
        o[6..9].copy_from_slice(&(w * 0.2).to_array());
        o[9] = (self.position.z - body.stand) * 6.0;
        o[10] = self.drive.forward / body.gait.max_speed;
        o[11] = self.drive.turn / body.gait.max_turn;
        o[12] = s;
        o[13] = c;
        for leg in body.legs() {
            let f = inv * (self.feet[leg] - self.position) - body.feet[leg];
            o[14 + leg * 3..17 + leg * 3].copy_from_slice(&(f * 5.0).to_array());
            o[26 + leg] = self.contact[leg];
        }
        o[30] = self.spine.x * 4.0;
        o[31] = self.gear * 0.5;
        o
    }

    pub fn step(&mut self, body: &Body, policy: &Policy) {
        let raw = policy.act(&self.observe(body));
        for (a, r) in self.action.iter_mut().zip(raw) {
            *a += (r - *a) * 0.4;
        }
        self.shift(body);
        self.pause(body);
        let rhythm = self.rhythm(body);
        let moving = rhythm.moving;
        let hz = rhythm.hz * (1.0 + 0.1 * self.action[0]);
        if self.rest <= 0.0 {
            self.phase = (self.phase + hz / POLICY_HZ * moving).fract();
        }
        let lift = rhythm.lift * (1.0 + 0.5 * self.action[1]) * moving;
        let arch = rhythm.arch * ((self.phase - rhythm.gather) * TAU).cos() * (0.5 + 0.5 * rhythm.pace);
        let wriggle = body.gait.wriggle * (self.phase * TAU).cos() * (0.35 + 0.65 * rhythm.pace);
        self.flex(vec2(arch, wriggle) * moving);

        let spring = DRIVE * rhythm.bounce * moving * (0.45 + 0.55 * rhythm.pace);

        let carry = body.carry(&rhythm);
        let sway = body.gait.sway * (self.phase * TAU).sin() * moving;
        let ahead = Quat::from_rotation_z(self.heading());
        let poise = (ahead * vec3(-rhythm.nose(self.phase), sway, 1.0)).normalize();
        let drift = ahead.inverse() * self.velocity - Vec3::X * self.drive.forward;
        let catch = (drift.with_z(0.0) * CATCH).clamp_length_max(0.12);
        let asked = self.drive.forward;
        let short = if asked > 0.5 { (-drift.x / asked).clamp(-0.5, 0.5) } else { (1.0 - self.zeal) * 0.5 };
        self.zeal = (self.zeal + short * 0.04).clamp(0.9, 1.5);
        let mut target = [Vec3::ZERO; 4];
        for leg in body.legs() {
            let learned = if leg == 0 { 0.0 } else { self.action[1 + leg] * 0.04 };
            let phase = (body.beat(leg, self.phase, &rhythm) + learned).rem_euclid(1.0);
            let foot = body.feet[leg];
            let duty = body.duty(leg, &rhythm);
            let push = spring * if leg < 2 { 0.35 } else { 1.0 };
            let turning = vec3(-self.drive.turn * foot.y, self.drive.turn * foot.x, 0.0);
            let sweep = (Vec3::X * asked * self.zeal + turning) * (duty / hz);
            let sweep = sweep.clamp_length_max(0.42);
            let (along, up) = if phase < duty {
                let t = phase / duty;
                (0.5 - t, -push * (t * t * PI).sin() - carry * (t * PI).sin().sqrt())
            } else {
                let t = (phase - duty) / (1.0 - duty);
                (reach_out(t, duty), (t.powf(0.62) * PI).sin() * lift)
            };
            let bent = if leg < 2 { -0.10 } else { 0.16 } * self.spine.x;
            let r = &self.action[5 + leg * 3..8 + leg * 3];
            let swing = if phase < duty { 1.0 - phase / duty } else { smooth((phase - duty) / (1.0 - duty)) };
            let goal = foot
                + sweep * along
                + catch * swing
                + vec3(r[0] * 0.10 + bent, r[1] * 0.07, r[2] * 0.08 + up);
            let hip = body.hips[leg];
            target[leg] = hip + (goal - hip).clamp_length_max(body.reach[leg]);
        }
        self.effort = 0.0;
        self.slip = 0.0;
        for _ in 0..SUBSTEPS {
            self.substep(body, &target, poise);
        }
        self.effort /= SUBSTEPS as f32;
        self.slip /= SUBSTEPS as f32;
    }

    pub fn steer(&mut self, body: &Body, goal: Command) {
        let most = body.gait.thrust / POLICY_HZ;
        let gap = goal.forward - self.command.forward;
        self.command.forward += gap.clamp(-most * 1.4, most);
        let tightest = CORNERING * GRAVITY / self.command.forward.abs().max(0.1);
        self.command.turn += (goal.turn.clamp(-tightest, tightest) - self.command.turn) * 0.15;
    }

    pub fn rhythm(&self, body: &Body) -> Rhythm {
        body.rhythm(&self.drive, self.gear)
    }

    fn shift(&mut self, body: &Body) {
        self.shifting = body.gear(self.shifting, self.drive.forward.abs());
        let most = 1.0 / (SHIFT_SECONDS * POLICY_HZ);
        self.gear += (self.shifting as f32 - self.gear).clamp(-most, most);
    }

    fn pause(&mut self, body: &Body) {
        if !body.hops() {
            self.drive = self.command;
            return;
        }
        let wanted = self.command.forward.abs();
        let turning = self.command.turn.abs() > 0.3;
        let hop = if wanted > 0.12 { wanted.max(SHORTEST_HOP * body.gait.max_speed) } else { 0.0 };
        self.rest = (self.rest - 1.0 / POLICY_HZ).max(0.0);
        let before = self.phase;
        let step = self.rhythm(body).hz / POLICY_HZ;
        let landed = before < GATHERED && before + step >= GATHERED;
        if self.rest <= 0.0 && landed && self.drive.forward + self.drive.turn.abs() > 0.1 {
            let longest = body.gait.strides[0].rest;
            let share = if hop > 0.0 { hop / wanted - 1.0 } else { 0.4 };
            self.rest = (share / self.rhythm(body).hz).min(longest);
            self.phase = GATHERED;
        }
        let going = self.rest <= 0.0 && (hop > 0.0 || turning);
        let goal = if going { hop * self.command.forward.signum() } else { 0.0 };
        let most = body.gait.thrust * 1.5 / POLICY_HZ;
        self.drive.forward += (goal - self.drive.forward).clamp(-most * 1.4, most);
        let turn = if going { self.command.turn } else { 0.0 };
        self.drive.turn += (turn - self.drive.turn) * 0.3;
    }

    fn flex(&mut self, to: Vec2) {
        const STIFF: f32 = 34.0;
        let pull = (to - self.spine) * STIFF * STIFF - self.spine_speed * 1.1 * STIFF;
        self.spine_speed += pull / POLICY_HZ;
        self.spine += self.spine_speed / POLICY_HZ;
    }

    fn substep(&mut self, body: &Body, target: &[Vec3; 4], poise: Vec3) {
        let mass = self.conditions.mass;
        let mut force = Vec3::NEG_Z * GRAVITY * mass;
        let mut torque = Vec3::ZERO;
        for leg in body.legs() {
            let goal = self.position + self.rotation * target[leg];
            let arm = goal - self.position;
            let goal_velocity = self.velocity + self.spin.cross(arm);
            let push = ((goal - self.feet[leg]) * LEG_STIFFNESS
                + (goal_velocity - self.feet_velocity[leg]) * LEG_DAMPING)
                .clamp_length_max(LEG_LIMIT);
            self.effort += push.length_squared();
            force -= push;
            torque -= (self.feet[leg] - self.position).cross(push);

            let depth = -self.feet[leg].z;
            let mut foot_force = push - Vec3::Z * GRAVITY * body.leg_mass;
            let mut load = 0.0;
            if depth > 0.0 {
                let v = self.feet_velocity[leg];
                load = (depth * GROUND_STIFFNESS - v.z * GROUND_DAMPING).max(0.0);
                let drag = (-v.with_z(0.0) * GRIP.min(body.leg_mass / DT * 0.7))
                    .clamp_length_max(load * self.conditions.friction);
                foot_force += drag + Vec3::Z * load;
                self.slip += v.truncate().length();
            }
            self.contact[leg] = if load > 0.5 { 1.0 } else { 0.0 };
            if load > 0.0 {
                let up = self.rotation * Vec3::Z;
                let correct = up.cross(poise) * 14.0 - self.spin.with_z(0.0) * 1.2;
                torque += correct.clamp_length_max(load * body.sole);
            }
            self.feet_velocity[leg] += foot_force / body.leg_mass * DT;
        }
        self.velocity += force / mass * DT;
        let r = Mat3::from_quat(self.rotation);
        let local = r.transpose() * torque;
        self.spin += r * (local / (body.inertia * mass)) * DT;
        self.spin *= 1.0 - 0.4 * DT;
        self.position += self.velocity * DT;
        self.rotation = (Quat::from_scaled_axis(self.spin * DT) * self.rotation).normalize();
        for leg in body.legs() {
            self.feet[leg] += self.feet_velocity[leg] * DT;
        }
    }
}

fn reach_out(t: f32, duty: f32) -> f32 {
    let back = RETRACT * (1.0 - duty) / duty;
    let (t2, t3) = (t * t, t * t * t);
    (3.0 * t2 - 2.0 * t3) - 0.5 - back * (2.0 * t3 - 3.0 * t2 + t)
}

pub(crate) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn wrap(x: f32) -> f32 {
    x - x.round()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;

    #[test]
    fn untrained_quadrupeds_can_at_least_stand_still() {
        for s in Species::ALL {
            let body = Body::new(&s.blueprint());
            let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
            for _ in 0..180 {
                sim.step(&body, &Policy::zero());
            }
            assert!(!sim.fallen(&body), "{} fell over", s.id());
            assert!(sim.velocity.length() < 0.1);
        }
    }

    #[test]
    fn heading_is_the_yaw_it_was_created_with() {
        let body = Body::new(&Species::Cat.blueprint());
        assert!((Sim::new(&body, Vec3::ZERO, 1.2).heading() - 1.2).abs() < 1e-4);
    }
}
