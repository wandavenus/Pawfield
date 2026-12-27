use crate::anatomy::{BONES, rgb};
use crate::model::{Mesh, Vertex};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Burrow,
    Pond,
    Ice,
    Box,
    Hay,
    Mud,
}

#[derive(Clone, Copy, Debug)]
pub struct Den {
    pub kind: Kind,
    pub wide: f32,
}

pub const BONES_AT_HOME: [Affine3A; BONES] = [Affine3A::IDENTITY; BONES];
const RIM: f32 = 1.22;
const TURN: f32 = 0.42;
const WALL: f32 = 0.27;
const STRAW: f32 = 0.105;

impl Den {
    pub fn paint(&self, at: Vec2, open: f32) -> Option<Vec3> {
        let size = self.wide * open;
        if size < 0.01 {
            return None;
        }
        if self.kind == Kind::Box {
            let q = Vec2::from_angle(-TURN).rotate(at).abs() / size;
            return (q.max_element() < 1.0).then(|| rgb(0xC79A72));
        }
        let ripple = 1.0 + 0.035 * (at.to_angle() * 5.0 + 0.6).sin();
        let far = at.length() / (size * ripple);
        let back = (at.y / size).clamp(-1.0, 1.0);
        let (rim, light, dark) = match self.kind {
            Kind::Burrow => (rgb(0xD8B08C), rgb(0x9A735C), rgb(0x4C3544)),
            Kind::Pond => (rgb(0xD9F3FB), rgb(0xA6DDF3), rgb(0x7DBFE8)),
            Kind::Hay => (rgb(0xF3DC9A), rgb(0xE6C47C), rgb(0xB98F5C)),
            Kind::Mud => (rgb(0xC9A690), rgb(0xA98472), rgb(0x86655C)),
            _ => (rgb(0xF4FBFF), rgb(0x9CCBEA), rgb(0x6A9BD0)),
        };
        if far > RIM {
            None
        } else if far > 1.0 {
            Some(rim)
        } else if self.kind == Kind::Burrow {
            Some(dark.lerp(light, (back * 0.8 + far * far * 0.35).clamp(0.0, 1.0)))
        } else {
            let ring = (1.0 - ((far - 0.62).abs() * 14.0)).clamp(0.0, 1.0) * 0.45;
            Some(dark.lerp(light, (0.5 + back * 0.5).clamp(0.0, 1.0)).lerp(rim, ring))
        }
    }

    pub fn swallows(&self, at: Vec2, open: f32) -> bool {
        self.kind != Kind::Burrow || at.length() > self.wide * open
    }

    pub fn walls(&self) -> Option<Mesh> {
        if self.kind == Kind::Hay {
            return Some(haystack(self.wide));
        }
        if self.kind != Kind::Box {
            return None;
        }
        let mut mesh = Mesh::default();
        let turn = Quat::from_rotation_z(TURN);
        let w = self.wide;
        for side in 0..4 {
            let face = turn * Quat::from_rotation_z(side as f32 * std::f32::consts::FRAC_PI_2);
            let tone = rgb(0xEBC49C);
            slab(&mut mesh, face, [vec3(w, -w - 0.02, 0.0), vec3(w + 0.022, w + 0.02, WALL)], 0.0, tone);
            let flap = [vec3(w, -w * 0.94, WALL - 0.01), vec3(w + 0.022, w * 0.94, WALL + 0.13)];
            slab(&mut mesh, face, flap, 0.95, rgb(0xF6D8B6));
        }
        Some(mesh)
    }
}

fn haystack(wide: f32) -> Mesh {
    const ROUND: usize = 40;
    const OVER: usize = 9;
    let mut mesh = Mesh::default();
    let place = |u: usize, v: usize| {
        let (around, over) = (TAU * u as f32 / ROUND as f32, PI * v as f32 / (OVER - 1) as f32);
        let tuft = 1.0 + 0.16 * (around * 9.0 + v as f32 * 0.9).sin() + 0.10 * (around * 4.0 + 1.0).sin();
        let far = wide * 1.02 + STRAW * tuft * over.cos();
        let up = STRAW * 1.35 * tuft * over.sin();
        Vec2::from_angle(around).extend(0.0) * far + Vec3::Z * up
    };
    for u in 0..ROUND {
        for v in 0..OVER {
            let along = place(u + 1, v) - place(u + ROUND - 1, v);
            let over = place(u, (v + 1).min(OVER - 1)) - place(u, v.saturating_sub(1));
            let straw = 0.5 + 0.5 * (u as f32 * 2.6 + v as f32 * 1.1).sin();
            mesh.vertices.push(Vertex {
                pos: place(u, v),
                normal: along.cross(over).normalize_or(Vec3::Z),
                colour: rgb(0xE9C87E).lerp(rgb(0xFBE7AE), straw),
                ao: 1.0,
                flat: 0.0,
                bones: [0; 3],
                weights: [1.0, 0.0, 0.0],
            });
        }
    }
    let id = |u: usize, v: usize| (u % ROUND * OVER + v) as u32;
    for u in 0..ROUND {
        for v in 0..OVER - 1 {
            let [a, b, c, d] = [id(u, v), id(u + 1, v), id(u + 1, v + 1), id(u, v + 1)];
            mesh.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    mesh
}

fn slab(mesh: &mut Mesh, turn: Quat, [lo, hi]: [Vec3; 2], lean: f32, colour: Vec3) {
    let hinge = vec3(hi.x, 0.0, lo.z);
    let tip = |p: Vec3| turn * (hinge + Quat::from_rotation_y(lean) * (p - hinge));
    for axis in 0..3 {
        for end in [0.0f32, 1.0] {
            let base = mesh.vertices.len() as u32;
            let mut normal = Vec3::ZERO;
            normal[axis] = end * 2.0 - 1.0;
            let normal = turn * Quat::from_rotation_y(lean) * normal;
            for corner in [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)] {
                let mut t = Vec3::splat(end);
                t[(axis + 1) % 3] = corner.x;
                t[(axis + 2) % 3] = corner.y;
                let pos = tip(lo + (hi - lo) * t);
                let (bones, weights) = ([0; 3], [1.0, 0.0, 0.0]);
                mesh.vertices.push(Vertex { pos, normal, colour, ao: 1.0, flat: 0.0, bones, weights });
            }
            let [a, b, c, d] = [base, base + 1, base + 2, base + 3];
            let sides = if end > 0.5 { [[a, b, c], [a, c, d]] } else { [[a, c, b], [a, d, c]] };
            mesh.triangles.extend(sides);
        }
    }
}
