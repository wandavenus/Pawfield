use crate::flesh::Spring;
use glam::{Vec2, vec2};

const BESIDE: f32 = 0.66;
const CROSSES: f32 = 0.5;
const REELS_IN: f32 = 16.0;
const FORGETS: f32 = 0.35;

#[derive(Clone, Copy)]
pub struct Leash {
    pub taut: bool,
    from: Vec2,
    to: Vec2,
    side: Spring,
    drift: f32,
    target: Vec2,
    pub velocity: Vec2,
    pub roam: f32,
    lead: Vec2,
}

impl Leash {
    pub fn new() -> Leash {
        Leash {
            taut: false,
            from: Vec2::ZERO,
            to: Vec2::ZERO,
            side: Spring::resting(1.0),
            drift: 0.0,
            target: Vec2::ZERO,
            velocity: Vec2::ZERO,
            roam: 0.0,
            lead: Vec2::ZERO,
        }
    }

    pub fn beside(&mut self, moved: Vec2, dt: f32) -> Vec2 {
        self.drift = self.drift * (-dt / 0.4).exp() + moved.x;
        self.drift = self.drift.clamp(-CROSSES * 2.0, CROSSES * 2.0);
        let goal = if self.drift > CROSSES {
            -1.0
        } else if self.drift < -CROSSES {
            1.0
        } else {
            self.side.at.signum()
        };
        self.side.pull(goal, 15.0, 1.0, dt);
        let side = self.side.at.clamp(-1.0, 1.0);
        vec2(side * BESIDE, 0.06 + 0.45 * (1.0 - side * side))
    }

    pub fn take(&mut self, anchor: Vec2, pointer: Vec2) {
        self.taut = true;
        self.to = anchor + self.lead - pointer;
        self.from = self.to;
        self.target = anchor;
        self.velocity = Vec2::ZERO;
        self.roam = 0.0;
        self.side = Spring::resting(if self.to.x < 0.0 { -1.0 } else { 1.0 });
    }

    pub fn target(&self) -> Vec2 {
        self.target
    }

    pub fn offset(&self) -> Vec2 {
        self.to
    }

    pub fn reel(&mut self, pointer: Vec2, offset: Vec2, dt: f32) {
        self.pull(pointer, self.to.lerp(offset, 1.0 - (-dt * REELS_IN).exp()), dt);
    }

    pub fn pull(&mut self, pointer: Vec2, offset: Vec2, dt: f32) {
        self.from = self.to;
        self.to = offset;
        let target = pointer + self.to;
        let speed = (target - self.target) / dt;
        self.velocity += (speed - self.velocity) * (1.0 - (-dt / 0.045).exp());
        self.roam = self.roam * (-dt / FORGETS).exp() + speed.length() * dt;
        self.target = target;
    }

    pub fn release(&mut self) {
        self.taut = false;
        self.velocity = Vec2::ZERO;
        self.roam = 0.0;
    }

    pub fn shift(&mut self, by: Vec2) {
        self.target -= by;
    }

    pub fn shown(&mut self, pointer: Option<Vec2>, walked: Vec2, part: f32, dt: f32) -> Vec2 {
        match pointer {
            Some(p) if self.taut => self.lead = p + self.from.lerp(self.to, part) - walked,
            _ => self.lead *= (-dt * 20.0).exp(),
        }
        walked + self.lead
    }
}
