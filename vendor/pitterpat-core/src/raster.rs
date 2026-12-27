use crate::anatomy::{BONES, HEAD, PELVIS, THORAX, rgb};
use crate::contour::{Contour, Kind, Reach};
use crate::den::BONES_AT_HOME;
use crate::model::{LayerKind, Mesh, Model};
use crate::rig::{Eyes, Pose};
use glam::{Affine3A, Vec2, Vec3, Vec3A, vec2, vec3};
use std::f32::consts::TAU;
use std::ops::Range;

pub const PITCH: f32 = 0.52;
const FAR: f32 = f32::MIN;
const SLACK: f32 = 1e-3;
const TINY: i32 = 8;
const SOLID: u32 = 0xFF00_0000;
const WORN: u32 = 0xFE00_0000;
const APART: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Outline {
    None,
    Ink,
    #[default]
    Sticker,
}

impl Outline {
    pub const ALL: [Outline; 3] = [Outline::Sticker, Outline::Ink, Outline::None];

    pub fn id(self) -> &'static str {
        match self {
            Outline::None => "bare",
            Outline::Ink => "ink",
            Outline::Sticker => "sticker",
        }
    }

    pub fn from_id(id: &str) -> Option<Outline> {
        Outline::ALL.into_iter().find(|o| o.id().eq_ignore_ascii_case(id.trim()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Heart,
    Zed,
    Note,
    Bang,
    Spark,
    Bubble,
    Dust,
    Star,
}

#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub glyph: Glyph,
    pub at: Vec2,
    pub size: f32,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub scale: f32,
    pub outline: Outline,
    pub shadow: bool,
    pub fine: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub anchor: Vec2,
    pub nudge: Vec2,
    pub pixels: Vec<u32>,
    colour: Vec<u32>,
    depth: Vec<f32>,
    ss: usize,
    margin: usize,
    stride: usize,
    contour: Contour,
    across: Vec<(usize, f32)>,
    runs: Vec<(Kind, Range<usize>)>,
    sums: [Vec<f32>; 2],
    verts: Vec<Projected>,
    drawn: [usize; 4],
    snout: f32,
    tag: u32,
}

#[derive(Clone, Copy, Debug)]
struct Projected {
    at: Vec3,
    colour: Vec3,
}

pub fn ground_to_screen(p: Vec3) -> Vec2 {
    let (s, c) = PITCH.sin_cos();
    Vec2::new(p.x, -(p.y * s + p.z * c))
}

pub fn screen_to_ground(p: Vec2) -> Vec2 {
    Vec2::new(p.x, -p.y / PITCH.sin())
}

fn project(p: Vec3, scale: f32, anchor: Vec2) -> Vec3 {
    let (s, c) = PITCH.sin_cos();
    let xy = ground_to_screen(p) * scale + anchor;
    vec3(xy.x, xy.y, -p.y * c + p.z * s)
}

impl Canvas {
    pub fn for_scale(scale: f32) -> Canvas {
        let mut c = Canvas::default();
        c.fit(scale);
        c
    }

    pub fn fit(&mut self, scale: f32) {
        self.size(scale, 2);
    }

    fn size(&mut self, scale: f32, ss: usize) {
        let width = (scale * 2.5).ceil() as usize;
        let height = (scale * 2.35).ceil() as usize;
        self.anchor = Vec2::new(width as f32 * 0.5, height as f32 * 0.74);
        if (width, height, ss) != (self.width, self.height, self.ss) {
            self.width = width;
            self.height = height;
            self.ss = ss;
            self.margin = ink_reach(scale, ss) + ss;
            self.stride = width * ss + self.margin * 2;
            let area = self.stride * (height * ss + self.margin * 2);
            self.pixels = vec![0; width * height];
            self.colour = vec![0; area];
            self.depth = vec![FAR; area];
            self.drawn = [0, 0, width, height];
        }
    }

    pub fn solid_bounds(&self) -> [usize; 4] {
        let mut b = [self.width, self.height, 0, 0];
        for (i, p) in self.pixels.iter().enumerate() {
            if p >> 24 > 96 {
                let (x, y) = (i % self.width, i / self.width);
                b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
            }
        }
        b
    }

    fn spot(&self, x: usize, y: usize) -> usize {
        (y + self.margin) * self.stride + self.margin + x
    }

    pub fn bounds(&self) -> [usize; 4] {
        self.drawn
    }

    pub fn draw(&mut self, model: &Model, pose: &Pose, shot: &Shot) {
        self.size(shot.scale, if shot.fine { 2 } else { 1 });
        let ss = self.ss;
        let [x0, y0, x1, y1] = self.drawn;
        for y in y0 * ss..y1 * ss {
            let row = self.spot(0, y);
            self.colour[row + x0 * ss..row + x1 * ss].fill(0);
            self.depth[row + x0 * ss..row + x1 * ss].fill(FAR);
        }
        for y in y0..y1 {
            self.pixels[y * self.width + x0..y * self.width + x1].fill(0);
        }
        self.drawn = [self.width, self.height, 0, 0];
        let bones = pose.bones(&model.blueprint);
        let view = View { scale: shot.scale * ss as f32, anchor: (self.anchor + self.nudge) * ss as f32 };
        self.snout = project(bones[HEAD].transform_point3(model.snout), view.scale, view.anchor).z;
        self.tag = SOLID;
        self.mesh(&model.body, &bones, view, 0.0, true, |p| p);
        if pose.den > 0.01
            && let Some(walls) = &model.walls
        {
            let up = pose.den.min(1.05);
            self.mesh(walls, &BONES_AT_HOME, view, 0.0, true, |p| p * vec3(up, up, up * up));
        }
        for layer in &model.layers {
            let open = pose.eye_open.clamp(0.0, 1.0);
            let blink = open < 0.3;
            let (show, stretch) = match layer.kind {
                LayerKind::Eye => (pose.eyes == Eyes::Open && !blink, open),
                LayerKind::EyeHappy => (pose.eyes == Eyes::Happy, 1.0),
                LayerKind::EyeAsleep => {
                    (pose.eyes == Eyes::Asleep || (pose.eyes == Eyes::Open && blink), 1.0)
                }
                LayerKind::Fixed => (true, 1.0),
                LayerKind::Tongue => (pose.tongue > 0.05, pose.tongue),
                LayerKind::Prop => (pose.prop > 0.05, pose.prop),
                LayerKind::MouthOpen => (pose.mouth > 0.08, pose.mouth),
                LayerKind::Throat => (pose.throat > 0.03, pose.throat),
            };
            let facing = bones[layer.bone].transform_vector3(layer.out).dot(VIEW);
            let solid = layer.lit || layer.kind == LayerKind::Tongue;
            if show && (solid || facing > -0.25) {
                let (c, up) = (layer.centre, layer.up);
                self.tag = if layer.kind == LayerKind::Prop { WORN } else { SOLID };
                self.mesh(&layer.mesh, &bones, view, 0.008, layer.lit, |p| {
                    if layer.lit {
                        c + (p - c) * stretch.min(1.15)
                    } else {
                        p + up * (p - c).dot(up) * (stretch - 1.0)
                    }
                });
            }
        }
        self.tag = WORN;
        self.mesh(&model.worn, &bones, view, 0.0, true, |p| p);
        if pose.den > 0.01 || pose.is_sunk() {
            self.open_ground(model, pose.den, view);
        }
        if !model.worn.triangles.is_empty() || pose.prop > 0.05 {
            self.set_apart();
        }
        self.resolve(shot, &bones, model);
    }

    fn open_ground(&mut self, model: &Model, open: f32, view: View) {
        let ss = self.ss;
        let wide = model.den.wide * open * 1.5 * view.scale;
        let tall = wide * PITCH.sin();
        let fit = |v: f32, max: usize| (v.max(0.0) as usize).min(max);
        self.drawn = [
            self.drawn[0].min(fit((view.anchor.x - wide) / ss as f32, self.width)),
            self.drawn[1].min(fit((view.anchor.y - tall) / ss as f32, self.height)),
            self.drawn[2].max(fit((view.anchor.x + wide) / ss as f32 + 1.0, self.width)),
            self.drawn[3].max(fit((view.anchor.y + tall) / ss as f32 + 1.0, self.height)),
        ];
        let [x0, y0, x1, y1] = self.drawn;
        let slope = PITCH.cos();
        for y in y0 * ss..y1 * ss {
            for x in x0 * ss..x1 * ss {
                let from = vec2(x as f32 + 0.5, y as f32 + 0.5) - view.anchor;
                let at = screen_to_ground(from / view.scale);
                let ground = -at.y * slope;
                let spot = self.spot(x, y);
                let here = self.depth[spot];
                let buried = here != FAR && here < ground - 0.012;
                if here != FAR && !buried {
                    continue;
                }
                let floor = model.den.paint(at, open);
                if buried && floor.is_some() && !model.den.swallows(at, open) {
                    let deep = ((ground - here) * 1.7).clamp(0.0, 1.0);
                    self.colour[spot] = blend(self.colour[spot], SOLID | pack(DEPTHS * 254.0), deep);
                    continue;
                }
                (self.colour[spot], self.depth[spot]) =
                    floor.map_or((0, FAR), |c| (SOLID | pack(c * 254.0 + 0.5), ground - 0.012));
            }
        }
    }

    pub fn sprite(&mut self, s: &Sprite, scale: f32) {
        let r = s.size * scale;
        let c = s.at * scale + self.anchor + self.nudge;
        let edge = (INK_WIDTH * 1.3 * scale).max(1.0);
        let pad = r * 1.35 + edge * 3.2 + 1.5;
        let x0 = (c.x - pad).max(0.0) as usize;
        let y0 = (c.y - pad).max(0.0) as usize;
        let x1 = ((c.x + pad).max(0.0) as usize + 1).min(self.width);
        let y1 = ((c.y + pad).max(0.0) as usize + 1).min(self.height);
        if x0 >= x1 || y0 >= y1 || r < 0.5 {
            return;
        }
        self.drawn =
            [self.drawn[0].min(x0), self.drawn[1].min(y0), self.drawn[2].max(x1), self.drawn[3].max(y1)];
        let fill = match s.glyph {
            Glyph::Heart => [rgb(0xFFB3C6), rgb(0xFF7D9C)],
            Glyph::Zed => [rgb(0xCFE2FF), rgb(0x9CBDF6)],
            Glyph::Note => [rgb(0xC4EFC0), rgb(0x8AD0A0)],
            Glyph::Bang => [rgb(0xFFD58A), rgb(0xFFAE70)],
            Glyph::Spark => [rgb(0xFFF3B8), rgb(0xFFD976)],
            Glyph::Bubble => [rgb(0xF2FCFF), rgb(0xA9DDF2)],
            Glyph::Dust => [rgb(0xF3E6DA), rgb(0xD9C2B4)],
            Glyph::Star => [rgb(0xFFF6C4), rgb(0xFFDF94)],
        };
        let ink = match s.glyph {
            Glyph::Bubble => rgb(0x6C9FC4),
            Glyph::Dust => rgb(0xA8876F),
            Glyph::Star => rgb(0xB98F5E),
            _ => rgb(0x4A3452),
        };
        let edge = edge / r;
        for y in y0..y1 {
            for x in x0..x1 {
                let p = (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - c) / r;
                let d = glyph_distance(s.glyph, p);
                let cover = |d: f32| (0.5 - d * r).clamp(0.0, 1.0);
                let outer = cover(d - edge) * s.alpha.clamp(0.0, 1.0);
                if outer <= 0.0 {
                    continue;
                }
                let fill = fill[0].lerp(fill[1], (p.y * 0.6 + 0.5).clamp(0.0, 1.0));
                let colour = ink.lerp(fill, cover(d)) * outer * 255.0;
                let under = self.pixels[y * self.width + x];
                let mut out = 0;
                for (k, v) in [colour.x, colour.y, colour.z, outer * 255.0].into_iter().enumerate() {
                    let u = ((under >> (k * 8)) & 255) as f32;
                    out |= ((v + u * (1.0 - outer)).min(255.0) as u32) << (k * 8);
                }
                self.pixels[y * self.width + x] = out;
            }
        }
    }

    fn set_apart(&mut self) {
        let [x0, y0, x1, y1] = self.drawn.map(|v| v * self.ss);
        for y in y0..y1 {
            let row = self.spot(x0, y)..self.spot(x0, y) + x1 - x0;
            for (c, d) in self.colour[row.clone()].iter_mut().zip(&mut self.depth[row]) {
                if *c & SOLID == WORN {
                    *c |= SOLID;
                    *d += APART;
                }
            }
        }
    }

    fn mesh(
        &mut self,
        mesh: &Mesh,
        bones: &[Affine3A; BONES],
        view: View,
        bias: f32,
        lit: bool,
        shape: impl Fn(Vec3) -> Vec3,
    ) {
        if mesh.vertices.is_empty() {
            return;
        }
        let mut verts = std::mem::take(&mut self.verts);
        verts.clear();
        verts.extend(mesh.vertices.iter().map(|v| {
            let local = Vec3A::from(shape(v.pos));
            let mut p = Vec3A::ZERO;
            let mut n = Vec3A::ZERO;
            for i in 0..3 {
                let w = v.weights[i];
                if w > 0.01 {
                    let m = &bones[v.bones[i] as usize];
                    p += m.transform_point3a(local) * w;
                    n += m.transform_vector3a(v.normal.into()) * w;
                }
            }
            let mut at = project(p.into(), view.scale, view.anchor);
            at.z += (self.snout - at.z) * v.flat + bias;
            let colour =
                if lit { glow(v.colour, Vec3::from(n).normalize_or(Vec3::Z), v.ao) } else { v.colour };
            Projected { at, colour: colour.clamp(Vec3::ZERO, Vec3::ONE) * 254.0 + 0.5 }
        }));
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for v in &verts {
            lo = lo.min(v.at);
            hi = hi.max(v.at);
        }
        let ss = self.ss as f32;
        let cap = |v: f32, max: usize| (v.max(0.0) as usize).min(max);
        self.drawn = [
            self.drawn[0].min(cap(lo.x / ss, self.width)),
            self.drawn[1].min(cap(lo.y / ss, self.height)),
            self.drawn[2].max(cap(hi.x / ss + 1.0, self.width)),
            self.drawn[3].max(cap(hi.y / ss + 1.0, self.height)),
        ];
        for t in &mesh.triangles {
            self.triangle(t.map(|i| verts[i as usize]));
        }
        self.verts = verts;
    }

    fn triangle(&mut self, [a, b, c]: [Projected; 3]) {
        let (w, h) = ((self.width * self.ss) as i32, (self.height * self.ss) as i32);
        let area = (b.at.x - a.at.x) * (c.at.y - a.at.y) - (b.at.y - a.at.y) * (c.at.x - a.at.x);
        if area >= -1e-6 {
            return;
        }
        let lo = a.at.min(b.at).min(c.at);
        let hi = a.at.max(b.at).max(c.at);
        let x0 = ((lo.x - 0.5).ceil() as i32).max(0);
        let x1 = ((hi.x - 0.5).floor() as i32).min(w - 1);
        let y0 = ((lo.y - 0.5).ceil() as i32).max(0);
        let y1 = ((hi.y - 0.5).floor() as i32).min(h - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let tag = self.tag;
        let ink = |wa: f32, wb: f32| tag | pack(a.colour * wa + b.colour * wb + c.colour * (1.0 - wa - wb));
        let inv = area.recip();
        let grad = |p: Vec3, q: Vec3| (-(q.y - p.y) * inv, (q.x - p.x) * inv);
        let (ax, ay) = grad(b.at, c.at);
        let (bx, by) = grad(c.at, a.at);
        let origin = Vec2::new(x0 as f32 + 0.5, y0 as f32 + 0.5);
        let start = |p: Vec3, gx: f32, gy: f32| (origin.x - p.x) * gx + (origin.y - p.y) * gy;
        let (wa_top, wb_top) = (start(b.at, ax, ay), start(c.at, bx, by));
        let dz = a.at.z * ax + b.at.z * bx - c.at.z * (ax + bx);
        let wide = x1 - x0;
        let sides = [(wa_top, ax, ay), (wb_top, bx, by), (1.0 - wa_top - wb_top, -ax - bx, -ay - by)].map(
            |(w, gx, gy)| {
                if wide < TINY || gx == 0.0 { (0.0, 0.0, 0.0) } else { (gx, -w / gx, -gy / gx) }
            },
        );
        for y in y0..=y1 {
            let down = (y - y0) as f32;
            let (wa, wb) = (wa_top + ay * down, wb_top + by * down);
            let z = a.at.z * wa + b.at.z * wb + c.at.z * (1.0 - wa - wb);
            let row = self.spot(x0 as usize, y as usize);
            if wide < TINY {
                for k in 0..=wide {
                    let (i, k) = (row + k as usize, k as f32);
                    let (wa, wb, z) = (wa + ax * k, wb + bx * k, z + dz * k);
                    if wa >= 0.0 && wb >= 0.0 && wa + wb <= 1.0 && z > self.depth[i] {
                        self.depth[i] = z;
                        self.colour[i] = ink(wa, wb);
                    }
                }
                continue;
            }
            let (mut from, mut to) = (0.0f32, wide as f32);
            for (g, cross, lean) in sides {
                let cross = cross + lean * down;
                if g > 0.0 {
                    from = higher(from, cross);
                } else if g < 0.0 {
                    to = lower(to, cross);
                }
            }
            let from = (from + 1.0 - SLACK) as i32;
            let to = (to + 1.0 + SLACK) as i32 - 1;
            if from > to {
                continue;
            }
            let span = row + from as usize..row + to as usize + 1;
            let depth = &mut self.depth[span.clone()];
            let colour = &mut self.colour[span];
            let from = from as f32;
            let z = z + dz * from;
            let first = fixed_point(
                a.colour * (wa + ax * from)
                    + b.colour * (wb + bx * from)
                    + c.colour * (1.0 - wa - wb - (ax + bx) * from),
            );
            let slope = fixed_point(a.colour * ax + b.colour * bx - c.colour * (ax + bx));
            for (k, (d, c)) in depth.iter_mut().zip(colour).enumerate() {
                let k = k as i32;
                let z = z + dz * k as f32;
                let nearer = z > *d;
                let tone = |i: usize| ((first[i] + slope[i] * k) >> 16 & 255) as u32;
                let mixed = tone(0) | tone(1) << 8 | tone(2) << 16 | tag;
                *c = if nearer { mixed } else { *c };
                *d = if nearer { z } else { *d };
            }
        }
    }

    fn resolve(&mut self, shot: &Shot, bones: &[Affine3A; BONES], model: &Model) {
        let ss = self.ss;
        let rim = SOLID | pack(model.ink * 254.0 + 0.5);
        let ink = ink_reach(shot.scale, ss);
        let outer = if shot.outline == Outline::Sticker { halo_reach(ink, ss) } else { ink };
        let pad = outer / ss + 2;
        let b = &model.blueprint;
        let mut pools = [(Vec2::ZERO, Vec2::ZERO, 0.0f32); 3];
        for (pool, bone) in pools.iter_mut().zip([PELVIS, THORAX, HEAD]) {
            let Some(bulk) = b.bulk.iter().find(|l| l.bone == bone) else { continue };
            let p = bones[bone].transform_point3(bulk.centre);
            let lift = (p.z - bulk.centre.z).max(0.0);
            let wide = shot.scale * (bulk.radius.x.max(bulk.radius.y) * 1.25 + 0.03 - lift * 0.08).max(0.05);
            let at = ground_to_screen(p.with_z(0.0)) * shot.scale + self.anchor + self.nudge;
            let near = if bone == HEAD { (0.7 - p.z).max(0.0) } else { 1.0 };
            let above = ((p.z + 0.02) / 0.12).clamp(0.0, 1.0);
            *pool = (at, vec2(wide, wide * PITCH.sin()), (0.62 - lift * 0.55).max(0.12) * near * above);
        }
        let mut lo = Vec2::MAX;
        let mut hi = Vec2::MIN;
        for (at, size, _) in &pools {
            lo = lo.min(*at - *size);
            hi = hi.max(*at + *size);
        }
        let grow = |lo: f32, hi: f32, a: usize, b: usize, max: usize| {
            let lo = if shot.shadow { a.min((lo - 1.0).max(0.0) as usize) } else { a };
            let hi = if shot.shadow { b.max((hi + 2.0).max(0.0) as usize) } else { b };
            (lo.saturating_sub(pad), (hi + pad).min(max))
        };
        let (x0, x1) = grow(lo.x, hi.x, self.drawn[0], self.drawn[2], self.width);
        let (y0, y1) = grow(lo.y, hi.y, self.drawn[1], self.drawn[3], self.height);
        self.drawn = [x0, y0, x1, y1];
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let reach = Reach::new(ink, outer);
        let mut contour = std::mem::take(&mut self.contour);
        contour.fit(((x1 - x0) * ss).div_ceil(reach.cell), ((y1 - y0) * ss).div_ceil(reach.cell), reach);
        self.find_edges(&mut contour, reach, ink, [x0 * ss, y0 * ss]);
        contour.trace(reach, shot.outline != Outline::None);

        let place = |i: usize| {
            let at = ((i * ss) as f32 + ss as f32 * 0.5) / reach.cell as f32 + 0.5;
            (at as usize, at.fract())
        };
        self.across.clear();
        self.across.extend((0..x1 - x0).map(place));
        let unit = reach.cell as f32 / ss as f32;
        let (ink, outer) = (ink as f32 / ss as f32, outer as f32 / ss as f32);
        let sharp = (reach.round * 2 + 1) as f32 * unit;
        let gone = if shot.outline == Outline::None { f32::MAX } else { (outer + 0.5) / unit };
        let mut runs = std::mem::take(&mut self.runs);
        let mut sorted = usize::MAX;
        for y in y0..y1 {
            let (row, down) = place(y - y0);
            if row != sorted {
                sorted = row;
                contour.sort(row, gone, &self.across, &mut runs);
            }
            let [above, below] = contour.around(row);
            let fine = [0, ss - 1]
                .map(|low| self.spot(x0 * ss, y * ss + low))
                .map(|at| &self.colour[at..at + (x1 - x0) * ss]);
            let out = &mut self.pixels[y * self.width + x0..y * self.width + x1];
            for (kind, run) in &runs {
                let out = &mut out[run.clone()];
                if *kind != Kind::Empty && ss == 1 {
                    out.copy_from_slice(&fine[0][run.clone()]);
                } else if *kind != Kind::Empty {
                    let four = fine.map(|f| f[run.start * 2..run.end * 2].as_chunks::<2>().0);
                    for ((o, a), b) in out.iter_mut().zip(four[0]).zip(four[1]) {
                        *o = average([a[0], a[1], b[0], b[1]]);
                    }
                }
                if *kind == Kind::Plain {
                    out.iter_mut().filter(|o| **o >> 24 < 255).for_each(|o| *o = over(*o, rim));
                }
                if *kind != Kind::Edge {
                    continue;
                }
                for (o, (column, right)) in out.iter_mut().zip(&self.across[run.clone()]) {
                    let (a, b) = (above + column, below + column);
                    let mix = |f: &[f32]| {
                        let above = f[a] + (f[a + 1] - f[a]) * right;
                        let below = f[b] + (f[b + 1] - f[b]) * right;
                        above + (below - above) * down
                    };
                    let within = ((mix(&contour.inside) - BITE) * sharp * 1.4 + 0.5).clamp(0.0, 1.0);
                    if shot.outline == Outline::None {
                        *o = fade(*o, within);
                        continue;
                    }
                    let away = mix(&contour.away) * unit;
                    let reached = |edge: f32| (edge + 0.5 - away).clamp(0.0, 1.0);
                    let folded = ((mix(&contour.crease) - 0.5) * sharp + 0.5).clamp(0.0, 1.0);
                    let inked = blend(over(*o, rim), rim, (1.0 - within).max(folded));
                    *o = match shot.outline {
                        Outline::Sticker => fade(blend(HALO, inked, reached(ink)), reached(outer)),
                        _ => fade(inked, reached(ink)),
                    };
                }
            }
        }
        self.contour = contour;
        self.runs = runs;
        if shot.shadow {
            self.shade(&pools, [x0, y0, x1, y1]);
        }
    }

    fn shade(&mut self, pools: &[(Vec2, Vec2, f32); 3], [x0, y0, x1, y1]: [usize; 4]) {
        for y in y0..y1 {
            let row = y * self.width;
            for (o, x) in self.pixels[row + x0..row + x1].iter_mut().zip(x0..) {
                let bare = 255 - (*o >> 24);
                if bare == 0 {
                    continue;
                }
                let at = vec2(x as f32, y as f32) + 0.5;
                let mut light = 1.0;
                for (centre, size, dark) in pools {
                    let ring = 1.0 - ((at - *centre) / *size).length_squared();
                    if ring > 0.0 {
                        light *= 1.0 - dark * ring.min(0.55) * 0.75;
                    }
                }
                let shade = ((1.0 - light).min(0.34) * bare as f32) as u32;
                *o += shade << 24
                    | ((shade * SHADE[0]) >> 8)
                    | ((shade * SHADE[1]) >> 8) << 8
                    | ((shade * SHADE[2]) >> 8) << 16;
            }
        }
    }

    fn find_edges(&mut self, contour: &mut Contour, reach: Reach, ink: usize, [left, top]: [usize; 2]) {
        let ss = self.ss;
        let fold = (ink * 3 / 4).max(1);
        let up = self.stride;
        let share = 255.0 / (reach.cell * reach.cell) as f32;
        let n = (contour.wide * reach.cell).min(self.width * ss - left);
        let [mut solid, mut folded] = std::mem::take(&mut self.sums);
        for y in 0..contour.tall {
            for sum in [&mut solid, &mut folded] {
                sum.clear();
                sum.resize(contour.wide * reach.cell, 0.0);
            }
            for fine in
                (top + y * reach.cell..top + (y + 1) * reach.cell).take_while(|f| *f < self.height * ss)
            {
                let at = self.spot(left, fine);
                let [mine, west, east, north, south] =
                    [at, at - fold, at + fold, at - fold * up, at + fold * up].map(|i| &self.depth[i..i + n]);
                let (solid, folded) = (&mut solid[..n], &mut folded[..n]);
                for i in 0..n {
                    let most = higher(higher(west[i], east[i]), higher(north[i], south[i]));
                    let there = if mine[i] == FAR { 0.0 } else { 1.0 };
                    solid[i] += there;
                    folded[i] += higher(0.0, lower(1.0, (most - mine[i] - 0.05) * 12.5)) * there;
                }
            }
            let at = contour.spot(0, y);
            let rows = [&mut contour.solid, &mut contour.fold];
            for (into, sum) in rows.into_iter().zip([&solid, &folded]) {
                for (o, cell) in into[at..at + contour.wide].iter_mut().zip(sum.chunks_exact(reach.cell)) {
                    *o = (cell.iter().sum::<f32>() * share) as u8;
                }
            }
        }
        self.sums = [solid, folded];
    }
}

fn higher(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

fn lower(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

fn blend(a: u32, b: u32, t: f32) -> u32 {
    if t <= 0.0 {
        return a;
    }
    let t = (t.min(1.0) * 256.0) as u32;
    let mix = |a: u32, b: u32| ((a & 0x00FF_00FF) * (256 - t) + (b & 0x00FF_00FF) * t) >> 8 & 0x00FF_00FF;
    mix(a, b) | mix(a >> 8, b >> 8) << 8
}

fn fade(c: u32, t: f32) -> u32 {
    if t >= 1.0 { c } else { blend(0, c, t) }
}

fn over(top: u32, under: u32) -> u32 {
    let bare = 255 - (top >> 24);
    if bare == 0 { top } else { top + blend(0, under, bare as f32 / 255.0) }
}

fn ink_reach(scale: f32, ss: usize) -> usize {
    ((scale * ss as f32 * INK_WIDTH).round() as usize).max(ss)
}

fn halo_reach(ink: usize, ss: usize) -> usize {
    ink + (ink * 3 / 4).max(ss + 1)
}

fn average(four: [u32; 4]) -> u32 {
    const EVEN: u32 = 0x00FF_00FF;
    const HALF: u32 = 0x0002_0002;
    let low: u32 = four.iter().map(|c| c & EVEN).sum();
    let high: u32 = four.iter().map(|c| (c >> 8) & EVEN).sum();
    (((low + HALF) >> 2) & EVEN) | ((((high + HALF) >> 2) & EVEN) << 8)
}

fn glyph_distance(g: Glyph, p: Vec2) -> f32 {
    let bar = |a: Vec2, b: Vec2, r: f32| {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        p.distance(a + ab * t) - r
    };
    let v = Vec2::new;
    match g {
        Glyph::Heart => bar(v(-0.42, -0.30), v(0.0, 0.42), 0.36).min(bar(v(0.42, -0.30), v(0.0, 0.42), 0.36)),
        Glyph::Zed => bar(v(-0.5, -0.6), v(0.5, -0.6), 0.16)
            .min(bar(v(0.5, -0.6), v(-0.5, 0.6), 0.16))
            .min(bar(v(-0.5, 0.6), v(0.5, 0.6), 0.16)),
        Glyph::Note => bar(v(0.2, -0.75), v(0.2, 0.5), 0.12)
            .min(bar(v(0.2, -0.75), v(0.6, -0.45), 0.13))
            .min(p.distance(v(-0.05, 0.52)) - 0.30),
        Glyph::Bang => bar(v(0.0, -0.75), v(0.0, 0.15), 0.19).min(p.distance(v(0.0, 0.66)) - 0.2),
        Glyph::Spark => {
            let q = p.abs();
            ((q.x + q.y * 3.0).min(q.x * 3.0 + q.y) - 1.0) / 3.2
        }
        Glyph::Bubble => p.length() - 0.62,
        Glyph::Dust => (p.distance(v(-0.30, 0.10)) - 0.42)
            .min(p.distance(v(0.32, 0.12)) - 0.38)
            .min(p.distance(v(0.02, -0.18)) - 0.44),
        Glyph::Star => {
            let slice = TAU / 5.0;
            let turn = (p.x.atan2(-p.y) + slice * 0.5).rem_euclid(slice) - slice * 0.5;
            let q = Vec2::from_angle(turn.abs()) * p.length();
            let (tip, notch) = (v(0.72, 0.0), Vec2::from_angle(slice * 0.5) * 0.40);
            (q - tip).dot(v(notch.y, tip.x - notch.x).normalize()) - 0.16
        }
    }
}

fn pack(c: Vec3) -> u32 {
    let c = c.as_uvec3();
    c.x | (c.y << 8) | (c.z << 16)
}

fn fixed_point(c: Vec3) -> [i32; 3] {
    (c * 65_536.0).as_ivec3().to_array()
}

#[derive(Clone, Copy)]
struct View {
    scale: f32,
    anchor: Vec2,
}

const LIGHT: Vec3 = Vec3::new(-0.392, -0.522, 0.757);
const VIEW: Vec3 = Vec3::new(0.0, -0.867_82, 0.496_88);
const SHADE: [u32; 3] = [74, 58, 104];
const DEPTHS: Vec3 = Vec3::new(0.30, 0.21, 0.27);
const HALO: u32 = 0xFFFF_FCFE;
const INK_WIDTH: f32 = 0.030;
const BITE: f32 = 0.62;

fn ramp(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn glow(c: Vec3, n: Vec3, ao: f32) -> Vec3 {
    let sun = n.dot(LIGHT);
    let cool = c * vec3(0.77, 0.70, 0.88) + vec3(0.020, 0.005, 0.045);
    cool.lerp(c, ramp(-0.60, 0.45, sun) * (0.40 + 0.60 * ao))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use crate::wear::Accessory;

    const SHOT: Shot = Shot { scale: 60.0, outline: Outline::Ink, shadow: true, fine: true };

    #[test]
    fn view_vector_matches_the_camera_pitch() {
        let (s, c) = PITCH.sin_cos();
        assert!(VIEW.distance(vec3(0.0, -c, s)) < 1e-3);
        assert!((LIGHT.length() - 1.0).abs() < 1e-2);
    }

    #[test]
    fn fur_is_matte() {
        for s in Species::ALL {
            for coat in s.blueprint().coats {
                for c in [coat.fur, coat.light, coat.dark, coat.accent].map(crate::anatomy::rgb) {
                    for n in [LIGHT, VIEW, Vec3::Z, Vec3::X, (LIGHT + VIEW).normalize()] {
                        let lit = glow(c, n, 1.0) - c;
                        assert!(lit.max_element() < 0.05, "a {} {} shines by {lit}", coat.name, s.id());
                    }
                }
            }
        }
    }

    #[test]
    fn accessories_are_worn_and_not_grown() {
        for s in [Species::Cat, Species::Duck] {
            let bare = Model::build_at(s, 0, Accessory::None, 0.03);
            for a in Accessory::ALL.into_iter().skip(1) {
                let model = Model::build_at(s, 0, a, 0.03);
                assert!(!model.worn.triangles.is_empty(), "{} is missing", a.id());
                assert_eq!(model.body.triangles, bare.body.triangles, "{} changes {}", a.id(), s.id());
                let mut c = Canvas::default();
                let mut pose = Pose::rest(&model.blueprint);
                c.draw(&model, &pose, &Shot { shadow: false, ..SHOT });
                assert!(c.depth.iter().any(|d| *d > APART * 0.5), "{} has no line around it", a.id());
                pose.sink = 2.4;
                pose.position.z -= pose.sink;
                pose.feet.iter_mut().for_each(|f| f.z -= pose.sink);
                pose.rope = pose.hang(&model.blueprint);
                c.draw(&model, &pose, &Shot { shadow: false, ..SHOT });
                assert!(c.pixels.iter().all(|p| *p == 0), "{} stays behind when {} hides", a.id(), s.id());
            }
        }
    }

    #[test]
    fn no_animal_touches_the_canvas_edge_at_rest() {
        for s in Species::ALL {
            let model = Model::build_at(s, 0, Accessory::PartyHat, 0.03);
            let mut c = Canvas::default();
            c.draw(&model, &Pose::rest(&model.blueprint), &SHOT);
            let solid = |x: usize, y: usize| c.pixels[y * c.width + x] >> 24 > 200;
            assert!((0..c.width).all(|x| !solid(x, 0) && !solid(x, c.height - 1)));
            assert!((0..c.height).all(|y| !solid(0, y) && !solid(c.width - 1, y)));
            assert!(c.pixels.iter().filter(|p| **p >> 24 > 200).count() > 500);
        }
    }

    #[test]
    fn redrawing_leaves_no_trail() {
        let model = Model::build_at(Species::Duck, 0, Accessory::None, 0.03);
        let mut pose = Pose::rest(&model.blueprint);
        let mut used = Canvas::default();
        pose.position.x += 0.3;
        pose.position.z += 0.4;
        used.draw(&model, &pose, &SHOT);
        let mut fresh = Canvas::default();
        for c in [&mut used, &mut fresh] {
            c.draw(&model, &Pose::rest(&model.blueprint), &SHOT);
        }
        assert!(used.pixels == fresh.pixels);
    }

    #[test]
    fn puffs_are_never_cut_off() {
        for glyph in [
            Glyph::Heart,
            Glyph::Zed,
            Glyph::Note,
            Glyph::Bang,
            Glyph::Spark,
            Glyph::Bubble,
            Glyph::Dust,
            Glyph::Star,
        ] {
            for size in [0.01, 0.04, 0.15] {
                let mut c = Canvas::for_scale(120.0);
                c.drawn = [c.width, c.height, 0, 0];
                c.sprite(&Sprite { glyph, at: vec2(0.0, -0.5), size, alpha: 1.0 }, 120.0);
                let [x0, y0, x1, y1] = c.bounds();
                let ink = |x: usize, y: usize| c.pixels[y * c.width + x] >> 24 > 40;
                assert!((x0..x1).all(|x| !ink(x, y0) && !ink(x, y1 - 1)), "{glyph:?} at {size}");
                assert!((y0..y1).all(|y| !ink(x0, y) && !ink(x1 - 1, y)), "{glyph:?} at {size}");
            }
        }
    }

    #[test]
    fn pixels_are_premultiplied() {
        let model = Model::build_at(Species::Fox, 0, Accessory::None, 0.03);
        let mut c = Canvas::default();
        c.draw(&model, &Pose::rest(&model.blueprint), &SHOT);
        for p in &c.pixels {
            let a = p >> 24;
            assert!((p & 255) <= a && ((p >> 8) & 255) <= a && ((p >> 16) & 255) <= a);
        }
    }
}
