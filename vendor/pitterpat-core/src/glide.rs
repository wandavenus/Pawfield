use crate::flesh::Spring;
use glam::Vec2;
use std::f32::consts::{PI, TAU};

const SINKS: f32 = 0.42;
const CLIMBS: f32 = 1.5;
const FLARE: f32 = 1.5;
const GRAVITY: f32 = 9.0;
const STEEPEST: f32 = 0.75;
const COAST: f32 = 0.62;
const HARD: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medium {
    Air,
    Belly,
}

#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub medium: Medium,
    pub speed: f32,
    pub push: f32,
    pub turn: f32,
    pub height: f32,
    pub beat: f32,
    pub prone: f32,
    pub from: f32,
    pub stop: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Wish {
    pub gap: Vec2,
    pub zest: f32,
    pub tied: Option<Vec2>,
    pub stay: bool,
}

#[derive(Clone, Copy)]
pub struct Glider {
    pub up: bool,
    pub velocity: Vec2,
    pub heading: f32,
    pub height: f32,
    pub climb: f32,
    pub bank: Spring,
    pub nose: Spring,
    pub effort: f32,
    pub phase: f32,
    pub aloft: f32,
    working: bool,
    age: f32,
}

impl Glider {
    pub const DOWN: Glider = Glider {
        up: false,
        velocity: Vec2::ZERO,
        heading: 0.0,
        height: 0.0,
        climb: 0.0,
        bank: Spring { at: 0.0, speed: 0.0 },
        nose: Spring { at: 0.0, speed: 0.0 },
        effort: 0.0,
        phase: 0.0,
        aloft: 0.0,
        working: true,
        age: 0.0,
    };

    pub fn set_off(&mut self, velocity: Vec2, heading: f32) {
        if !self.up {
            *self = Glider {
                up: true,
                velocity,
                heading,
                height: self.height,
                aloft: self.aloft,
                ..Glider::DOWN
            };
        }
    }

    pub fn give_up(&mut self) {
        self.up = false;
        self.velocity = Vec2::ZERO;
        self.climb = 0.0;
    }

    pub fn stroke(&self) -> f32 {
        let t = self.phase.fract();
        let down = 0.42;
        if t < down { (PI * t / down).cos() } else { -(PI * (t - down) / (1.0 - down)).cos() }
    }

    pub fn is_rising_wing(&self) -> bool {
        self.phase.fract() >= 0.42
    }

    pub fn tick(&mut self, g: &Glide, wish: Wish, dt: f32) {
        let to = if self.up { 1.0 } else { 0.0 };
        let rate = if self.up { 9.0 } else { 7.0 };
        self.aloft += (to - self.aloft) * (1.0 - (-dt * rate).exp());
        if self.aloft < 0.004 && !self.up {
            *self = Glider::DOWN;
            return;
        }
        if !self.up {
            self.height *= (-dt * 14.0).exp();
            self.bank.pull(0.0, 12.0, 0.8, dt);
            self.nose.pull(0.0, 12.0, 0.8, dt);
            self.effort *= (-dt * 8.0).exp();
            self.phase = (self.phase + g.beat * dt) % 64.0;
            return;
        }
        self.age += dt;
        let left = if wish.tied.is_some() { f32::MAX } else { (wish.gap.length() - g.stop).max(0.0) };
        let was = self.velocity;
        self.steer(g, &wish, left, dt);
        self.turn_to(g, was, dt);
        match g.medium {
            Medium::Air => self.fly(g, &wish, left, was, dt),
            Medium::Belly => self.slide(g, left, was, dt),
        }
        self.phase = (self.phase + g.beat * (0.55 + 0.45 * self.effort) * dt) % 64.0;
    }

