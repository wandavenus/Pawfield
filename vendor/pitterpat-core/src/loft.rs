use crate::rig::Pose;
use glam::{Quat, Vec3};

const FALL: f32 = 18.0;
const SPRINGY: f32 = 420.0;
const STEPS: usize = 4;
const WHIRLS: f32 = 17.0;

#[derive(Clone, Copy, Debug)]
pub struct Loft {
    pub turn: Quat,
    pub shift: Vec3,
    pub nod: f32,
}

impl Loft {
    pub const GROUNDED: Loft = Loft { turn: Quat::IDENTITY, shift: Vec3::ZERO, nod: 1.0 };

    pub fn is_grounded(&self) -> bool {
        self.shift.length() < 1e-3 && self.turn.w.abs() > 0.999_999
    }

    pub fn settle(&mut self, rate: f32, dt: f32) {
        let keep = (-dt * rate).exp();
        self.turn = upright(self.turn).slerp(Quat::IDENTITY, 1.0 - keep).normalize();
        self.shift *= keep;
        if self.is_grounded() {
            *self = Loft::GROUNDED;
        }
    }

    pub fn lerp(&self, to: &Loft, t: f32) -> Loft {
        Loft {
            turn: self.turn.slerp(to.turn, t),
            shift: self.shift.lerp(to.shift, t),
            nod: self.nod + (to.nod - self.nod) * t,
        }
    }

    pub fn raise(&self, pose: &mut Pose) {
        let from = pose.position;
        pose.position += self.shift;
        pose.rotation = self.turn * pose.rotation;
        let nod = if self.nod >= 1.0 { self.turn } else { Quat::IDENTITY.slerp(self.turn, self.nod) };
        pose.head = nod * pose.head;
        pose.feet = pose.feet.map(|f| pose.position + self.turn * (f - from));
    }
}

fn upright(q: Quat) -> Quat {
    if q.w < 0.0 { -q } else { q }
}

#[derive(Clone, Copy, Debug)]
pub struct Bob {
    pub at: Vec3,
    pub speed: Vec3,
}

impl Bob {
    pub fn hanging(long: f32) -> Bob {
        Bob { at: Vec3::NEG_Z * long, speed: Vec3::ZERO }
    }

    pub fn swing(&mut self, long: f32, highest: f32, jerked: Vec3, dt: f32) {
        self.speed = (self.speed - jerked.clamp_length_max(2.4)).clamp_length_max(long * WHIRLS);
        let h = dt / STEPS as f32;
        for _ in 0..STEPS {
            let far = self.at.length().max(1e-3);
            let out = self.at / far;
            let along = out * self.speed.dot(out);
            let pull = -out * (far - long) * SPRINGY - along * 9.0 - (self.speed - along) * 1.7;
            self.speed += (Vec3::NEG_Z * FALL + pull) * h;
            self.at += self.speed * h;
        }
        let far = self.at.length().clamp(long * 0.75, long * 1.4);
        let mut out = self.at.normalize_or(Vec3::NEG_Z);
        if out.z > highest {
            let flat = out.with_z(0.0).normalize_or(Vec3::X) * (1.0f32 - highest * highest).sqrt();
            out = flat + Vec3::Z * highest;
            self.speed *= 0.5;
        }
        self.at = out * far;
    }

    pub fn taut(&self, long: f32) -> f32 {
        (self.at.length() / long - 1.0).clamp(-0.25, 0.28)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn a_jerk_makes_it_swing_back_and_forth_and_then_hang_still() {
        let mut bob = Bob::hanging(0.3);
        let mut sides = Vec::new();
        for i in 0..600 {
            bob.swing(0.3, -0.7, if i == 0 { Vec3::X * 2.0 } else { Vec3::ZERO }, DT);
            sides.push(bob.at.x);
        }
        let crossings = sides[..240].windows(2).filter(|w| w[0].signum() != w[1].signum()).count();
        assert!(crossings >= 4, "it swung only {crossings} times");
        assert!(sides[..60].iter().any(|x| x.abs() > 0.1));
        assert!(bob.at.x.abs() < 0.01 && bob.at.z < -0.3, "{}", bob.at);
    }

    #[test]
    fn the_wildest_shaking_keeps_it_below_the_cursor() {
        let mut bob = Bob::hanging(0.2);
        for i in 0..600 {
            let side = if i / 4 % 2 == 0 { 40.0 } else { -40.0 };
            bob.swing(0.2, -0.7, Vec3::new(side, 3.0, side), DT);
            assert!(bob.at.is_finite() && bob.at.z < 0.0 && bob.at.length() < 0.36);
        }
    }

    #[test]
    fn a_loft_settles_to_nothing() {
        let mut loft = Loft { turn: Quat::from_rotation_y(3.0), shift: Vec3::ONE, nod: 0.5 };
        for _ in 0..120 {
            loft.settle(10.0, DT);
        }
        assert!(loft.is_grounded() && loft.nod == 1.0);
    }
}
