use crate::anatomy::{Blueprint, HEAD, JAW, PELVIS, side};
use crate::moves::{Tap, WINDUP};
use crate::rig::Pose;
use crate::sdf::Shape;
use glam::{Quat, Vec2, Vec3, vec2, vec3};

const POUNCE: f32 = 1.3;
const LUNGE: f32 = 0.5;
const SLACK: f32 = 0.12;
const LEAN: f32 = 0.38;
const BOW: f32 = 1.2;
const HIDDEN_BEHIND: f32 = 0.45;
const MUZZLE: usize = 2;

#[derive(Clone, Copy, Debug, Default)]
struct Reach {
    spot: Vec2,
    out: f32,
}

impl Reach {
    fn ease(&self) -> f32 {
        self.out * self.out * (3.0 - 2.0 * self.out)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub facing: f32,
    pub hop: Vec2,
    pub paw: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Swat {
    pub kind: Tap,
    pub paw: usize,
    pub spot: Vec2,
    pub next: Option<Vec2>,
    pub prep: f32,
    hop: Vec2,
    struck: bool,
    reaches: [Reach; 3],
}

pub fn muzzle(b: &Blueprint) -> Vec3 {
    let tips = b.parts.iter().filter(|p| p.bone == HEAD || p.bone == JAW).map(|p| match p.shape {
        Shape::Cone { a, b, ra, rb, .. } => {
            if a.x + ra > b.x + rb {
                a + Vec3::X * ra
            } else {
                b + Vec3::X * rb
            }
        }
        Shape::Ball { c, r, .. } => c + Vec3::X * r.x,
        Shape::Ring { c, .. } => c,
    });
    tips.fold(b.head_centre, |best, p| if p.x > best.x { p } else { best }).with_y(0.0)
}

pub fn stance(b: &Blueprint, kind: Tap) -> f32 {
    match kind {
        Tap::Bat | Tap::Drum => b.root(0).x - b.mass.centre.x + b.limb(0).long() * 0.8,
        Tap::Peck | Tap::Nudge => (muzzle(b).x - b.mass.centre.x) * 0.95,
    }
}

impl Swat {
    pub fn new(kind: Tap) -> Swat {
        Swat {
            kind,
            paw: 0,
            spot: Vec2::ZERO,
            next: None,
            prep: 0.0,
            hop: Vec2::ZERO,
            struck: false,
            reaches: [Reach::default(); 3],
        }
    }

    pub fn plan(&self, b: &Blueprint, spot: Vec2, heading: f32, leashed: bool) -> Option<Plan> {
        let far = spot.length();
        let from = stance(b, self.kind);
        let straight = spot.normalize_or(Vec2::from_angle(heading));
        let seen = straight.y < HIDDEN_BEHIND;
        let in_reach = seen && (from - SLACK * 1.5..from + SLACK).contains(&far);
        let toward = if seen { straight } else { vec2(straight.x.signum(), -0.3).normalize() };
        let hop = if in_reach { Vec2::ZERO } else { spot - toward * from };
        let hop = if leashed { hop.clamp_length_max(LUNGE) } else { hop };
        if hop.length() > POUNCE {
            return None;
        }
        let toward = (spot - hop).normalize_or(toward);
        let across = Vec2::from_angle(heading).perp_dot(spot);
        let paw = if across.abs() < 0.10 { 1 - self.paw } else { usize::from(across < 0.0) };
        let wide = if self.kind == Tap::Bat { b.foot(0).y * side(paw) } else { 0.0 };
        let facing = toward.to_angle() - (wide / from).clamp(-0.6, 0.6).asin();
        Some(Plan { facing, hop, paw })
    }

    pub fn aim(&mut self, spot: Vec2, plan: Plan, turn: f32) {
        self.spot = spot;
        self.paw = plan.paw;
        self.hop = plan.hop;
        self.next = None;
        self.struck = false;
        let hopping = if plan.hop.length() > 0.02 { 0.20 + 0.10 * plan.hop.length() } else { 0.0 };
        self.prep = (0.05 + 0.10 * turn.abs().min(2.0)).max(hopping);
    }

    pub fn strike(&self) -> f32 {
        self.prep + WINDUP
    }

    pub fn seconds(&self) -> f32 {
        self.strike() + self.kind.seconds() + 0.45
    }

    pub fn is_done_with_spot(&self, t: f32) -> bool {
        t > self.strike() + self.kind.seconds() && self.reaches.iter().all(|r| r.out < 0.35)
    }

    pub fn hopped(&self, t: f32) -> Vec2 {
        let x = ((t - 0.03) / (self.prep - 0.03).max(0.05)).clamp(0.0, 1.0);
        self.hop * (x * x * (3.0 - 2.0 * x))
    }

    pub fn hop_height(&self, t: f32) -> f32 {
        let x = ((t - 0.03) / (self.prep - 0.03).max(0.05)).clamp(0.0, 1.0);
        4.0 * x * (1.0 - x) * (0.55 * self.hop.length()).min(0.24)
    }

    pub fn shift(&mut self, by: Vec2) {
        self.spot -= by;
        self.next = self.next.map(|n| n - by);
        self.reaches.iter_mut().for_each(|r| r.spot -= by);
    }

    pub fn step(&mut self, tapping: Option<f32>, dt: f32) -> bool {
        let striking = tapping.is_some_and(|t| {
            t >= self.strike() - 0.09 && t < self.strike() + self.kind.seconds() && !self.reaches_elsewhere()
        });
        let quick = if self.kind == Tap::Nudge { 0.16 } else { 0.09 };
        let mut landed = false;
        for (i, r) in self.reaches.iter_mut().enumerate() {
            let mine = match self.kind {
                Tap::Bat => i == self.paw,
                Tap::Drum => i < MUZZLE,
                Tap::Peck | Tap::Nudge => i == MUZZLE,
            };
            let goes = striking && mine;
            if goes && r.out == 0.0 {
                r.spot = self.spot;
            }
            r.out = (r.out + if goes { dt / quick } else { -dt / (quick * 1.6) }).clamp(0.0, 1.0);
            landed |= goes && r.out >= 1.0 && !self.struck;
        }
        self.struck |= landed;
        landed
    }

    fn reaches_elsewhere(&self) -> bool {
        self.reaches.iter().any(|r| r.out > 0.0 && r.spot.distance(self.spot) > 1e-3)
    }

    pub fn touch(&self, b: &Blueprint, pose: &mut Pose, anchor: Vec2, t: f32) {
        for leg in 0..MUZZLE {
            let r = &self.reaches[leg];
            if r.out <= 0.0 {
                continue;
            }
            let drums = self.kind == Tap::Drum;
            let beat = ((t - self.strike()) / 0.155 + 0.5 * leg as f32 + 0.25).fract();
            let up = if drums { 0.10 * (1.0 - (beat * 4.0 - 2.0).abs()).max(0.0) } else { 0.0 };
            let apart = if drums { b.foot(leg).y * 0.5 } else { 0.0 };
            let ahead = pose.rotation * Vec3::Y;
            let goal = (r.spot - anchor + ahead.truncate().normalize_or(Vec2::Y) * apart).extend(up);
            let shoulder = pose.trunk(b).thorax.transform_point3(b.root(leg));
            let gap = (goal - shoulder).truncate();
            let long = b.limb(leg).long() * 0.97;
            let level = (long * long - (shoulder.z - goal.z).powi(2)).max(0.0).sqrt();
            let lean = (gap.length() - level).clamp(0.0, LEAN);
            pose.position += (gap.normalize_or(Vec2::X) * lean * r.ease()).extend(0.0);
            pose.feet[leg] = pose.feet[leg].lerp(goal, r.ease());
        }
        let r = &self.reaches[MUZZLE];
        if r.out > 0.0 {
            let bones = pose.bones(b);
            let tip = bones[HEAD].transform_point3(muzzle(b));
            let hips = bones[PELVIS].transform_point3(b.root(2));
            let ahead = (pose.rotation * Vec3::X).with_z(0.0).normalize_or(Vec3::X);
            let arm = tip - hips;
            let (out, up) = (arm.dot(ahead), arm.z);
            let down = (-hips.z / out.hypot(up)).clamp(-1.0, 1.0).asin() - up.atan2(out);
            let bow = |much: f32| Quat::from_axis_angle(ahead.cross(Vec3::Z), down.clamp(-BOW, 0.3) * much);
            let gap = (r.spot - anchor).extend(0.0) - (hips + bow(1.0) * arm);
            let level = gap.truncate().clamp_length_max(LEAN + 0.12);
            let turn = bow(r.ease());
            pose.position = hips + turn * (pose.position - hips);
            pose.position += vec3(level.x, level.y, gap.z.clamp(-0.10, 0.04)) * r.ease();
            pose.rotation = turn * pose.rotation;
            pose.head = turn * pose.head;
        }
    }

    #[cfg(test)]
    pub fn tip(&self, b: &Blueprint, pose: &Pose) -> Vec3 {
        match self.kind {
            Tap::Bat | Tap::Drum => pose.feet[self.paw],
            Tap::Peck | Tap::Nudge => pose.bones(b)[HEAD].transform_point3(muzzle(b)),
        }
    }
}