    fn steer(&mut self, g: &Glide, wish: &Wish, left: f32, dt: f32) {
        if let Some(tied) = wish.tied {
            self.velocity = tied;
            return;
        }
        let zest = wish.zest.max(0.3);
        let way = wish.gap.normalize_or(Vec2::from_angle(self.heading));
        let pace = match g.medium {
            Medium::Air => 1.0,
            Medium::Belly if self.working => 1.12,
            Medium::Belly => COAST,
        };
        let brakes = (2.0 * g.push * 0.62 * zest * left).sqrt();
        let wanted = if wish.stay { Vec2::ZERO } else { way * (g.speed * zest * pace).min(brakes) };
        let slowing = wanted.length() < self.velocity.length() - 0.05;
        let grip = match g.medium {
            Medium::Belly if slowing && left > 1.0 => g.push * 0.16,
            _ => g.push,
        };
        self.velocity += (wanted - self.velocity).clamp_length_max(grip * zest * zest.max(1.0) * dt);
    }

    fn turn_to(&mut self, g: &Glide, was: Vec2, dt: f32) {
        let speed = self.velocity.length();
        let mut spin = 0.0;
        if speed > 0.25 {
            let off = wrap(self.velocity.to_angle() - self.heading);
            spin = (off * 9.0).clamp(-g.turn, g.turn);
            self.heading = wrap(self.heading + spin * dt);
        }
        let along = Vec2::from_angle(self.heading);
        let sideways = along.perp_dot((self.velocity - was) / dt);
        let pulled = sideways * 0.5 + spin * speed * 0.35;
        self.bank.pull((pulled / GRAVITY).atan().clamp(-STEEPEST, STEEPEST), 11.0, 0.75, dt);
    }

    fn fly(&mut self, g: &Glide, wish: &Wish, left: f32, was: Vec2, dt: f32) {
        let near = (left / FLARE).clamp(0.0, 1.0);
        let crowded = (self.velocity.length() / (g.speed * 0.3)).clamp(0.0, 1.0);
        let goal = if wish.stay {
            0.0
        } else if wish.tied.is_some() {
            g.height * (0.45 + 0.55 * crowded)
        } else {
            g.height * near * (2.0 - near)
        };
        let landing = near < 0.999 || wish.stay;
        if self.height < goal - 0.05 * g.height || self.age < 0.5 {
            self.working = true;
        } else if self.height > goal + 0.07 * g.height {
            self.working = false;
        }
        let climb = if landing {
            ((goal - self.height) * 6.0).clamp(-CLIMBS, CLIMBS)
        } else if self.working {
            ((goal + 0.12 * g.height - self.height) * 7.0).clamp(0.2, CLIMBS)
        } else {
            -SINKS * g.height
        };
        self.climb += (climb - self.climb) * (1.0 - (-dt * 9.0).exp());
        self.height = (self.height + self.climb * dt).max(0.0);

        let gained = ((self.velocity.length() - was.length()) / dt).clamp(-HARD, HARD);
        let slow = 1.0 - (self.velocity.length() / (g.speed * 0.7)).clamp(0.0, 1.0);
        let works = self.climb.max(0.0) * 0.55 + gained.max(0.0) * 0.05 + slow * 0.8;
        let wanted = if self.working || landing { (0.35 + works).min(1.0) } else { 0.0 };
        self.effort += (wanted - self.effort) * (1.0 - (-dt * 10.0).exp());
        let flare = if landing { 0.75 * (1.0 - near) } else { 0.0 };
        self.nose.pull(self.climb * 0.16 + flare - gained * 0.012, 10.0, 0.8, dt);
        if landing && self.height < 0.012 && self.age > 0.3 && wish.tied.is_none() {
            self.give_up();
        }
    }

    fn slide(&mut self, g: &Glide, left: f32, was: Vec2, dt: f32) {
        let speed = self.velocity.length();
        if speed > g.speed * 1.02 {
            self.working = false;
        } else if speed < g.speed * 0.72 {
            self.working = true;
        }
        let dive = 0.34;
        self.height = if self.age < dive { g.height * (PI * self.age / dive).sin() } else { 0.0 };
        self.climb = 0.0;
        let wanted = if self.working && left > 0.6 { 1.0 } else { 0.0 };
        self.effort += (wanted - self.effort) * (1.0 - (-dt * 8.0).exp());
        let gained = ((speed - was.length()) / dt).clamp(-HARD, HARD);
        self.nose.pull((gained * 0.02).clamp(-0.2, 0.2), 10.0, 0.7, dt);
        if left <= 0.02 || (left < 0.5 && speed < 0.35) {
            self.give_up();
        }
    }
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    const DT: f32 = 1.0 / 60.0;
    const AIR: Glide = Glide {
        medium: Medium::Air,
        speed: 4.6,
        push: 11.0,
        turn: 6.0,
        height: 0.6,
        beat: 6.0,
        prone: 0.5,
        from: 2.0,
        stop: 1.2,
    };
    const ICE: Glide = Glide { medium: Medium::Belly, height: 0.16, beat: 2.0, ..AIR };

