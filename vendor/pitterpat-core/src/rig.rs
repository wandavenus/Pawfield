use crate::anatomy::*;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Eyes {
    #[default]
    Open,
    Happy,
    Asleep,
}

const SHORTEST_NECK: f32 = 0.12;

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub position: Vec3,
    pub rotation: Quat,
    pub bend: Vec2,
    pub twist: f32,
    pub neck: f32,
    pub reach: f32,
    pub head: Quat,
    pub ears: [Vec2; 2],
    pub tail: [Vec2; TAIL_LINKS],
    pub rope: [Vec3; TAIL_LINKS + 1],
    pub wings: [Vec2; 2],
    pub feet: [Vec3; 4],
    pub flat: [f32; 2],
    pub stretch: f32,
    pub smear: f32,
    pub eyes: Eyes,
    pub eye_open: f32,
    pub mouth: f32,
    pub tongue: f32,
    pub throat: f32,
    pub prop: f32,
    pub den: f32,
    pub sink: f32,
}

pub struct Trunk {
    pub pelvis: Affine3A,
    pub lumbar: Affine3A,
    pub thorax: Affine3A,
    pub turns: [Quat; 2],
}

impl Pose {
    pub fn rest(b: &Blueprint) -> Pose {
        let mut pose = Pose {
            position: b.centre,
            rotation: Quat::IDENTITY,
            bend: Vec2::ZERO,
            twist: 0.0,
            neck: 0.0,
            reach: 0.0,
            head: Quat::IDENTITY,
            ears: [Vec2::ZERO; 2],
            tail: tail_at_rest(b),
            rope: b.tail,
            wings: [Vec2::ZERO; 2],
            feet: b.feet(),
            flat: [0.0; 2],
            stretch: 1.0,
            smear: 0.0,
            eyes: Eyes::Open,
            eye_open: 1.0,
            mouth: 0.0,
            tongue: 0.0,
            throat: 0.0,
            prop: 0.0,
            den: 0.0,
            sink: 0.0,
        };
        pose.rope = pose.hang(b);
        pose
    }

    pub fn bound(b: &Blueprint) -> Pose {
        Pose {
            tail: [Vec2::ZERO; TAIL_LINKS],
            rope: b.tail,
            wings: [Vec2::new(0.0, 1.0); 2],
            ..Pose::rest(b)
        }
    }

    pub fn turned(mut self, b: &Blueprint, turn: Quat) -> Pose {
        self.position = turn * self.position;
        self.rotation = turn * self.rotation;
        self.head = turn * self.head;
        self.feet = self.feet.map(|f| turn * f);
        self.rope = self.hang(b);
        self
    }

    pub fn lerp(&self, to: &Pose, t: f32) -> Pose {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let v = |a: [Vec2; 2], b: [Vec2; 2]| [a[0].lerp(b[0], t), a[1].lerp(b[1], t)];
        Pose {
            position: self.position.lerp(to.position, t),
            rotation: self.rotation.slerp(to.rotation, t),
            bend: self.bend.lerp(to.bend, t),
            twist: f(self.twist, to.twist),
            neck: f(self.neck, to.neck),
            reach: f(self.reach, to.reach),
            head: self.head.slerp(to.head, t),
            ears: v(self.ears, to.ears),
            tail: std::array::from_fn(|i| self.tail[i].lerp(to.tail[i], t)),
            rope: std::array::from_fn(|i| self.rope[i].lerp(to.rope[i], t)),
            wings: v(self.wings, to.wings),
            feet: std::array::from_fn(|i| self.feet[i].lerp(to.feet[i], t)),
            flat: [f(self.flat[0], to.flat[0]), f(self.flat[1], to.flat[1])],
            stretch: f(self.stretch, to.stretch),
            smear: f(self.smear, to.smear),
            eyes: if t < 0.5 { self.eyes } else { to.eyes },
            eye_open: f(self.eye_open, to.eye_open),
            mouth: f(self.mouth, to.mouth),
            tongue: f(self.tongue, to.tongue),
            throat: f(self.throat, to.throat),
            prop: f(self.prop, to.prop),
            den: f(self.den, to.den),
            sink: f(self.sink, to.sink),
        }
    }

    pub fn apart(&self, from: &Pose) -> f32 {
        if self.eyes != from.eyes {
            return f32::MAX;
        }
        let turn = |a: Quat, b: Quat| a.angle_between(b) * 0.4;
        let bend = |a: Vec2, b: Vec2| a.distance(b) * 0.3;
        let slide = |a: f32, b: f32| (a - b).abs() * 0.3;
        let mut most = self.position.distance(from.position);
        for d in [
            turn(self.rotation, from.rotation),
            turn(self.head, from.head),
            bend(self.bend, from.bend),
            slide(self.twist, from.twist),
            slide(self.neck, from.neck),
            slide(self.reach, from.reach),
            bend(self.ears[0], from.ears[0]),
            bend(self.ears[1], from.ears[1]),
            bend(self.wings[0], from.wings[0]),
            bend(self.wings[1], from.wings[1]),
            slide(self.flat[0], from.flat[0]) * 0.3,
            slide(self.flat[1], from.flat[1]) * 0.3,
            slide(self.stretch, from.stretch),
            slide(self.smear, from.smear),
            slide(self.eye_open, from.eye_open),
            slide(self.mouth, from.mouth),
            slide(self.tongue, from.tongue),
            slide(self.throat, from.throat),
            slide(self.prop, from.prop),
            slide(self.den, from.den),
            slide(self.sink, from.sink),
        ] {
            most = most.max(d);
        }
        let far = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        most.max(far(&self.rope, &from.rope)).max(far(&self.feet, &from.feet))
    }

