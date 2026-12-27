use crate::sdf::Shape;
use crate::sim::smooth;
use glam::{EulerRot, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::PI;

pub const PELVIS: usize = 0;
pub const LUMBAR: usize = 1;
pub const THORAX: usize = 2;
pub const NECK: usize = 3;
pub const HEAD: usize = 4;
pub const JAW: usize = 5;
pub const EAR_L: usize = 6;
pub const EAR_R: usize = 7;
pub const TAIL: usize = 8;
pub const TAIL_LINKS: usize = 5;
pub const LIMBS: usize = TAIL + TAIL_LINKS;
pub const LIMB_BONES: usize = 5;
pub const BONES: usize = LIMBS + LIMB_BONES * 4;

pub const GIRDLE: usize = 0;
pub const UPPER: usize = 1;
pub const LOWER: usize = 2;
pub const META: usize = 3;
pub const TOES: usize = 4;

pub const fn limb(leg: usize, bone: usize) -> usize {
    LIMBS + leg * LIMB_BONES + bone
}

pub const fn is_fore(leg: usize) -> bool {
    leg < 2
}

pub fn side(leg: usize) -> f32 {
    if leg.is_multiple_of(2) { 1.0 } else { -1.0 }
}

pub fn mirror(v: Vec3, side: f32) -> Vec3 {
    vec3(v.x, v.y * side, v.z)
}

pub fn rgb(hex: u32) -> Vec3 {
    vec3(((hex >> 16) & 255) as f32, ((hex >> 8) & 255) as f32, (hex & 255) as f32) / 255.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    Fur,
    Light,
    Dark,
    Accent,
    Quill,
    Fixed(Vec3),
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub bone: usize,
    pub shape: Shape,
    pub paint: Paint,
    pub k: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Countershade,
    Tabby,
    Patches,
    Tuxedo,
    Points,
    Socks,
    Panda,
    Spots,
    Mask,
    Wolf,
    Chick,
    Bib,
    Bandit,
    Robin,
    Cap,
    Brow,
    Hood,
    Hooded,
    Leopard,
    Saddles,
    Scutes,
    Holstein,
    Fleece,
    Blaze,
    Cross,
    Belt,
}

#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub name: &'static str,
    pub fur: u32,
    pub light: u32,
    pub dark: u32,
    pub accent: u32,
    pub pattern: Pattern,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    Whisker,
    Smile,
    Beak,
    Grin,
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub eye_az: f32,
    pub eye_el: f32,
    pub eye_size: Vec2,
    pub nose_el: f32,
    pub nose_size: Vec3,
    pub mouth: Mouth,
    pub mouth_el: f32,
    pub cheek: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub struct Stride {
    pub froude: f32,
    pub lands: [f32; 4],
    pub tempo: [f32; 2],
    pub stance: [f32; 2],
    pub lift: f32,
    pub bounce: f32,
    pub rock: f32,
    pub arch: f32,
    pub gather: f32,
    pub rest: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GaitStyle {
    pub strides: &'static [Stride],
    pub brisk: f32,
    pub lift: f32,
    pub supple: f32,
    pub wriggle: f32,
    pub sway: f32,
    pub flutter: f32,
    pub max_speed: f32,
    pub max_turn: f32,
    pub thrust: f32,
}

impl GaitStyle {
    pub const PLAIN: GaitStyle = GaitStyle {
        strides: &[WALK, TROT],
        brisk: 1.0,
        lift: 0.09,
        supple: 1.0,
        wriggle: 0.0,
        sway: 0.0,
        flutter: 0.0,
        max_speed: 3.0,
        max_turn: 4.5,
        thrust: 12.0,
    };
}

#[derive(Clone, Copy, Debug)]
pub struct Temperament {
    pub sleepy: f32,
    pub wag: f32,
    pub floppy: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub root: Vec3,
    pub foot: Vec3,
    pub bones: [f32; 4],
    pub blade: f32,
    pub stance: f32,
    pub pole: Vec3,
    pub fold: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bent {
    pub at: [Vec3; 5],
    pub hinge: Vec3,
}

const ROOM: f32 = 1.3;
const RISE: f32 = 2.0;

impl Limb {
    pub fn new(
        root: Vec3,
        foot: Vec3,
        ratio: [f32; 4],
        straight: f32,
        slope: f32,
        blade: f32,
        pole: Vec3,
    ) -> Limb {
        let whole: f32 = ratio.iter().sum();
        let sized = |long: f32| Limb {
            root,
            foot,
            bones: ratio.map(|r| r / whole * long),
            blade: blade.to_radians(),
            stance: slope.to_radians(),
            pole,
            fold: 0.5,
        };
        let (mut short, mut long) = (0.02, 1.5);
        for _ in 0..24 {
            let middle = sized((short + long) * 0.5);
            let at = middle.bend(root, foot, Quat::IDENTITY, Quat::IDENTITY, 1.0, 0.0).at;
            let reach = at[1].distance(at[3]) / (middle.bones[1] + middle.bones[2]);
            if reach > straight { short = middle.long() } else { long = middle.long() }
        }
        sized((short + long) * 0.5)
    }

    pub fn heel(&self) -> f32 {
        if self.stance < 0.6 { self.bones[3] * self.stance.cos() * 0.5 } else { 0.0 }
    }

    pub fn long(&self) -> f32 {
        self.bones.iter().sum()
    }

    fn long_footed(&self) -> bool {
        let forward = self.pole.x > self.pole.y.abs().max(self.pole.z.abs());
        forward && self.root.distance(self.foot) < self.bones[3] * 2.5
    }

    pub fn free(&self, height: f32) -> f32 {
        if self.long_footed() {
            smooth(height / (self.bones[3] * RISE).max(0.07))
        } else {
            (height / 0.07).clamp(0.0, 1.0)
        }
    }

    fn tuck(&self) -> f32 {
        if self.long_footed() { 0.35 } else { 0.75 }
    }

    fn folded(&self, upper: f32, lower: f32) -> f32 {
        (upper * upper + lower * lower - 2.0 * upper * lower * self.fold.cos()).sqrt()
    }

    fn clear_of(&self, hub: Vec3, way: Vec3, back: Vec3) -> Vec3 {
        let [_, upper, lower, meta] = self.bones;
        let flat = |v: Vec3| vec2(v.dot(back), v.z);
        let (hub, lean) = (flat(hub), flat(way));
        let away = hub.length().max(1e-4);
        let room = self.folded(upper, lower) * ROOM;
        let shut = ((meta * meta + away * away - room * room) / (2.0 * meta * away)).clamp(-1.0, 1.0).acos();
        let apart = lean.angle_to(hub);
        let past = (apart - shut).min(0.0) * (1.0 + apart.min(0.0) / PI);
        let turned = Vec2::from_angle(past).rotate(lean);
        way + back * (turned.x - lean.x) + Vec3::Z * (turned.y - lean.y)
    }

    pub fn bend(&self, root: Vec3, toe: Vec3, body: Quat, ground: Quat, side: f32, flat: f32) -> Bent {
        let [blade, upper, lower, meta] = self.bones;
        let free = self.free(toe.z);
        let slope = self.stance + (0.10 - self.stance) * flat;
        let planted = ground * vec3(-slope.cos(), 0.0, slope.sin());
        let hanging = (root - toe).normalize_or(planted);
        let wanted = planted.lerp(hanging, free * self.tuck()).normalize_or(planted);
        let hub = root + body * vec3(self.blade.sin(), 0.0, -self.blade.cos()) * blade;
        let way =
            if self.long_footed() { self.clear_of(hub - toe, wanted, ground * Vec3::NEG_X) } else { wanted };
        let low = toe + way * meta;

        let top = if blade > 0.0 {
            let to = body.inverse() * (low - root);
            let swing = (to.x.atan2(-to.z) * 0.4).clamp(-0.35, 0.55);
            let slant = self.blade + swing;
            root + body * vec3(slant.sin(), 0.0, -slant.cos()) * blade
        } else {
            root
        };
        let reach = low - top;
        let far = reach.length().max(1e-4);
        let along = reach / far;
        let stretch = (far / ((upper + lower) * 0.995)).max(1.0);
        let (upper, lower) = (upper * stretch, lower * stretch);
        let near = self.folded(upper, lower);
        let span = far.max(near);
        let part = ((upper * upper - lower * lower + span * span) / (2.0 * span)).clamp(-upper, upper);
        let out = (upper * upper - part * part).max(0.0).sqrt();
        let pole = body * mirror(self.pole, side);
        let bow = if self.long_footed() {
            let axis = (body * mirror(self.foot - self.root, side)).cross(pole);
            axis.cross(along).normalize_or(body * Vec3::X)
        } else {
            (pole - along * pole.dot(along)).normalize_or(body * Vec3::X)
        };
        let knee = top + along * (part * far / span) + bow * out;
        Bent { at: [root, top, knee, low, toe], hinge: along.cross(bow).normalize_or(body * Vec3::Y) }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Wing {
    pub root: Vec3,
    pub bones: [f32; 3],
    pub folded: [Vec3; 3],
}

impl Wing {
    pub const SPREAD: [Vec3; 3] = [vec3(-0.10, 1.0, 0.06), vec3(0.10, 1.0, 0.0), vec3(-0.22, 1.0, -0.06)];

    pub fn bend(&self, spread: f32, raise: f32) -> ([Vec3; 4], Vec3) {
        let lift = Quat::from_rotation_x(raise);
        let mut at = [self.root; 4];
        let (open, reach) = (spread.min(1.0), spread.max(1.0));
        for i in 0..3 {
            let dir = self.folded[i].lerp(Wing::SPREAD[i], open).normalize_or(Vec3::Y);
            at[i + 1] = at[i] + lift * dir * self.bones[i] * reach;
        }
        (at, lift * Vec3::Y.lerp(Vec3::Z, open).normalize_or(Vec3::Z))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spine {
    pub sacrum: Vec3,
    pub waist: Vec3,
    pub neck: Vec3,
    pub atlas: Vec3,
    pub jaw: Vec3,
    pub vertebrae: [u8; 5],
}

impl Spine {
    pub fn share(&self) -> [f32; 2] {
        let [_, thoracic, lumbar, ..] = self.vertebrae.map(f32::from);
        let (front, back) = (thoracic * 0.5 + lumbar * 0.5, lumbar);
        [front / (front + back), back / (front + back)]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Bulk {
    pub bone: usize,
    pub centre: Vec3,
    pub radius: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Mass {
    pub centre: Vec3,
    pub inertia: Vec3,
    pub leg: f32,
}

#[derive(Clone, Debug)]
pub struct Blueprint {
    pub parts: Vec<Part>,
    pub spine: Spine,
    pub ear: Vec3,
    pub tail: [Vec3; TAIL_LINKS + 1],
    pub tail_rest: Vec2,
    pub limbs: [Limb; 2],
    pub wing: Option<Wing>,
    pub centre: Vec3,
    pub head_centre: Vec3,
    pub head_radius: Vec3,
    pub neck_ring: f32,
    pub face: Face,
    pub coats: &'static [Coat],
    pub gait: GaitStyle,
    pub temperament: Temperament,
    pub voice_hz: f32,
    pub bulk: Vec<Bulk>,
    pub mass: Mass,
}

impl Blueprint {
    pub fn biped(&self) -> bool {
        self.wing.is_some()
    }

    pub fn limb(&self, leg: usize) -> &Limb {
        &self.limbs[usize::from(!is_fore(leg))]
    }

    pub fn root(&self, leg: usize) -> Vec3 {
        mirror(self.limb(leg).root, side(leg))
    }

    pub fn foot(&self, leg: usize) -> Vec3 {
        mirror(self.limb(leg).foot, side(leg))
    }

    pub fn feet(&self) -> [Vec3; 4] {
        std::array::from_fn(|leg| self.foot(leg))
    }

    pub fn standing(&self, leg: usize) -> Bent {
        self.limb(leg).bend(self.root(leg), self.foot(leg), Quat::IDENTITY, Quat::IDENTITY, side(leg), 0.0)
    }
}

pub const WALK: Stride = Stride {
    froude: 0.0,
    lands: [0.25, 0.75, 0.0, 0.5],
    tempo: [0.20, 0.31],
    stance: [0.64, 0.64],
    lift: 0.8,
    bounce: 0.0,
    rock: 0.0,
    arch: 0.0,
    gather: 0.0,
    rest: 0.0,
};
pub const TROT: Stride = Stride {
    froude: 0.5,
    lands: [0.375, 0.875, 0.875, 0.375],
    tempo: [0.31, 0.37],
    stance: [0.46, 0.46],
    lift: 1.0,
    bounce: 0.35,
    ..WALK
};
pub const CANTER: Stride = Stride {
    froude: 1.6,
    lands: [0.205, 0.875, 0.875, 0.545],
    tempo: [0.29, 0.33],
    stance: [0.36, 0.36],
    lift: 1.0,
    bounce: 0.55,
    rock: 0.12,
    arch: 0.14,
    gather: 0.70,
    rest: 0.0,
};
pub const GALLOP: Stride = Stride {
    froude: 1.9,
    lands: [0.21, 0.09, 0.72, 0.60],
    tempo: [0.32, 0.39],
    stance: [0.28, 0.28],
    lift: 1.1,
    bounce: 0.75,
    rock: 0.14,
    arch: 0.28,
    gather: 0.66,
    rest: 0.0,
};
pub const BOUND: Stride = Stride {
    froude: 0.5,
    lands: [0.15, 0.10, 0.625, 0.625],
    tempo: [0.26, 0.36],
    stance: [0.33, 0.33],
    lift: 1.1,
    bounce: 0.9,
    rock: 0.20,
    arch: 0.42,
    gather: 0.625,
    rest: 0.0,
};
pub const HOP: Stride = Stride {
    froude: 0.0,
    lands: [0.62, 0.73, 0.0, 0.0],
    tempo: [0.23, 0.27],
    stance: [0.46, 0.42],
    lift: 1.7,
    bounce: 1.0,
    rock: 0.16,
    arch: 0.26,
    gather: 0.0,
    rest: 0.55,
};
pub const LEAP: Stride =
    Stride { lands: [0.68, 0.68, 0.0, 0.0], tempo: [0.21, 0.24], arch: 0.10, rest: 0.9, ..HOP };
pub const WADDLE: Stride = Stride {
    lands: [0.0, 0.0, 0.0, 0.5],
    tempo: [0.24, 0.38],
    stance: [0.6, 0.6],
    lift: 1.0,
    bounce: 0.1,
    ..WALK
};
pub const PERCH_HOP: Stride =
    Stride { lands: [0.0; 4], tempo: [0.34, 0.40], rock: 0.10, arch: 0.0, rest: 0.45, ..HOP };

pub fn ball(bone: usize, c: Vec3, r: Vec3, paint: Paint, k: f32) -> Part {
    tilted(bone, c, r, Vec3::ZERO, paint, k)
}

pub fn tilted(bone: usize, c: Vec3, r: Vec3, turn: Vec3, paint: Paint, k: f32) -> Part {
    let q = Quat::from_euler(EulerRot::ZYX, turn.z.to_radians(), turn.y.to_radians(), turn.x.to_radians());
    Part { bone, shape: Shape::Ball { c, r, q }, paint, k }
}

pub fn cone(bone: usize, [a, b]: [Vec3; 2], [ra, rb]: [f32; 2], paint: Paint, k: f32) -> Part {
    fin(bone, [a, b], [ra, rb], Vec3::X, 1.0, paint, k)
}

pub fn fin(
    bone: usize,
    [a, b]: [Vec3; 2],
    [ra, rb]: [f32; 2],
    flat: Vec3,
    squash: f32,
    paint: Paint,
    k: f32,
) -> Part {
    Part { bone, shape: Shape::Cone { a, b, ra, rb, flat: flat.normalize(), squash }, paint, k }
}

pub fn bare_paws(parts: &mut [Part], paint: Paint) {
    let bare = |bone: usize| bone >= LIMBS && matches!((bone - LIMBS) % LIMB_BONES, META | TOES);
    parts.iter_mut().filter(|p| bare(p.bone)).for_each(|p| p.paint = paint);
}

#[derive(Clone, Copy, Debug)]
pub struct Flesh {
    pub girth: [f32; 4],
    pub paw: Vec3,
    pub toes: f32,
    pub paint: Paint,
}

pub struct Frame {
    pub spine: Spine,
    pub thorax: [Vec3; 2],
    pub belly: [Vec3; 2],
    pub rump: [Vec3; 2],
    pub throat: [f32; 2],
    pub head: [Vec3; 2],
    pub ear: Vec3,
    pub tail_from: Vec3,
    pub tail_to: Vec3,
    pub tail_rest: Vec2,
    pub fore: Limb,
    pub hind: Limb,
    pub fore_flesh: Flesh,
    pub hind_flesh: Flesh,
    pub wing: Option<Wing>,
}

pub struct Nature {
    pub face: Face,
    pub coats: &'static [Coat],
    pub gait: GaitStyle,
    pub temperament: Temperament,
    pub voice_hz: f32,
}

impl Frame {
    pub fn tail(&self) -> [Vec3; TAIL_LINKS + 1] {
        std::array::from_fn(|i| self.tail_from.lerp(self.tail_to, i as f32 / TAIL_LINKS as f32))
    }

    pub fn body(&self) -> Vec<Part> {
        let s = &self.spine;
        let [chest, belly, rump] = [self.thorax, self.belly, self.rump];
        let mut p = vec![
            ball(THORAX, chest[0], chest[1], Paint::Fur, 0.0),
            ball(LUMBAR, belly[0], belly[1], Paint::Fur, 0.16),
            ball(PELVIS, rump[0], rump[1], Paint::Fur, 0.16),
            cone(NECK, [s.neck, s.atlas], self.throat, Paint::Fur, 0.10),
            ball(HEAD, self.head[0], self.head[1], Paint::Fur, 0.05),
        ];
        for leg in 0..4 {
            if is_fore(leg) && self.wing.is_some() {
                continue;
            }
            let (bones, flesh) =
                if is_fore(leg) { (&self.fore, self.fore_flesh) } else { (&self.hind, self.hind_flesh) };
            let s = side(leg);
            let root = mirror(bones.root, s);
            let foot = mirror(bones.foot, s);
            let bent = bones.bend(root, foot, Quat::IDENTITY, Quat::IDENTITY, s, 0.0);
            let [_, top, knee, low, toe] = bent.at;
            let g = flesh.girth;
            let sole = toe + Vec3::Z * flesh.paw.z;
            p.push(cone(limb(leg, UPPER), [top, knee], [g[0], g[1]], Paint::Fur, 0.06));
            p.push(cone(limb(leg, LOWER), [knee, low], [g[1], g[2]], flesh.paint, 0.035));
            p.push(cone(limb(leg, META), [low, sole], [g[2], g[3]], flesh.paint, 0.03));
            p.push(ball(limb(leg, TOES), sole + Vec3::X * flesh.toes, flesh.paw, flesh.paint, 0.03));
        }
        p
    }

    pub fn tail_parts(
        &self,
        radii: [f32; TAIL_LINKS + 1],
        paints: [Paint; TAIL_LINKS],
        flat: f32,
        parts: &mut Vec<Part>,
    ) {
        let at = self.tail();
        for i in 0..TAIL_LINKS {
            let ends = [at[i], at[i + 1]];
            parts.push(fin(TAIL + i, ends, [radii[i], radii[i + 1]], Vec3::Y, flat, paints[i], 0.035));
        }
    }

    pub fn finish(self, parts: Vec<Part>, nature: Nature) -> Blueprint {
        let trunk = |p: &&Part| matches!(p.bone, PELVIS | LUMBAR | THORAX | HEAD | JAW);
        let bulk = parts.iter().filter(trunk).filter_map(|p| match p.shape {
            Shape::Ball { c, r, .. } if r.min_element() > 0.05 => {
                Some(Bulk { bone: p.bone, centre: c, radius: r })
            }
            _ => None,
        });
        Blueprint {
            spine: self.spine,
            ear: self.ear,
            tail: self.tail(),
            tail_rest: self.tail_rest,
            limbs: [self.fore, self.hind],
            wing: self.wing,
            centre: (self.spine.sacrum + self.spine.waist) * 0.5,
            head_centre: self.head[0],
            head_radius: self.head[1],
            neck_ring: self.throat[0],
            face: nature.face,
            coats: nature.coats,
            gait: nature.gait,
            temperament: nature.temperament,
            voice_hz: nature.voice_hz,
            bulk: bulk.collect(),
            mass: weigh(&parts),
            parts,
        }
    }
}

fn weigh(parts: &[Part]) -> Mass {
    let lumps: Vec<(f32, Vec3, Vec3, bool)> = parts
        .iter()
        .map(|p| {
            let leg = p.bone >= LIMBS;
            let density = match p.bone {
                HEAD | JAW => 0.42,
                EAR_L | EAR_R => 0.15,
                bone if (TAIL..LIMBS).contains(&bone)
                    && matches!(p.shape, Shape::Cone { squash, .. } if squash < 0.5) =>
                {
                    1.0
                }
                bone if (TAIL..LIMBS).contains(&bone) => 0.22,
                _ => 1.0,
            };
            let (volume, c, r) = match p.shape {
                Shape::Ball { c, r, .. } => (r.x * r.y * r.z * 4.19, c, r),
                Shape::Cone { a, b, ra, rb, squash, .. } => {
                    let r = (ra + rb) * 0.5;
                    let long = a.distance(b) + r;
                    (r * r * squash * long * PI, (a + b) * 0.5, Vec3::splat(long * 0.5))
                }
                Shape::Ring { c, major, minor, .. } => (minor * minor * major * 19.7, c, Vec3::splat(major)),
            };
            (volume * density, c, r, leg)
        })
        .collect();
    let whole: f32 = lumps.iter().map(|l| l.0).sum();
    let centre = lumps.iter().map(|l| l.1 * l.0).sum::<Vec3>() / whole;
    let inertia = lumps
        .iter()
        .map(|(m, c, r, _)| {
            let d = *c - centre;
            let square = d * d + *r * *r * 0.2;
            vec3(square.y + square.z, square.x + square.z, square.x + square.y) * *m
        })
        .sum::<Vec3>()
        / whole;
    let legs: f32 = lumps.iter().filter(|l| l.3).map(|l| l.0).sum();
    Mass { centre: centre.with_y(0.0), inertia, leg: (legs / whole * 0.12).clamp(0.030, 0.050) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;

    #[test]
    fn bones_keep_their_length_when_a_leg_moves() {
        for s in Species::ALL {
            let b = s.blueprint();
            for leg in if b.biped() { 2..4 } else { 0..4 } {
                let l = b.limb(leg);
                for step in [Vec3::ZERO, vec3(0.05, 0.0, 0.03), vec3(-0.05, 0.02, 0.05)] {
                    let toe = b.foot(leg) + step;
                    let at = l.bend(b.root(leg), toe, Quat::IDENTITY, Quat::IDENTITY, side(leg), 0.0).at;
                    for (i, long) in l.bones.iter().enumerate() {
                        let got = at[i].distance(at[i + 1]);
                        assert!((got - long).abs() < long * 0.12 + 1e-3, "{} leg {leg} bone {i}", s.id());
                    }
                }
            }
        }
    }

    #[test]
    fn knees_point_forward_and_elbows_point_back() {
        for s in Species::ALL {
            let b = s.blueprint();
            let bow = |leg: usize| {
                let [_, top, knee, low, _] = b.standing(leg).at;
                (knee - (top + low) * 0.5).x
            };
            assert!(bow(2) > 0.0, "{} knee", s.id());
            let sprawled = b.limb(0).pole.x > -0.3;
            assert!(b.biped() || sprawled || bow(0) < 0.0, "{} elbow", s.id());
        }
    }

    #[test]
    fn every_animal_stands_with_its_weight_over_its_feet() {
        for s in Species::ALL {
            let b = s.blueprint();
            let x = b.mass.centre.x;
            let (front, back) = if b.biped() {
                (b.foot(2).x + 0.14, b.foot(2).x - 0.10)
            } else {
                (b.foot(0).x + 0.02, b.foot(2).x - b.limb(2).heel())
            };
            assert!((back..front).contains(&x), "{} leans: {x} outside {back}..{front}", s.id());
        }
    }
}