    fn travel(g: &Glide, to: Vec2) -> (Vec2, Vec<Glider>) {
        let mut glider = Glider::DOWN;
        glider.set_off(Vec2::ZERO, 0.0);
        let mut at = Vec2::ZERO;
        let mut seen = Vec::new();
        while glider.up && seen.len() < 1200 {
            glider.tick(g, Wish { gap: to - at, zest: 1.0, tied: None, stay: false }, DT);
            at += glider.velocity * DT;
            seen.push(glider);
        }
        (at, seen)
    }

    #[test]
    fn it_sets_off_arrives_and_comes_down_softly() {
        for g in [AIR, ICE] {
            for to in [vec2(6.0, 0.0), vec2(-5.0, 3.0), vec2(0.0, 12.0)] {
                let (at, seen) = travel(&g, to);
                assert!(seen.len() < 600, "{:?} never lands on the way to {to}", g.medium);
                assert!(
                    (at.distance(to) - g.stop).abs() < 0.5,
                    "{:?} lands {} away",
                    g.medium,
                    at.distance(to)
                );
                let last = seen[seen.len() - 2];
                assert!(last.climb > -1.0 && last.velocity.length() < 1.6, "{:?} lands hard", g.medium);
            }
        }
    }

    #[test]
    fn birds_flap_to_climb_and_glide_in_between() {
        let (_, seen) = travel(&AIR, vec2(24.0, 0.0));
        let cruise = &seen[60..seen.len() - 60];
        assert!(cruise.iter().any(|s| s.effort < 0.08), "it never glides");
        assert!(cruise.iter().any(|s| s.effort > 0.35), "it never flaps");
        assert!(cruise.iter().all(|s| (0.35..0.85).contains(&s.height)));
        assert!(seen[..20].iter().any(|s| s.effort > 0.8), "it takes off without trying");
    }

    #[test]
    fn it_banks_into_the_turn() {
        let mut glider = Glider::DOWN;
        glider.set_off(Vec2::ZERO, 0.0);
        let wish = |gap| Wish { gap, zest: 1.0, tied: None, stay: false };
        for _ in 0..60 {
            glider.tick(&AIR, wish(Vec2::X * 9.0), DT);
        }
        assert!(glider.bank.at.abs() < 0.05);
        let mut most = 0.0f32;
        for _ in 0..40 {
            glider.tick(&AIR, wish(Vec2::Y * 9.0), DT);
            most = most.max(glider.bank.at);
        }
        assert!((0.25..=0.95).contains(&most), "it banks by {most}");
    }

    #[test]
    fn a_leash_yanked_about_never_flips_it() {
        for g in [AIR, ICE] {
            let mut glider = Glider::DOWN;
            glider.set_off(Vec2::ZERO, 0.0);
            for i in 0..600 {
                let tied = Vec2::from_angle(i as f32 * 0.7) * if i % 9 == 0 { 2000.0 } else { 3.0 };
                glider.tick(&g, Wish { gap: Vec2::ZERO, zest: 1.0, tied: Some(tied), stay: false }, DT);
                assert!(glider.nose.at.abs() < 1.1 && glider.bank.at.abs() < 1.2, "{:?}", g.medium);
            }
        }
    }

    #[test]
    fn every_step_is_smooth() {
        for g in [AIR, ICE] {
            let (_, seen) = travel(&g, vec2(-7.0, 6.0));
            for w in seen.windows(2) {
                assert!((w[1].height - w[0].height).abs() < 0.035);
                assert!((w[1].bank.at - w[0].bank.at).abs() < 0.12);
                assert!(wrap(w[1].heading - w[0].heading).abs() < 0.12);
            }
        }
    }
}