    pub fn is_sunk(&self) -> bool {
        self.sink > 0.02
    }

    pub fn is_finite(&self) -> bool {
        self.position.is_finite()
            && self.rotation.is_finite()
            && self.head.is_finite()
            && self.feet.iter().chain(&self.rope).all(|f| f.is_finite())
    }

    fn squash(&self, share: f32) -> Vec3 {
        let wide = self.stretch.max(0.3).sqrt().recip();
        let long = (1.0 + self.smear * share).max(0.3);
        let thin = long.sqrt().recip();
        Vec3::new(wide * long, wide * thin, self.stretch * thin)
    }

    pub fn trunk(&self, b: &Blueprint) -> Trunk {
        let turn = |share: f32| {
            Quat::from_rotation_z(self.bend.y * share)
                * Quat::from_rotation_y(self.bend.x * share)
                * Quat::from_rotation_x(self.twist * share)
        };
        let [front, back] = b.spine.share();
        let lumbar =
            Affine3A::from_scale_rotation_translation(self.squash(1.0), self.rotation, self.position)
                * Affine3A::from_translation(-b.centre);
        Trunk {
            pelvis: lumbar * about(b.spine.sacrum, turn(-back)),
            lumbar,
            thorax: lumbar * about(b.spine.waist, turn(front)),
            turns: [self.rotation * turn(front), self.rotation * turn(-back)],
        }
    }

    pub fn hang(&self, b: &Blueprint) -> [Vec3; TAIL_LINKS + 1] {
        let mut m = self.trunk(b).pelvis;
        let mut at = [m.transform_point3(b.tail[0]); TAIL_LINKS + 1];
        for i in 0..TAIL_LINKS {
            let turn = Quat::from_rotation_z(self.tail[i].y) * Quat::from_rotation_y(self.tail[i].x);
            m *= about(b.tail[i], turn);
            at[i + 1] = m.transform_point3(b.tail[i + 1]);
        }
        at
    }

    pub fn bones(&self, b: &Blueprint) -> [Affine3A; BONES] {
        let mut m = [Affine3A::IDENTITY; BONES];
        let trunk = self.trunk(b);
        m[PELVIS] = trunk.pelvis;
        m[LUMBAR] = trunk.lumbar;
        m[THORAX] = trunk.thorax;
        let [fore, hind] = trunk.turns;

        let s = &b.spine;
        let nape = m[THORAX].transform_point3(s.neck);
        let neck = fore.slerp(self.head, 0.5) * Quat::from_rotation_y(self.neck);
        let upright = Affine3A::from_scale_rotation_translation(self.squash(0.6), neck, nape)
            * Affine3A::from_translation(-s.neck);
        let long = (1.0 + self.reach).max(SHORTEST_NECK);
        m[NECK] = upright * lengthen(s.neck, s.atlas - s.neck, long);
        let atlas = upright.transform_point3(s.neck + (s.atlas - s.neck) * (1.0 + self.reach));
        m[HEAD] = Affine3A::from_scale_rotation_translation(self.squash(0.35), self.head, atlas)
            * Affine3A::from_translation(-s.atlas);
        m[JAW] = m[HEAD] * about(s.jaw, Quat::from_rotation_y(self.mouth * 0.62));
        for (i, bone) in [EAR_L, EAR_R].into_iter().enumerate() {
            let turn = Quat::from_rotation_x(self.ears[i].y) * Quat::from_rotation_y(self.ears[i].x);
            m[bone] = m[HEAD] * about(mirror(b.ear, side(i)), turn);
        }

        let across = hind * Vec3::Y;
        for i in 0..TAIL_LINKS {
            let along = (b.tail[TAIL_LINKS] - b.tail[0]).normalize_or(Vec3::NEG_X);
            let rest = [b.tail[i], b.tail[i + 1]];
            let now = [self.rope[i], self.rope[i + 1]];
            m[TAIL + i] = link(rest, Vec3::Y - along * along.y, now, across);
        }

        let ahead = self.rotation * Vec3::X;
        let up = self.rotation * Vec3::Z;
        let facing = if ahead.truncate().length_squared() > 0.05 { ahead } else { -up * ahead.z.signum() };
        let ground = Quat::from_rotation_z(facing.y.atan2(facing.x));
        for leg in 0..4 {
            let (hub, turn) = if is_fore(leg) { (m[THORAX], fore) } else { (m[PELVIS], hind) };
            m[limb(leg, GIRDLE)] = hub;
            if is_fore(leg)
                && let Some(wing) = &b.wing
            {
                let pull = self.wings[leg];
                let (rest, flat) = wing.bend(1.0, 0.0);
                let (now, face) = wing.bend(pull.y, pull.x);
                let place = |p: Vec3| hub.transform_point3(mirror(p, side(leg)));
                let face = turn * mirror(face, side(leg));
                for i in 0..3 {
                    let rest = [rest[i], rest[i + 1]].map(|p| mirror(p, side(leg)));
                    m[limb(leg, UPPER + i)] =
                        link(rest, mirror(flat, side(leg)), [now[i], now[i + 1]].map(place), face);
                }
                m[limb(leg, TOES)] = m[limb(leg, META)];
                continue;
            }
            let rest = b.standing(leg);
            let hip = hub.transform_point3(b.root(leg));
            let flat = self.flat[usize::from(!is_fore(leg))];
            let now = b.limb(leg).bend(hip, self.feet[leg], turn, ground, side(leg), flat);
            for i in GIRDLE..TOES {
                if rest.at[i].distance_squared(rest.at[i + 1]) > 1e-8 {
                    let ends = |at: &[Vec3; 5]| [at[i], at[i + 1]];
                    m[limb(leg, i)] = link(ends(&rest.at), rest.hinge, ends(&now.at), now.hinge);
                }
            }
            let free = b.limb(leg).free(self.feet[leg].z);
            let hanging = Quat::from_mat3a(&unscaled(&m[limb(leg, META)]));
            let turn = ground.slerp(hanging, free);
            m[limb(leg, TOES)] = Affine3A::from_rotation_translation(turn, self.feet[leg])
                * Affine3A::from_translation(-rest.at[TOES]);
        }
        m
    }
}

pub fn tail_at_rest(b: &Blueprint) -> [Vec2; TAIL_LINKS] {
    std::array::from_fn(|i| Vec2::new(if i == 0 { b.tail_rest.x } else { b.tail_rest.y }, 0.0))
}

fn lengthen(from: Vec3, along: Vec3, by: f32) -> Affine3A {
    let along = along.normalize_or(Vec3::X);
    let extra = Mat3::from_cols(along * along.x, along * along.y, along * along.z) * (by - 1.0);
    Affine3A::from_translation(from)
        * Affine3A::from_mat3(Mat3::IDENTITY + extra)
        * Affine3A::from_translation(-from)
}

fn about(joint: Vec3, q: Quat) -> Affine3A {
    Affine3A::from_translation(joint) * Affine3A::from_quat(q) * Affine3A::from_translation(-joint)
}

fn unscaled(m: &Affine3A) -> glam::Mat3A {
    let x = m.matrix3.x_axis.normalize_or(glam::Vec3A::X);
    let y = (m.matrix3.y_axis - x * m.matrix3.y_axis.dot(x)).normalize_or(glam::Vec3A::Y);
    glam::Mat3A::from_cols(x, y, x.cross(y))
}

fn basis(along: Vec3, across: Vec3) -> Mat3 {
    let z = along.normalize_or(Vec3::Z);
    let y = (across - z * across.dot(z)).normalize_or(z.any_orthonormal_vector());
    Mat3::from_cols(y.cross(z), y, z)
}

fn link(rest: [Vec3; 2], rest_across: Vec3, now: [Vec3; 2], across: Vec3) -> Affine3A {
    let (from, to) = (rest[1] - rest[0], now[1] - now[0]);
    let mut turned = basis(to, across);
    turned.z_axis *= to.length() / from.length().max(1e-5);
    Affine3A::from_mat3_translation(turned * basis(from, rest_across).transpose(), now[0])
        * Affine3A::from_translation(-rest[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;

    #[test]
    fn the_bound_pose_leaves_the_model_where_it_was_built() {
        for s in Species::ALL {
            let b = s.blueprint();
            let bones = Pose::bound(&b).bones(&b);
            for p in &b.parts {
                let (lo, hi) = p.shape.bounds();
                let middle = (lo + hi) * 0.5;
                let moved = bones[p.bone].transform_point3(middle);
                assert!(moved.distance(middle) < 0.02, "{} bone {} moved to {moved}", s.id(), p.bone);
            }
        }
    }

    #[test]
    fn paws_reach_their_targets() {
        let b = Species::Cat.blueprint();
        let mut pose = Pose::rest(&b);
        pose.feet[0] += Vec3::new(0.12, 0.02, 0.1);
        let sole = pose.bones(&b)[limb(0, TOES)].transform_point3(b.foot(0));
        assert!(sole.distance(pose.feet[0]) < 1e-3);
    }

    #[test]
    fn a_tail_hangs_from_the_pelvis_whichever_way_the_body_turns() {
        for s in Species::ALL {
            let b = s.blueprint();
            let pose = Pose::rest(&b).turned(&b, Quat::from_rotation_z(1.1));
            let root = pose.bones(&b)[PELVIS].transform_point3(b.tail[0]);
            assert!(root.distance(pose.rope[0]) < 1e-4);
        }
    }
}
