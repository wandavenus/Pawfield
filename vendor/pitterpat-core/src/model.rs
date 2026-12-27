use crate::anatomy::*;
use crate::animals::Species;
use crate::den::Den;
use crate::rig::Pose;
use crate::sdf::{Points, Shape, smooth_min};
use crate::wear::Accessory;
use glam::{Vec3, vec2, vec3};
use std::ops::Range;

fn greatest<const N: usize>(of: &[f32]) -> [usize; N] {
    let mut order = [usize::MAX; N];
    for place in 0..N {
        let mut best = usize::MAX;
        for i in (0..of.len()).filter(|i| !order[..place].contains(i)) {
            if best == usize::MAX || of[i] > of[best] {
                best = i;
            }
        }
        order[place] = best;
    }
    order
}

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: Vec3,
    pub normal: Vec3,
    pub colour: Vec3,
    pub ao: f32,
    pub flat: f32,
    pub bones: [u8; 3],
    pub weights: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Eye,
    EyeHappy,
    EyeAsleep,
    Fixed,
    MouthOpen,
    Tongue,
    Throat,
    Prop,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub kind: LayerKind,
    pub bone: usize,
    pub lit: bool,
    pub centre: Vec3,
    pub up: Vec3,
    pub out: Vec3,
    pub mesh: Mesh,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub blueprint: Blueprint,
    pub body: Mesh,
    pub worn: Mesh,
    pub snout: Vec3,
    pub ink: Vec3,
    pub layers: Vec<Layer>,
    pub den: Den,
    pub walls: Option<Mesh>,
}

pub const CELL: f32 = 0.027;
const FINER: f32 = 0.6;
const SNOUT: f32 = 0.17;
const FLAT: f32 = 0.85;
const BLOCK: usize = 4;
const ROW: usize = 8;
const STEEP: f32 = 1.6;

impl Model {
    pub fn build(species: Species, coat: usize, accessory: Accessory) -> Model {
        Model::build_at(species, coat, accessory, CELL)
    }

    pub fn build_at(species: Species, coat: usize, accessory: Accessory, cell: f32) -> Model {
        let blueprint = species.blueprint();
        let coat = blueprint.coats[coat % blueprint.coats.len()];
        let painter = Painter::new(&blueprint, coat);
        let mut parts = blueprint.parts.clone();
        parts.extend(accessory.parts(&blueprint));
        let (skin, extra) = parts.split_at(blueprint.parts.len());
        let mut body = surface(skin, cell);
        finish(&mut body, &parts, 0..skin.len(), &painter);
        let mut worn = Mesh::default();
        let mut from = skin.len();
        for piece in extra.chunk_by(|a, b| a.paint == b.paint) {
            let mut mesh = surface(piece, cell * FINER);
            finish(&mut mesh, &parts, from..from + piece.len(), &painter);
            join(&mut worn, mesh);
            from += piece.len();
        }
        let mut layers = face_layers(&blueprint, &coat);
        layers.extend(prop_layers(species, &blueprint, &coat));
        let meshes = [&mut body, &mut worn].into_iter().chain(layers.iter_mut().map(|l| &mut l.mesh));
        let snout = flatten_snout(&blueprint, meshes);
        let ink = outline_colour(&coat);
        let den = species.habits().den;
        Model { blueprint, body, worn, snout, ink, layers, den, walls: den.walls() }
    }

    pub fn stl(&self, millimetres_tall: f32) -> Vec<u8> {
        let bones = Pose::rest(&self.blueprint).bones(&self.blueprint);
        let solid = |l: &&Layer| matches!(l.kind, LayerKind::Eye | LayerKind::Fixed);
        let meshes =
            [&self.body, &self.worn].into_iter().chain(self.layers.iter().filter(solid).map(|l| &l.mesh));
        let posed: Vec<(Vec<Vec3>, &Mesh)> = meshes
            .map(|m| {
                let place = |v: &Vertex| {
                    let on = |i: usize| bones[usize::from(v.bones[i])].transform_point3(v.pos) * v.weights[i];
                    on(0) + on(1) + on(2)
                };
                (m.vertices.iter().map(place).collect(), m)
            })
            .collect();
        let heights = || posed.iter().flat_map(|(at, _)| at.iter().map(|p| p.z));
        let (low, high) = (heights().fold(f32::MAX, f32::min), heights().fold(f32::MIN, f32::max));
        let scale = millimetres_tall / (high - low).max(1e-3);
        let count: usize = posed.iter().map(|(_, m)| m.triangles.len()).sum();
        let mut out = vec![0u8; 80];
        out.extend((count as u32).to_le_bytes());
        for (at, m) in &posed {
            for t in &m.triangles {
                let [a, b, c] = t.map(|i| (at[i as usize] - Vec3::Z * low) * scale);
                let n = (b - a).cross(c - a).normalize_or_zero();
                for f in [n, a, b, c].iter().flat_map(|v| v.to_array()) {
                    out.extend(f.to_le_bytes());
                }
                out.extend([0, 0]);
            }
        }
        out
    }
}

pub fn field(parts: &[Part], p: Vec3) -> f32 {
    fields(parts, &Points::<1>::new(|_| p))[0]
}

fn fields<const N: usize>(parts: &[Part], p: &Points<N>) -> [f32; N] {
    let mut d = [f32::MAX; N];
    for part in parts {
        let to = part.shape.distances(p);
        for i in 0..N {
            d[i] = smooth_min(d[i], to[i], part.k);
        }
    }
    d
}

fn close(parts: &[Part], far: impl Fn(usize) -> f32, within: f32, near: &mut Vec<Part>) -> f32 {
    let least = (0..parts.len()).fold(f32::MAX, |a, i| a.min(far(i)));
    let blend = parts.iter().fold(0.0f32, |a, q| a.max(q.k));
    let reach = least + blend * 1.25 + within * 2.0;
    near.clear();
    near.extend(parts.iter().enumerate().filter(|(i, _)| far(*i) < reach).map(|(_, q)| *q));
    least - blend * 0.5
}

fn gradient(parts: &[Part], p: Vec3) -> Vec3 {
    const E: f32 = 0.014;
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    let d = fields(parts, &Points::<8>::new(|i| p + AXES[i / 2 % 3] * if i % 2 == 0 { E } else { -E }));
    vec3(d[0] - d[1], d[2] - d[3], d[4] - d[5]).normalize_or(Vec3::Z)
}

fn surface(parts: &[Part], cell: f32) -> Mesh {
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for part in parts {
        let (a, b) = part.shape.bounds();
        lo = lo.min(a);
        hi = hi.max(b);
    }
    lo -= Vec3::splat(cell * 2.5);
    hi += Vec3::splat(cell * 2.5);
    let n = ((hi - lo) / cell).ceil();
    let (nx, ny, nz) = (n.x as usize + 1, n.y as usize + 1, n.z as usize + 1);
    let at = |x: usize, y: usize, z: usize| lo + vec3(x as f32, y as f32, z as f32) * cell;
    let id = |x: usize, y: usize, z: usize| x + nx * (y + ny * z);

    let mut dist = vec![0.0f32; nx * ny * nz];
    let half = vec3((ROW - 1) as f32, (BLOCK - 1) as f32, (BLOCK - 1) as f32) * 0.5 * cell;
    let reach = half.length() * STEEP;
    let mut near = Vec::with_capacity(parts.len());
    for z in (0..nz).step_by(BLOCK) {
        for y in (0..ny).step_by(BLOCK) {
            for x in (0..nx).step_by(ROW) {
                let middle = at(x, y, z) + half;
                let d = close(parts, |i| parts[i].shape.distance(middle), reach, &mut near);
                for z in z..(z + BLOCK).min(nz) {
                    for y in y..(y + BLOCK).min(ny) {
                        let row = if d > reach + cell * 2.0 {
                            [d; ROW]
                        } else {
                            fields(&near, &Points::<ROW>::new(|i| at(x + i, y, z)))
                        };
                        let from = id(x, y, z);
                        let n = ROW.min(nx - x);
                        dist[from..from + n].copy_from_slice(&row[..n]);
                    }
                }
            }
        }
    }

    const CORNERS: [(usize, usize, usize); 8] =
        [(0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0), (0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1)];
    const EDGES: [(usize, usize); 12] =
        [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];

    let mut mesh = Mesh::default();
    let mut index = vec![u32::MAX; nx * ny * nz];
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let d = CORNERS.map(|(a, b, c)| dist[id(x + a, y + b, z + c)]);
                let inside = d.iter().filter(|v| **v < 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let mut sum = Vec3::ZERO;
                let mut hits = 0.0;
                for (a, b) in EDGES {
                    if (d[a] < 0.0) != (d[b] < 0.0) {
                        let (pa, pb) = (CORNERS[a], CORNERS[b]);
                        let pa = at(x + pa.0, y + pa.1, z + pa.2);
                        let pb = at(x + pb.0, y + pb.1, z + pb.2);
                        sum += pa.lerp(pb, d[a] / (d[a] - d[b]));
                        hits += 1.0;
                    }
                }
                index[id(x, y, z)] = mesh.vertices.len() as u32;
                mesh.vertices.push(Vertex {
                    pos: sum / hits,
                    normal: Vec3::Z,
                    colour: Vec3::ONE,
                    ao: 1.0,
                    flat: 0.0,
                    bones: [0; 3],
                    weights: [1.0, 0.0, 0.0],
                });
            }
        }
    }

    let mut quad = |a: u32, b: u32, c: u32, d: u32, flip: bool| {
        if [a, b, c, d].contains(&u32::MAX) {
            return;
        }
        if flip {
            mesh.triangles.extend([[a, c, b], [a, d, c]]);
        } else {
            mesh.triangles.extend([[a, b, c], [a, c, d]]);
        }
    };
    for z in 1..nz - 1 {
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let here = dist[id(x, y, z)] < 0.0;
                if here != (dist[id(x + 1, y, z)] < 0.0) {
                    quad(
                        index[id(x, y - 1, z - 1)],
                        index[id(x, y, z - 1)],
                        index[id(x, y, z)],
                        index[id(x, y - 1, z)],
                        !here,
                    );
                }
                if here != (dist[id(x, y + 1, z)] < 0.0) {
                    quad(
                        index[id(x - 1, y, z - 1)],
                        index[id(x - 1, y, z)],
                        index[id(x, y, z)],
                        index[id(x, y, z - 1)],
                        !here,
                    );
                }
                if here != (dist[id(x, y, z + 1)] < 0.0) {
                    quad(
                        index[id(x - 1, y - 1, z)],
                        index[id(x, y - 1, z)],
                        index[id(x, y, z)],
                        index[id(x - 1, y, z)],
                        !here,
                    );
                }
            }
        }
    }
    mesh
}

fn finish(mesh: &mut Mesh, parts: &[Part], own: Range<usize>, painter: &Painter) {
    let mine = &parts[own.clone()];
    let mut near = Vec::with_capacity(parts.len());
    let spread = |vertices: &[Vertex]| -> Vec<[f32; ROW]> {
        let points = Points::<ROW>::new(|i| vertices[i.min(vertices.len() - 1)].pos);
        parts.iter().map(|p| p.shape.distances(&points)).collect()
    };
    for vertices in mesh.vertices.chunks_mut(ROW) {
        let far = spread(vertices);
        for (i, v) in vertices.iter_mut().enumerate() {
            close(mine, |part| far[own.start + part][i], 0.02 * STEEP, &mut near);
            v.normal = gradient(&near, v.pos);
            v.pos -= v.normal * field(&near, v.pos).clamp(-0.01, 0.01);
        }
        let far = spread(vertices);
        for (i, v) in vertices.iter_mut().enumerate() {
            close(parts, |part| far[part][i], 0.14 * STEEP, &mut near);
            finish_vertex(parts, own.clone(), |part| far[part][i], &near, painter, v);
        }
    }
}

fn finish_vertex(
    parts: &[Part],
    own: Range<usize>,
    far: impl Fn(usize) -> f32,
    near: &[Part],
    painter: &Painter,
    v: &mut Vertex,
) {
    let n = v.normal;
    let nearest = own.clone().fold(own.start, |a, i| if far(i) < far(a) { i } else { a });
    let mut pull = [0.0f32; BONES];
    for (i, part) in parts.iter().enumerate().filter(|(i, _)| *i < own.end) {
        let d = far(i);
        if d < 0.4 {
            pull[part.bone] += (-d.max(-0.02) / 0.022).exp();
        }
    }
    let best = far(nearest);
    if let Paint::Fixed(c) = parts[nearest].paint {
        v.colour = c;
    } else {
        let mut sum = Vec3::ZERO;
        let mut total = 0.0;
        for i in own {
            let d = far(i) - best;
            if d < 0.09 {
                let w = (-d / 0.015).exp();
                sum += painter.colour(&parts[i], v.pos, n) * w;
                total += w;
            }
        }
        v.colour = painter.finish(parts[nearest].bone, sum / total, v.pos, n);
    }

    let rigid = matches!(parts[nearest].bone, HEAD | EAR_L | EAR_R)
        && matches!(parts[nearest].paint, Paint::Fixed(_));
    if rigid {
        v.bones = [parts[nearest].bone as u8; 3];
        v.weights = [1.0, 0.0, 0.0];
    } else {
        let order: [usize; 3] = greatest(&pull);
        let sum: f32 = order.iter().map(|b| pull[*b]).sum();
        for i in 0..3 {
            v.bones[i] = order[i] as u8;
            v.weights[i] = pull[order[i]] / sum;
        }
    }

    const STEP: f32 = 0.028;
    let out = fields(near, &Points::<8>::new(|i| v.pos + n * STEP * (i + 1) as f32));
    let mut occlusion = 0.0;
    let mut weight = 1.0;
    for (i, d) in out.iter().take(5).enumerate() {
        occlusion += (STEP * (i + 1) as f32 - d).max(0.0) * weight;
        weight *= 0.72;
    }
    v.ao = (1.0 - occlusion * 3.2).clamp(0.25, 1.0);
}

struct InnerEar {
    base: Vec3,
    tip: Vec3,
    wide: f32,
    front: Vec3,
}

struct Painter {
    pattern: Pattern,
    tones: [Vec3; 4],
    centre: Vec3,
    head: Vec3,
    head_r: Vec3,
    neck: Vec3,
    top: f32,
    eyes: [Vec3; 2],
    cheeks: [Vec3; 2],
    ears: Vec<InnerEar>,
    tail: [Vec3; 2],
    biped: bool,
    shell: [Vec3; 2],
}

pub const SCUTES: [Vec3; 11] = [
    vec3(0.68, 0.0, 0.73),
    vec3(0.0, 0.0, 1.0),
    vec3(-0.68, 0.0, 0.73),
    vec3(0.80, 0.50, 0.33),
    vec3(0.29, 0.80, 0.53),
    vec3(-0.29, 0.80, 0.53),
    vec3(-0.80, 0.50, 0.33),
    vec3(0.80, -0.50, 0.33),
    vec3(0.29, -0.80, 0.53),
    vec3(-0.29, -0.80, 0.53),
    vec3(-0.80, -0.50, 0.33),
];

const FUR: usize = 0;
const LIGHT: usize = 1;
const DARK: usize = 2;
const ACCENT: usize = 3;
const BLUSH: u32 = 0xFF9FB0;

fn step(edge: f32, soft: f32, x: f32) -> f32 {
    let t = ((x - edge) / soft * 0.5 + 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn outline_colour(coat: &Coat) -> Vec3 {
    rgb(0x3A2742).lerp(rgb(coat.dark) * vec3(0.52, 0.44, 0.50), 0.62)
}

impl Painter {
    fn new(b: &Blueprint, coat: Coat) -> Painter {
        let ears = b.parts.iter().filter_map(|p| match p.shape {
            Shape::Cone { a, b, ra, flat, squash, .. } if matches!(p.bone, EAR_L | EAR_R) && squash < 0.9 => {
                Some(InnerEar { base: a, tip: b, wide: ra, front: flat * flat.x.signum() })
            }
            _ => None,
        });
        Painter {
            pattern: coat.pattern,
            tones: [coat.fur, coat.light, coat.dark, coat.accent].map(rgb),
            centre: b.centre,
            head: b.head_centre,
            head_r: b.head_radius,
            neck: b.spine.neck,
            top: b.bulk.iter().filter(|l| l.bone < NECK).fold(0.1, |a, l| a.max(l.centre.z + l.radius.z)),
            eyes: [1.0, -1.0].map(|s| on_head(b, b.face.eye_az * s, b.face.eye_el).0),
            cheeks: [1.0, -1.0].map(|s| on_head(b, b.face.cheek.x * s, b.face.cheek.y).0),
            ears: ears.collect(),
            tail: [b.tail[0], b.tail[TAIL_LINKS]],
            biped: b.biped(),
            shell: b
                .bulk
                .iter()
                .find(|l| l.bone == LUMBAR)
                .map_or([b.centre, Vec3::splat(0.1)], |l| [l.centre, l.radius]),
        }
    }

    fn colour(&self, part: &Part, p: Vec3, n: Vec3) -> Vec3 {
        match part.paint {
            Paint::Light => self.tones[LIGHT].lerp(self.tones[FUR], 0.10),
            Paint::Dark => self.tones[DARK],
            Paint::Accent => self.tones[ACCENT],
            Paint::Quill => self.quill(&part.shape, p),
            _ => self.fur_at(part.bone, p, n),
        }
    }

    fn quill(&self, shape: &Shape, p: Vec3) -> Vec3 {
        let Shape::Cone { a, b, .. } = *shape else {
            return self.tones[DARK];
        };
        let t = (p - a).dot(b - a) / a.distance_squared(b);
        self.tones[DARK].lerp(self.tones[ACCENT], step(0.75, 0.55, t))
    }

    fn finish(&self, bone: usize, colour: Vec3, p: Vec3, n: Vec3) -> Vec3 {
        let mut c = colour;
        let torso = bone < NECK;
        if torso {
            let height = (p.z / self.top).clamp(0.0, 1.0);
            c = c.lerp(c * c, 0.30 * step(0.72, 0.30, height) * n.z.max(0.0));
            c = c.lerp(self.tones[LIGHT], 0.16 * step(0.35, 0.35, 1.0 - height));
        }
        if matches!(bone, HEAD | NECK | JAW) {
            let local = (p - self.head) / self.head_r;
            c = c.lerp(c * c, 0.22 * step(0.65, 0.45, local.z));
            let near = self.cheeks.iter().map(|k| k.distance_squared(p)).fold(f32::MAX, f32::min);
            c = c.lerp(rgb(BLUSH), 0.62 * (-near / (0.047 * 0.047)).exp());
        }
        for ear in &self.ears {
            if !matches!(bone, EAR_L | EAR_R) || ear.base.y * p.y < 0.0 {
                continue;
            }
            let along = ear.tip - ear.base;
            let t = (p - ear.base).dot(along) / along.length_squared();
            let off = p - ear.base - along * t;
            let off = off - ear.front * off.dot(ear.front);
            let wide = ear.wide * (0.80 - 0.42 * t.clamp(0.0, 1.0));
            let inside = 1.0 - step(wide * 0.72, wide * 0.34, off.length());
            let end = 1.0 - step(0.86, 0.14, t);
            let front = step(0.30, 0.22, n.dot(ear.front));
            let pink = rgb(BLUSH).lerp(rgb(0xFFD3D6), t.clamp(0.0, 1.0) * 0.75);
            c = c.lerp(pink, inside * end * front * 0.88);
        }
        c
    }

    fn fur_at(&self, bone: usize, p: Vec3, n: Vec3) -> Vec3 {
        let [fur, light, dark, accent] = self.tones;
        let head = matches!(bone, HEAD | JAW);
        let ear = matches!(bone, EAR_L | EAR_R);
        let tail = (TAIL..TAIL + TAIL_LINKS).contains(&bone);
        let limb = bone >= LIMBS;
        let leg = limb && !(self.biped && bone < LIMBS + LIMB_BONES * 2);
        let wing = limb && !leg;
        let torso = bone <= NECK;
        let local = (p - self.head) / self.head_r;
        let along = ((self.tail[0] - p).length() / (self.tail[0] - self.tail[1]).length().max(0.05)).min(1.2);
        let belly = if torso {
            let down = if self.biped { n.x * 0.9 - n.z * 0.25 } else { -n.z * 0.85 + n.x * 0.45 };
            step(0.34, 0.34, down)
        } else {
            0.0
        };
        let sock = |high: f32| if leg { 1.0 - step(high, 0.045, p.z) } else { 0.0 };
        let near_eye = self.eyes[0].distance(p).min(self.eyes[1].distance(p));
        let muzzle = if head { step(0.30, 0.30, -local.z) * step(0.0, 0.4, local.x) } else { 0.0 };

        match self.pattern {
            Pattern::Plain => fur.lerp(light, belly * 0.8).lerp(dark, if wing { 0.6 } else { 0.0 }),
            Pattern::Countershade => fur.lerp(light, belly.max(muzzle * 0.7)).lerp(dark, 0.35 * sock(0.05)),
            Pattern::Tabby => {
                let stripe = if head {
                    step(0.10, 0.7, (p.y * 62.0).cos())
                        * step(0.62, 0.16, local.z)
                        * step(0.0, 0.03, 0.125 - p.y.abs())
                        * step(-0.1, 0.3, local.x)
                } else if tail {
                    step(0.15, 0.6, (along * 17.0).cos()) * step(0.25, 0.1, along)
                } else if bone < NECK {
                    step(0.25, 0.6, ((p.x - 0.03) * 52.0).cos()) * step(0.45, 0.3, n.z.max(n.y.abs() * 0.8))
                } else {
                    0.0
                };
                let tip = if tail { step(0.90, 0.08, along) } else { 0.0 };
                fur.lerp(light, belly.max(muzzle * 0.8).max(sock(0.045) * 0.8))
                    .lerp(dark, (stripe * 0.8).max(tip))
            }
            Pattern::Patches => {
                let round = |c: Vec3, r: f32| 1.0 - step(r, 0.035, c.distance(p));
                let brow = self.head + self.head_r * vec3(0.15, 0.80, 0.62);
                let other = self.head + self.head_r * vec3(-0.2, -0.80, 0.75);
                let saddle = self.centre + vec3(-0.10, -0.09, 0.10);
                let flank = self.centre + vec3(0.13, 0.12, 0.05);
                let a = if head || (ear && p.y > 0.0) { round(brow, 0.165) } else { 0.0 };
                let b = if head || (ear && p.y < 0.0) { round(other, 0.150) } else { 0.0 };
                let back = if torso || leg { round(saddle, 0.140) } else { 0.0 };
                let side = if torso { round(flank, 0.105) } else { 0.0 };
                fur.lerp(accent, a.max(side))
                    .lerp(dark, b.max(back).max(if tail { step(0.35, 0.1, along) } else { 0.0 }))
            }
            Pattern::Tuxedo => {
                let bib = if torso {
                    step(0.30, 0.2, n.x) * step(0.0, 0.05, self.neck.z + 0.05 - p.z)
                } else {
                    0.0
                };
                let blaze = if head {
                    step(0.0, 0.06, 0.10 + 0.42 * (-local.z + 0.18).max(0.0) - local.y.abs())
                        * step(0.0, 0.3, local.x)
                } else {
                    0.0
                };
                let tip = if tail { step(0.86, 0.07, along) } else { 0.0 };
                fur.lerp(light, belly.max(bib).max(sock(0.085)).max(blaze).max(tip))
            }
            Pattern::Points if self.biped => {
                let green = rgb(0x7FC2A2);
                let band = 1.0 - step(0.020, 0.018, (p.z - self.neck.z - 0.065).abs());
                let hood = if head {
                    1.0
                } else if bone == NECK {
                    step(self.neck.z + 0.06, 0.03, p.z)
                } else {
                    0.0
                };
                let white = if bone == NECK { band } else { 0.0 };
                let speculum = if wing { step(0.31, 0.03, p.y.abs()) * 0.8 } else { 0.0 };
                fur.lerp(light, belly)
                    .lerp(green, hood)
                    .lerp(rgb(0xFFFFFF), white)
                    .lerp(rgb(0x8FA8E8), speculum)
            }
            Pattern::Points => {
                let mask = if head {
                    1.0 - step(0.62, 0.30, ((local - vec3(1.0, 0.0, -0.22)) * vec3(0.6, 1.0, 1.0)).length())
                } else if ear {
                    1.0
                } else if tail {
                    step(0.25, 0.25, along)
                } else {
                    sock(0.10)
                };
                fur.lerp(light, belly).lerp(dark, mask * 0.92)
            }
            Pattern::Socks => fur.lerp(light, belly),
            Pattern::Wolf => {
                let saddle = if bone < NECK { step(0.40, 0.34, n.z) } else { 0.0 };
                let cap = if head { step(0.30, 0.30, local.z) } else { 0.0 };
                let nose = if head { step(0.92, 0.2, local.x) * step(-0.24, 0.10, local.z) } else { 0.0 };
                let tip = if tail { step(0.72, 0.14, along) } else { 0.0 };
                let brow = if head {
                    let d = self.eyes.map(|e| (e + vec3(-0.012, -0.018 * e.y.signum(), 0.082)).distance(p));
                    1.0 - step(0.026, 0.022, d[0].min(d[1]))
                } else {
                    0.0
                };
                fur.lerp(light, belly)
                    .lerp(
                        dark,
                        (saddle * 0.75).max(cap * 0.7).max(tip * 0.9).max(nose * 0.6).max(if ear {
                            0.55
                        } else {
                            0.0
                        }),
                    )
                    .lerp(light, brow)
            }
            Pattern::Panda => {
                let patch = if head {
                    let d = self.eyes.map(|e| {
                        let q = p - e - vec3(0.0, 0.012 * e.y.signum(), -0.014);
                        vec2(q.y - q.z * -0.45 * e.y.signum(), q.z * 0.86).length().max(q.length() * 0.7)
                    });
                    1.0 - step(0.088, 0.014, d[0].min(d[1]))
                } else if torso {
                    step(0.045, 0.03, p.x)
                        * step(-0.02, 0.05, 0.19 - p.x + (p.z - 0.3) * 0.2)
                        * if bone == NECK { 0.0 } else { 1.0 }
                } else {
                    0.0
                };
                fur.lerp(dark, patch.max(if leg { 1.0 } else { 0.0 }))
            }
            Pattern::Spots => {
                let dots = [
                    (-0.10, 0.075, 0.034),
                    (-0.03, -0.060, 0.040),
                    (-0.17, -0.035, 0.030),
                    (0.05, 0.050, 0.026),
                    (-0.21, 0.040, 0.022),
                ]
                .map(|(x, y, r)| (p - self.centre - vec3(x, y, 0.0)).truncate().length() - r);
                let crown = [(0.02, 0.10, 0.030), (-0.05, -0.05, 0.036), (0.07, -0.13, 0.022)]
                    .map(|(x, y, r)| (p - self.head - vec3(x, y, 0.0)).truncate().length() - r);
                let near = |d: &[f32]| 1.0 - step(0.0, 0.016, d.iter().fold(f32::MAX, |a, d| a.min(*d)));
                let top = if n.z < 0.1 {
                    0.0
                } else if bone < NECK {
                    near(&dots)
                } else if head {
                    near(&crown)
                } else {
                    0.0
                };
                fur.lerp(light, belly.max(muzzle * 0.7)).lerp(dark, top * 0.75)
            }
            Pattern::Chick => {
                let warm = if head { step(0.45, 0.5, local.z) } else { 0.0 };
                fur.lerp(light, belly).lerp(
                    dark,
                    (warm * 0.45).max(if wing { 0.9 } else { 0.0 }).max(if tail { 0.6 } else { 0.0 }),
                )
            }
            Pattern::Bib => {
                let under = if torso { step(0.16, 0.16, n.x * 0.55 - n.z * 0.90) } else { 0.0 };
                let jowl = if head { step(0.20, 0.11, local.x.max(0.0) * 0.10 - local.z) } else { 0.0 };
                fur.lerp(light, under.max(jowl).max(sock(0.040)))
            }
            Pattern::Bandit => {
                let out = (p.y / self.eyes[0].y).abs();
                let tall = 0.024 + 0.024 * step(0.55, 0.50, out);
                let level = p.z - self.eyes[0].z - 0.004 + 0.045 * (out - 0.8).max(0.0);
                let band = if head { 1.0 - step(tall, 0.022, level.abs()) } else { 0.0 };
                let face = if head { step(0.26, 0.20, local.x - local.z.max(0.0) * 0.55) } else { 0.0 };
                let shade = if bone < NECK { step(0.55, 0.50, n.z) * 0.25 } else { 0.0 };
                let sleeve = if leg { 0.9 * (1.0 - step(0.150, 0.080, p.z)) } else { 0.0 };
                let brush = if tail { step(0.10, 0.25, along) } else { 0.0 };
                fur.lerp(light, face.max(belly * 0.6))
                    .lerp(dark, (band * step(-0.2, 0.3, local.x)).max(shade).max(sleeve).max(brush))
            }
            Pattern::Robin => {
                let heart = self.head + self.head_r * vec3(0.78, 0.0, -0.80);
                let bib = if head || torso { 1.0 - step(0.215, 0.030, heart.distance(p)) } else { 0.0 };
                fur.lerp(light, belly).lerp(dark, if wing { 0.7 } else { 0.0 }).lerp(rgb(0xF9A98A), bib)
            }
            Pattern::Cap => {
                let face = if head { step(-0.42, 0.10, local.z) } else { 0.0 };
                let crown = if head { step(0.42, 0.10, local.z) } else { 0.0 };
                let line = self.eyes[0].z - 0.10 * (local.x - 0.6).min(0.0);
                let stripe = if head { 1.0 - step(0.018, 0.018, (p.z - line).abs()) } else { 0.0 };
                fur.lerp(light, face)
                    .lerp(rgb(0x9CC8F2), crown.max(if wing { 1.0 } else { 0.0 }))
                    .lerp(dark, stripe * 0.85)
            }
            Pattern::Brow => {
                let across = (local.y.abs() - 0.52).abs();
                let brow =
                    if head { (1.0 - step(0.19, 0.08, across)) * step(0.24, 0.10, local.z) } else { 0.0 };
                let flank = if torso { step(0.62, 0.30, n.y.abs()) * step(0.2, 0.3, 0.5 - n.x) } else { 0.0 };
                fur.lerp(rgb(0xF5BECB), flank * 0.8).lerp(dark, brow.max(if wing { 0.85 } else { 0.0 }) * 0.9)
            }
            Pattern::Hood => {
                let hood = if head { 1.0 } else { 0.0 };
                let spot = self.cheeks.iter().map(|k| k.distance(p)).fold(f32::MAX, f32::min);
                let spot = if head { 1.0 - step(0.040, 0.012, spot) } else { 0.0 };
                let tips = if wing { step(0.225, 0.035, p.y.abs()) } else { 0.0 };
                fur.lerp(light, hood).lerp(accent, spot * 0.75).lerp(dark, tips)
            }
            Pattern::Hooded => {
                let stripe = step(0.0, 0.030, 0.050 - p.y.abs()) * step(0.35, 0.3, n.z);
                let hood = step(self.neck.x - 0.045, 0.045, p.x - (0.10 - n.z * 0.05).max(0.0));
                let worn = match bone {
                    _ if head || ear => 1.0,
                    NECK => 0.35 + 0.65 * hood,
                    _ if torso => hood.max(stripe),
                    _ => 0.0,
                };
                light.lerp(fur, worn)
            }
            Pattern::Leopard => {
                let near = |dots: &[(f32, f32, f32)], from: Vec3| {
                    let d =
                        dots.iter().map(|(x, y, r)| (p - from - vec3(*x, *y, 0.0)).truncate().length() - r);
                    1.0 - step(0.0, 0.014, d.fold(f32::MAX, f32::min))
                };
                let back = [
                    (0.13, 0.055, 0.026),
                    (0.12, -0.060, 0.022),
                    (0.05, 0.005, 0.030),
                    (-0.01, 0.090, 0.026),
                    (-0.02, -0.085, 0.030),
                    (-0.09, 0.015, 0.030),
                    (-0.15, -0.060, 0.022),
                    (-0.15, 0.075, 0.022),
                ];
                let crown = [
                    (0.00, 0.060, 0.028),
                    (-0.02, -0.065, 0.024),
                    (-0.10, 0.010, 0.030),
                    (0.085, -0.020, 0.024),
                    (0.075, 0.085, 0.018),
                    (-0.07, 0.140, 0.024),
                    (-0.08, -0.145, 0.028),
                ];
                let spot = if n.z < 0.1 {
                    0.0
                } else if bone < NECK {
                    near(&back, self.centre)
                } else if head {
                    near(&crown, self.head)
                } else {
                    0.0
                };
                let band = if tail { step(0.1, 0.5, (along * 15.0 - 1.4).cos()) } else { 0.0 };
                fur.lerp(light, belly.max(muzzle * 0.8).max(if tail { 0.45 * (1.0 - band) } else { 0.0 }))
                    .lerp(accent, sock(0.030) * 0.8)
                    .lerp(dark, spot.max(band * 0.85))
            }
            Pattern::Saddles => {
                let every = |gap: f32| ((p.x / gap).rem_euclid(1.0) - 0.5).abs() * gap;
                let saddle = if bone < NECK {
                    (1.0 - step(0.048, 0.018, every(0.125) + p.y.abs() * 0.55)) * step(0.2, 0.3, n.z)
                } else {
                    0.0
                };
                let band = if tail { step(0.2, 0.5, (along * 26.0).cos()) } else { 0.0 };
                let cap = if head { step(0.45, 0.35, local.z) * step(0.1, 0.3, 0.55 - local.x) } else { 0.0 };
                fur.lerp(light, belly.max(muzzle * 0.8))
                    .lerp(accent, cap * 0.7)
                    .lerp(dark, saddle.max(band * 0.85))
            }
            Pattern::Scutes if bone < NECK => {
                let at = (p - self.shell[0]) / self.shell[1];
                let mut far = SCUTES.map(|s| s.normalize().distance(at));
                far.sort_by(f32::total_cmp);
                let groove = 1.0 - step(0.095, 0.060, far[1] - far[0]);
                let middle = 1.0 - step(0.15, 0.12, far[0]);
                let under = step(0.55, 0.2, -at.z);
                accent.lerp(light, middle * 0.45).lerp(dark, groove).lerp(light, under)
            }
            Pattern::Scutes => fur.lerp(light, muzzle * 0.6),
            Pattern::Holstein => {
                let q = p + vec3((p.z * 31.0).sin(), (p.x * 27.0).sin(), (p.y * 29.0).sin()) * 0.012;
                let islands = [
                    (0.15, 0.13, 0.05, 0.105),
                    (-0.09, 0.15, 0.01, 0.095),
                    (-0.20, 0.03, 0.12, 0.085),
                    (0.05, -0.12, 0.10, 0.120),
                    (-0.19, -0.15, -0.02, 0.095),
                    (0.17, -0.15, 0.02, 0.080),
                ]
                .map(|(x, y, z, r)| (q - self.centre - vec3(x, y, z)).length() - r);
                let brow = [(1.0f32, 0.66), (-1.0, 0.74)].map(|(s, r)| {
                    let from = (q - self.head) / self.head_r - vec3(-0.15, 0.86 * s, 0.62);
                    from.length() - r
                });
                let near =
                    |d: &[f32], soft: f32| 1.0 - step(0.0, soft, d.iter().fold(f32::MAX, |a, d| a.min(*d)));
                let patch = if head {
                    near(&brow, 0.07)
                } else if ear {
                    1.0
                } else if torso || leg {
                    near(&islands, 0.012)
                } else {
                    0.0
                };
                fur.lerp(light, belly * 0.6).lerp(dark, patch)
            }
            Pattern::Fleece => {
                let bare = if head || ear || leg && p.z < self.centre.z * 0.5 { 1.0 } else { 0.0 };
                fur.lerp(light, belly * 0.4).lerp(accent, bare)
            }
            Pattern::Blaze => {
                let wide = 0.16 + 0.16 * step(0.35, 0.3, local.z);
                let blaze = if head {
                    step(0.0, 0.07, wide - local.y.abs()) * step(0.45, 0.25, local.x)
                } else {
                    0.0
                };
                fur.lerp(light, (belly * 0.35).max(blaze).max(sock(0.125)))
            }
            Pattern::Cross => {
                let stripe = step(0.0, 0.014, 0.026 - p.y.abs()) * step(0.35, 0.3, n.z);
                let shoulder = step(0.0, 0.014, 0.024 - (p.x - self.neck.x + 0.075).abs())
                    * step(self.centre.z - 0.06, 0.05, p.z);
                let back = if bone < NECK { stripe.max(shoulder) } else { 0.0 };
                let ring = if head { 1.0 - step(0.056, 0.020, near_eye) } else { 0.0 };
                let nose = if head { step(0.98, 0.18, local.x) } else { 0.0 };
                fur.lerp(light, belly.max(ring).max(nose)).lerp(dark, back * 0.85)
            }
            Pattern::Belt => {
                let band = step(0.0, 0.016, 0.085 - (p.x - self.neck.x + 0.10).abs());
                let sleeve = leg && bone < LIMBS + LIMB_BONES * 2;
                let belt = if bone < NECK {
                    band
                } else if sleeve {
                    1.0
                } else {
                    0.0
                };
                fur.lerp(light, belt)
            }
            Pattern::Mask if self.biped => {
                let face = if head {
                    let round = 1.0 - step(0.098, 0.028, near_eye);
                    let chin = step(0.20, 0.16, -local.z) * step(0.10, 0.16, local.x);
                    round.max(chin)
                } else {
                    0.0
                };
                let front = if torso { step(0.30, 0.14, n.x) } else { 0.0 };
                let under = if wing { step(0.0, 0.3, -n.z) * 0.8 } else { 0.0 };
                let cap = if head || wing { 0.75 } else { 0.0 };
                fur.lerp(dark, cap).lerp(light, face.max(front).max(under))
            }
            Pattern::Mask => {
                let brow = if head {
                    let d = self.eyes.map(|e| (e + vec3(-0.012, -0.016 * e.y.signum(), 0.082)).distance(p));
                    1.0 - step(0.026, 0.020, d[0].min(d[1]))
                } else {
                    0.0
                };
                let tip = if tail { step(0.0, 0.5, -n.z) * 0.8 } else { 0.0 };
                fur.lerp(light, belly.max(sock(0.07)).max(brow).max(muzzle).max(tip))
            }
        }
    }
}

fn flatten_snout<'a>(b: &Blueprint, meshes: impl Iterator<Item = &'a mut Mesh>) -> Vec3 {
    if b.face.nose_size == Vec3::ZERO {
        return b.head_centre;
    }
    let (nose, _) = on_head(b, 0.0, b.face.nose_el);
    for v in meshes.flat_map(|m| &mut m.vertices) {
        let on_head: f32 =
            v.bones.iter().zip(v.weights).filter(|(bone, _)| **bone == HEAD as u8).map(|(_, w)| w).sum();
        v.flat = FLAT * on_head * step(SNOUT, SNOUT * -0.7, v.pos.distance(nose));
    }
    b.head_centre + (nose - b.head_centre).normalize() * b.head_radius.x
}

pub fn on_head(b: &Blueprint, az: f32, el: f32) -> (Vec3, Vec3) {
    let parts: Vec<Part> = b.parts.iter().filter(|p| p.bone == HEAD).copied().collect();
    let (az, el) = (az.to_radians(), el.to_radians());
    let dir = vec3(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
    let mut t = 0.9;
    for _ in 0..60 {
        let d = field(&parts, b.head_centre + dir * t);
        if d < 0.0008 {
            break;
        }
        t -= d * 0.8;
    }
    let p = b.head_centre + dir * t;
    (p, gradient(&parts, p))
}

const AROUND: usize = 24;

fn lathe(rings: usize, colour: Vec3, place: impl Fn(usize, f32) -> Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    for v in 0..rings {
        for u in 0..AROUND {
            let at = place(v, std::f32::consts::TAU * u as f32 / AROUND as f32);
            mesh.vertices.push(head_vertex(at, Vec3::Z, colour));
        }
    }
    for v in 0..rings - 1 {
        for u in 0..AROUND {
            let a = (v * AROUND + u) as u32;
            let b = (v * AROUND + (u + 1) % AROUND) as u32;
            let (c, d) = (a + AROUND as u32, b + AROUND as u32);
            mesh.triangles.extend([[a, c, b], [b, c, d]]);
        }
    }
    let mut normals = vec![Vec3::ZERO; mesh.vertices.len()];
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| mesh.vertices[i as usize].pos);
        t.iter().for_each(|i| normals[*i as usize] += (b - a).cross(c - a));
    }
    for (v, n) in mesh.vertices.iter_mut().zip(normals) {
        v.normal = n.normalize_or(Vec3::Z);
    }
    mesh
}

fn blob(centre: Vec3, axes: [Vec3; 3], colour: Vec3) -> Mesh {
    const RINGS: usize = 11;
    lathe(RINGS, colour, |v, phi| {
        let (s, c) = (std::f32::consts::PI * v as f32 / (RINGS - 1) as f32).sin_cos();
        centre + axes[0] * c + axes[1] * (s * phi.cos()) + axes[2] * (s * phi.sin())
    })
}

struct Skin<'a> {
    parts: &'a [Part],
    at: Vec3,
    out: Vec3,
}

impl Skin<'_> {
    fn touch(&self, offset: Vec3) -> Vec3 {
        let mut p = self.at + offset + self.out * 0.08;
        for _ in 0..24 {
            let d = field(self.parts, p);
            if d < 0.0004 || (p - self.at).dot(self.out) < -0.12 {
                break;
            }
            p -= self.out * d * 0.85;
        }
        p
    }

    fn sticker(&self, [wide, tall]: [Vec3; 2], lift: f32, colour: Vec3) -> Mesh {
        const RINGS: usize = 11;
        const SUNK: f32 = -0.012;
        lathe(RINGS, colour, |v, phi| {
            let (s, c) = (std::f32::consts::PI * v as f32 / (RINGS - 1) as f32).sin_cos();
            let on = self.touch(wide * (s * phi.cos()) + tall * (s * phi.sin()));
            on + self.out * if c < -0.01 { SUNK } else { lift * (0.6 + 0.4 * c) }
        })
    }
}

fn head_vertex(pos: Vec3, normal: Vec3, colour: Vec3) -> Vertex {
    Vertex { pos, normal, colour, ao: 1.0, flat: 0.0, bones: [HEAD as u8; 3], weights: [1.0, 0.0, 0.0] }
}

fn tube(points: &[Vec3], radius: f32, colour: Vec3) -> Mesh {
    const CAP: usize = 4;
    let last = points.len() - 1;
    let whole = (points[last] - points[0]).normalize_or(Vec3::X);
    let across = if whole.x.abs() > 0.8 { Vec3::Z } else { Vec3::X };
    lathe(points.len() + CAP * 2, colour, |v, phi| {
        let from_end = (v.max(CAP) - CAP).min(last);
        let i = last - from_end;
        let along = (points[(i + 1).min(last)] - points[i.saturating_sub(1)]).normalize_or(whole);
        let bend = std::f32::consts::FRAC_PI_2 / CAP as f32;
        let tilt =
            if v < CAP { (CAP - v) as f32 * bend } else { -(v.saturating_sub(CAP + last) as f32) * bend };
        let side = across.cross(along).normalize_or(Vec3::Y);
        let up = along.cross(side);
        points[i] + along * radius * tilt.sin() + (side * phi.cos() + up * phi.sin()) * radius * tilt.cos()
    })
}

fn join(a: &mut Mesh, b: Mesh) {
    let base = a.vertices.len() as u32;
    a.vertices.extend(b.vertices);
    a.triangles.extend(b.triangles.into_iter().map(|t| t.map(|i| i + base)));
}

fn luminance(c: Vec3) -> f32 {
    c.dot(vec3(0.3, 0.6, 0.1))
}

fn face_layers(b: &Blueprint, coat: &Coat) -> Vec<Layer> {
    let f = b.face;
    let mut layers = Vec::new();
    let around_eye = rgb(match coat.pattern {
        Pattern::Panda => coat.dark,
        Pattern::Fleece => coat.accent,
        _ => coat.fur,
    });
    let bright = |c: Vec3| luminance(c) > 0.42;
    let ink = outline_colour(coat) * 0.85;
    let lid = if bright(around_eye) { ink } else { rgb(0xFFF3EC) };
    let iris = if luminance(around_eye) < 0.25 { rgb(0xF3D36B) } else { lid };
    let layer = |kind, centre, up, out, mesh| Layer { kind, bone: HEAD, lit: false, centre, up, out, mesh };

    let head: Vec<Part> = b.parts.iter().filter(|p| p.bone == HEAD).copied().collect();
    for side in [1.0f32, -1.0] {
        let (p, n) = on_head(b, f.eye_az * side, f.eye_el);
        let t = Vec3::Z.cross(n).normalize();
        let u = n.cross(t);
        let skin = Skin { parts: &head, at: p, out: n };
        let (wide, tall) = (f.eye_size.x, f.eye_size.y);
        let eye = skin.sticker([t * wide, u * tall], 0.006, iris);
        layers.push(layer(LayerKind::Eye, p, u, n, eye));
        for (kind, sign) in [(LayerKind::EyeHappy, 1.0), (LayerKind::EyeAsleep, -1.0)] {
            let points: Vec<Vec3> = (0..=12)
                .map(|i| {
                    let x = i as f32 / 6.0 - 1.0;
                    let lift = (0.5 - x * x) * sign;
                    skin.touch(t * x * wide * 1.45 + u * lift * tall * 0.85) + n * 0.004
                })
                .collect();
            layers.push(layer(kind, p, u, n, tube(&points, 0.0135, lid)));
        }
    }

    if f.nose_size.x > 0.0 {
        let (p, n) = on_head(b, 0.0, f.nose_el);
        let u = n.cross(Vec3::Y).normalize();
        let pink = f.nose_size.y < 0.020;
        let colour = if pink { rgb(0xF08C9A) } else { rgb(0x4A3644) };
        let nose =
            blob(p, [n * f.nose_size.x, Vec3::Y * f.nose_size.y * 1.4, u * f.nose_size.z * 1.4], colour);
        layers.push(layer(LayerKind::Fixed, p, u, n, nose));
    }

    if f.nose_size.x == 0.0 && f.nose_size.y > 0.0 {
        let far = on_head(b, 0.0, f.nose_el).0.distance(b.head_centre);
        let apart = f.nose_size.y.atan2(far).to_degrees();
        for side in [1.0f32, -1.0] {
            let (p, n) = on_head(b, apart * side, f.nose_el);
            let t = Vec3::Z.cross(n).normalize();
            let r = f.nose_size.z;
            let nostril = blob(p, [n * 0.006, t * r * 0.72, n.cross(t) * r], ink);
            layers.push(layer(LayerKind::Fixed, p, n.cross(t), n, nostril));
        }
    }

    let trace = |points: &[(f32, f32)]| -> Vec<Vec3> {
        points
            .iter()
            .map(|(az, el)| {
                let (p, n) = on_head(b, *az, *el);
                p + n * 0.001
            })
            .collect()
    };
    let lip = if bright(rgb(coat.light)) { ink } else { rgb(0xFFF3EC) };
    let mouth = |arc: Vec<(f32, f32)>, r: f32| {
        let points = trace(&arc);
        let (p, n) = on_head(b, 0.0, f.mouth_el);
        (points, p, n, r)
    };
    let smiling = matches!(f.mouth, Mouth::Smile | Mouth::Grin);
    let reach = if f.mouth == Mouth::Grin { 40.0 } else { 27.0 };
    let lips: Vec<Vec<(f32, f32)>> = match f.mouth {
        Mouth::Whisker => [1.0f32, -1.0]
            .into_iter()
            .map(|side| {
                (0..=6)
                    .map(|i| {
                        let x = i as f32 / 6.0;
                        (side * x * 7.5, f.mouth_el - 2.6 * (x * std::f32::consts::PI).sin())
                    })
                    .collect()
            })
            .collect(),
        Mouth::Smile | Mouth::Grin => vec![
            (0..=16)
                .map(|i| {
                    let x = i as f32 / 8.0 - 1.0;
                    (x * reach, f.mouth_el - 5.0 * (1.0 - x * x))
                })
                .collect(),
        ],
        Mouth::Beak => vec![],
    };
    for arc in lips {
        let (points, p, n, r) = mouth(arc, 0.0105);
        layers.push(layer(LayerKind::Fixed, p, Vec3::Z, n, tube(&points, r, lip)));
    }
    if f.mouth != Mouth::Beak {
        let (p, n) = on_head(b, 0.0, f.mouth_el - 3.0);
        let u = n.cross(Vec3::Y).normalize();
        let wide = if smiling { 0.052 } else { 0.034 };
        let mut open = blob(p, [n * 0.012, Vec3::Y * wide, u * 0.042], rgb(0x8A3F50));
        join(
            &mut open,
            blob(p + n * 0.006 - u * 0.018, [n * 0.010, Vec3::Y * wide * 0.7, u * 0.018], rgb(0xFF9FAE)),
        );
        layers.push(layer(LayerKind::MouthOpen, p, u, n, open));
        let pink = rgb(0xFF9FAE);
        let (dir, long, thick) = if smiling {
            let long = if f.mouth == Mouth::Grin { 0.24 } else { 0.62 };
            (vec3(1.0, 0.0, 0.10).normalize(), long, 0.026)
        } else {
            (vec3(0.45, 0.0, -1.0).normalize(), 0.060, 0.026)
        };
        let mut tongue = tube(&[p, p + dir * long], thick, pink);
        if smiling {
            join(&mut tongue, blob(p + dir * long, [dir * 0.048, Vec3::Y * 0.048, Vec3::Z * 0.044], pink));
        }
        layers.push(layer(LayerKind::Tongue, p, dir, n, tongue));
    }
    layers
}

pub const BALLED_AT: Vec3 = vec3(0.005, 0.0, -0.045);
pub const BALLED_UP: f32 = 0.285;

fn spiny_ball(b: &Blueprint, coat: &Coat, c: Vec3) -> Mesh {
    const QUILLS: usize = 38;
    const GOLDEN: f32 = 2.399_963;
    let mut parts = vec![ball(LUMBAR, c, Vec3::splat(BALLED_UP), Paint::Dark, 0.0)];
    for i in 0..QUILLS {
        let y = 1.0 - (i as f32 + 0.5) * 2.0 / QUILLS as f32;
        let (s, k) = (i as f32 * GOLDEN).sin_cos();
        let out = vec3(k * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt());
        let lean = out.cross(Vec3::Y) * 0.55;
        let root = c + out * (BALLED_UP - 0.02);
        parts.push(cone(LUMBAR, [root, root + (out + lean) * 0.095], [0.066, 0.022], Paint::Quill, 0.018));
    }
    let painter = Painter::new(b, *coat);
    let mut mesh = surface(&parts, CELL);
    for v in &mut mesh.vertices {
        v.normal = gradient(&parts, v.pos);
        v.pos -= v.normal * field(&parts, v.pos).clamp(-0.01, 0.01);
        let far = |p: &Part| p.shape.distance(v.pos);
        if let Some(on) = parts.iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
            v.colour = painter.colour(on, v.pos, v.normal);
        }
        v.ao = 0.55 + 0.45 * ((v.pos.distance(c) - BALLED_UP) / 0.05).clamp(0.0, 1.0);
        v.bones = [LUMBAR as u8; 3];
    }
    mesh
}

fn prop_layers(species: Species, b: &Blueprint, coat: &Coat) -> Vec<Layer> {
    let prop = |kind, bone, centre: Vec3, out: Vec3, mesh: Mesh| Layer {
        kind,
        bone,
        lit: true,
        centre,
        up: Vec3::Z,
        out,
        mesh,
    };
    match species {
        Species::Panda => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 5.0);
            let c = p + n * 0.035;
            let mut cane = tube(
                &[c - Vec3::Y * 0.15, c - Vec3::Y * 0.03, c + Vec3::Y * 0.09, c + Vec3::Y * 0.19],
                0.020,
                rgb(0xA6D98A),
            );
            for s in [0.05f32, 0.10] {
                let leaf = [Vec3::X * 0.010, vec3(0.0, 0.044, 0.026), vec3(0.0, -0.011, 0.018)];
                join(&mut cane, blob(c + vec3(0.0, 0.12 + s, 0.04), leaf, rgb(0x7CC48A)));
            }
            vec![prop(LayerKind::Prop, HEAD, c, n, cane)]
        }
        Species::Capybara => {
            let c = b.head_centre + vec3(-0.03, 0.0, b.head_radius.z + 0.055);
            let mut yuzu = blob(c, [Vec3::X * 0.074, Vec3::Y * 0.074, Vec3::Z * 0.066], rgb(0xFFC56B));
            let leaf = [vec3(0.034, -0.026, 0.010), vec3(0.010, 0.016, 0.0), Vec3::Z * 0.008];
            join(&mut yuzu, blob(c + vec3(0.018, -0.018, 0.074), leaf, rgb(0x8ACB82)));
            vec![prop(LayerKind::Prop, HEAD, c, Vec3::Z, yuzu)]
        }
        Species::Ferret => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 4.0);
            let c = p + n * 0.020;
            let (wool, trim) = (rgb(0xA8DCC8), rgb(0xFF9FB0));
            let heel = c + vec3(0.030, 0.0, -0.170);
            let mut sock = tube(&[c - Vec3::Z * 0.010, c - Vec3::Z * 0.080, heel], 0.040, wool);
            join(&mut sock, tube(&[heel, heel + vec3(0.055, 0.0, -0.012)], 0.043, wool));
            join(
                &mut sock,
                blob(heel + vec3(0.078, 0.0, -0.014), [Vec3::X, Vec3::Y, Vec3::Z].map(|a| a * 0.047), trim),
            );
            join(&mut sock, tube(&[c + Vec3::Z * 0.006, c - Vec3::Z * 0.018], 0.047, trim));
            vec![prop(LayerKind::Prop, HEAD, c, n, sock)]
        }
        Species::Mouse => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 4.0);
            let c = p + n * 0.030 - Vec3::Z * 0.012;
            let mut cheese = blob(c, [Vec3::X * 0.046, Vec3::Y * 0.076, Vec3::Z * 0.056], rgb(0xFFE08A));
            for (y, z) in [(0.026f32, 0.014f32), (-0.030, 0.006), (0.002, -0.022)] {
                let hole = c + vec3(0.038, y, z);
                join(
                    &mut cheese,
                    blob(hole, [Vec3::X * 0.008, Vec3::Y * 0.012, Vec3::Z * 0.011], rgb(0xEDB95E)),
                );
            }
            vec![prop(LayerKind::Prop, HEAD, c, n, cheese)]
        }
        Species::Rat => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 5.0);
            let c = p + n * 0.030 - Vec3::Z * 0.014;
            let mut berry = blob(c, [Vec3::X * 0.056, Vec3::Y * 0.058, Vec3::Z * 0.054], rgb(0x8C9BE0));
            let star = [Vec3::X * 0.010, Vec3::Y * 0.022, Vec3::Z * 0.022];
            join(&mut berry, blob(c + vec3(0.048, 0.0, 0.016), star, rgb(0x6474BE)));
            vec![prop(LayerKind::Prop, HEAD, c, n, berry)]
        }
        Species::Hedgehog => {
            let c = b.centre + BALLED_AT;
            vec![prop(LayerKind::Prop, LUMBAR, c, Vec3::Z, spiny_ball(b, coat, c))]
        }
        Species::Penguin => {
            let c = vec3(0.315, 0.0, 0.565);
            let stone = blob(c, [Vec3::X * 0.036, Vec3::Y * 0.044, Vec3::Z * 0.032], rgb(0xB9B4D6));
            vec![prop(LayerKind::Prop, HEAD, c, Vec3::X, stone)]
        }
        Species::Parrot => {
            let c = b.foot(2).with_y(0.0) - Vec3::Z * 0.020;
            let mut perch = tube(&[c - Vec3::Y * 0.24, c, c + Vec3::Y * 0.24], 0.024, rgb(0xDDB892));
            perch.vertices.iter_mut().for_each(|v| v.bones = [PELVIS as u8; 3]);
            vec![prop(LayerKind::Prop, PELVIS, c, Vec3::X, perch)]
        }
        Species::Frog => {
            let c = b.spine.jaw + vec3(0.115, 0.0, -0.055);
            let skin = rgb(coat.light).lerp(rgb(0xFFF6D8), 0.5);
            let sac = blob(c, [Vec3::X * 0.135, Vec3::Y * 0.165, Vec3::Z * 0.130], skin);
            vec![prop(LayerKind::Throat, HEAD, c - Vec3::X * 0.09, Vec3::X, sac)]
        }
        Species::Gecko => {
            let f = b.face;
            let from = on_head(b, 14.0, f.mouth_el - 3.0).0;
            let points: Vec<Vec3> = (0..=8)
                .map(|i| {
                    let t = i as f32 / 8.0;
                    let arc = (t * std::f32::consts::PI).sin();
                    let (p, n) = on_head(
                        b,
                        14.0 + (f.eye_az - 18.0) * t,
                        f.mouth_el - 3.0 + (f.eye_el + 2.0 - f.mouth_el) * t,
                    );
                    p + n * (0.012 + 0.016 * arc)
                })
                .collect();
            let pink = rgb(0xFF7F9A);
            let mut tongue = tube(&points, 0.030, pink);
            let [.., before, end] = points[..] else { return Vec::new() };
            let along = (end - before).normalize_or(Vec3::Z);
            join(&mut tongue, blob(end, [along * 0.042, Vec3::X * 0.040, Vec3::Y * 0.040], pink));
            vec![prop(LayerKind::Prop, HEAD, from, Vec3::X, tongue)]
        }
        Species::Dragon => {
            let c = b.spine.jaw + vec3(0.075, 0.0, -0.045);
            let beard = blob(c, [Vec3::X * 0.120, Vec3::Y * 0.175, Vec3::Z * 0.115], rgb(coat.dark));
            vec![prop(LayerKind::Throat, HEAD, c - Vec3::X * 0.07 + Vec3::Z * 0.05, Vec3::X, beard)]
        }
        Species::Tortoise => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 4.0);
            let c = p + n * 0.036 - Vec3::Z * 0.020;
            let mut berry = blob(c, [Vec3::X * 0.062, Vec3::Y * 0.068, Vec3::Z * 0.070], rgb(0xFF8FA3));
            for side in [1.0f32, 0.0, -1.0] {
                let leaf = [vec3(0.012, 0.030 * side, 0.030), vec3(0.018, 0.012, 0.0), Vec3::Z * 0.008];
                join(&mut berry, blob(c + vec3(0.014, 0.026 * side, 0.064), leaf, rgb(0x8ACB82)));
            }
            let dark = outline_colour(coat);
            let out = vec3(0.95, 0.0, 0.31);
            let front = b.spine.neck + vec3(0.080, 0.0, 0.068);
            let round = [out * 0.030, Vec3::Y * 0.132, vec3(-0.31, 0.0, 0.95) * 0.126];
            let mut door = blob(front, round, dark);
            for side in [1.0f32, -1.0] {
                let peep = [out * 0.008, Vec3::Y * 0.014, Vec3::Z * 0.018];
                join(&mut door, blob(front + out * 0.028 + Vec3::Y * 0.036 * side, peep, rgb(0xFFF3EC)));
            }
            door.vertices.iter_mut().for_each(|v| v.bones = [LUMBAR as u8; 3]);
            vec![
                prop(LayerKind::Prop, HEAD, c, n, berry),
                prop(LayerKind::Throat, LUMBAR, front - out * 0.05, out, door),
            ]
        }
        Species::Cow => {
            let (p, n) = on_head(b, 16.0, b.face.mouth_el - 2.0);
            let c = p + n * 0.030;
            let head = c + vec3(0.040, 0.115, 0.030);
            let mut daisy = tube(&[c - vec3(0.0, 0.080, 0.010), c, head], 0.014, rgb(0x8CCB8E));
            for i in 0..7 {
                let (s, k) = (std::f32::consts::TAU * i as f32 / 7.0).sin_cos();
                let out = vec3(0.0, k, s);
                let petal = [Vec3::X * 0.016, out * 0.040, out.cross(Vec3::X) * 0.024];
                join(&mut daisy, blob(head + out * 0.048, petal, rgb(0xFFFDF6)));
            }
            let heart = [Vec3::X * 0.025, Vec3::Y * 0.031, Vec3::Z * 0.031];
            join(&mut daisy, blob(head + Vec3::X * 0.006, heart, rgb(0xFFD46E)));
            vec![prop(LayerKind::Prop, HEAD, c, n, daisy)]
        }
        Species::Pig => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 4.0);
            let c = p + n * 0.034 - Vec3::Z * 0.010;
            let mut truffle = blob(c, [Vec3::X * 0.050, Vec3::Y * 0.056, Vec3::Z * 0.046], rgb(0x8A6A66));
            for (y, z) in [(0.026f32, 0.016f32), (-0.022, 0.020), (0.004, -0.014)] {
                let lump = [Vec3::X * 0.018, Vec3::Y * 0.020, Vec3::Z * 0.018];
                join(&mut truffle, blob(c + vec3(0.034, y, z), lump, rgb(0xA58480)));
            }
            vec![prop(LayerKind::Prop, HEAD, c, n, truffle)]
        }
        Species::Goat => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 4.0);
            let c = p + n * 0.040 - Vec3::Z * 0.012;
            let mut tin = tube(&[c - Vec3::Y * 0.070, c + Vec3::Y * 0.070], 0.058, rgb(0xC7D3E2));
            join(&mut tin, tube(&[c - Vec3::Y * 0.030, c + Vec3::Y * 0.030], 0.063, rgb(0xFF9C94)));
            vec![prop(LayerKind::Prop, HEAD, c, n, tin)]
        }
        Species::Horse => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 5.0);
            let c = p + n * 0.036 - Vec3::Z * 0.014;
            let mut apple = blob(c, [Vec3::X * 0.066, Vec3::Y * 0.070, Vec3::Z * 0.063], rgb(0xFF8F88));
            join(
                &mut apple,
                tube(&[c + Vec3::Z * 0.046, c + vec3(0.004, 0.006, 0.076)], 0.007, rgb(0x8A6A5C)),
            );
            let leaf = [vec3(0.006, 0.026, 0.010), vec3(0.012, 0.0, 0.0), Vec3::Z * 0.006];
            join(&mut apple, blob(c + vec3(0.006, 0.028, 0.066), leaf, rgb(0x8ACB82)));
            vec![prop(LayerKind::Prop, HEAD, c, n, apple)]
        }
        Species::Donkey => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 5.0);
            let c = p + n * 0.026 - Vec3::Z * 0.006;
            let mut carrot = Mesh::default();
            for i in 0..6 {
                let r = 0.040 - 0.0052 * i as f32;
                let at = c + Vec3::Y * (0.070 - 0.036 * i as f32);
                join(&mut carrot, blob(at, [Vec3::X * r, Vec3::Y * 0.034, Vec3::Z * r], rgb(0xFFA868)));
            }
            for (x, z) in [(0.018f32, 0.030f32), (0.0, 0.044), (-0.012, 0.018)] {
                let end = c + vec3(x, 0.160, z);
                join(&mut carrot, tube(&[c + Vec3::Y * 0.092, end], 0.012, rgb(0x8CCB8E)));
            }
            vec![prop(LayerKind::Prop, HEAD, c, n, carrot)]
        }
        Species::Chicken => {
            let c = vec3(b.spine.sacrum.x - 0.10, 0.0, 0.062);
            let egg = blob(c, [Vec3::Z * 0.066, Vec3::X * 0.052, Vec3::Y * 0.052], rgb(0xFFF1DC));
            vec![prop(LayerKind::Prop, PELVIS, c, Vec3::Z, egg)]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meshes_are_closed() {
        for s in Species::ALL {
            let m = Model::build_at(s, 0, Accessory::None, 0.03);
            let mut edges = std::collections::HashMap::new();
            for t in &m.body.triangles {
                for i in 0..3 {
                    let (a, b) = (t[i], t[(i + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_insert(0i32) += if a < b { 1 } else { -1 };
                }
            }
            assert!(edges.values().all(|n| *n == 0), "{} leaks", s.id());
        }
    }

    #[test]
    fn eyes_are_small_flat_dots() {
        for s in Species::ALL {
            for coat in 0..s.blueprint().coats.len() {
                let m = Model::build_at(s, coat, Accessory::None, 0.04);
                for eye in m.layers.iter().filter(|l| l.kind == LayerKind::Eye) {
                    let first = eye.mesh.vertices[0].colour;
                    assert!(
                        !eye.lit && eye.mesh.vertices.iter().all(|v| v.colour == first),
                        "{} shines",
                        s.id()
                    );
                }
                let size = m.blueprint.face.eye_size / m.blueprint.head_radius.y;
                assert!(size.max_element() < 0.2, "{} has big eyes: {size}", s.id());
            }
        }
    }

    #[test]
    fn black_and_tuxedo_cats_are_black_with_amber_eyes() {
        let coats = Species::Cat.blueprint().coats;
        for name in ["tuxedo", "black"] {
            let i = coats.iter().position(|c| c.name == name).unwrap();
            assert!(luminance(rgb(coats[i].fur)) < 0.25, "the {name} cat is grey");
            let m = Model::build_at(Species::Cat, i, Accessory::None, 0.04);
            let eye = m.layers.iter().find(|l| l.kind == LayerKind::Eye).unwrap();
            let c = eye.mesh.vertices[0].colour;
            assert!(c.x > c.z * 1.5, "the {name} cat's eyes are not amber: {c}");
        }
    }

    #[test]
    fn leaving_out_far_parts_changes_nothing() {
        for s in Species::ALL {
            let parts = s.blueprint().parts;
            let mut near = Vec::new();
            for i in 0..400 {
                let at = |k: usize| (i * k % 101) as f32 / 101.0;
                let p = vec3(at(37) * 1.4 - 0.7, at(53) - 0.5, at(71) * 1.2);
                let off = vec3(at(17), at(29), at(43)) * 0.05;
                close(&parts, |i| parts[i].shape.distance(p), 0.05 * 3.0f32.sqrt() * STEEP, &mut near);
                let (some, all) = (field(&near, p + off), field(&parts, p + off));
                assert!((some - all).abs() < 1e-5, "{} at {p}: {some} is not {all}", s.id());
            }
        }
    }

    #[test]
    fn triangles_face_outwards() {
        let m = Model::build_at(Species::Cat, 0, Accessory::None, 0.03);
        let agree = m
            .body
            .triangles
            .iter()
            .filter(|t| {
                let [a, b, c] = t.map(|i| m.body.vertices[i as usize]);
                (b.pos - a.pos).cross(c.pos - a.pos).dot(a.normal) > 0.0
            })
            .count();
        assert!(agree * 100 > m.body.triangles.len() * 98);
    }

    #[test]
    fn skin_weights_sum_to_one() {
        let m = Model::build_at(Species::Fox, 0, Accessory::Scarf, 0.03);
        for v in &m.body.vertices {
            assert!((v.weights.iter().sum::<f32>() - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn stl_length_matches_its_triangle_count() {
        let data = Model::build_at(Species::Duck, 0, Accessory::None, 0.04).stl(60.0);
        let n = u32::from_le_bytes(data[80..84].try_into().unwrap()) as usize;
        assert_eq!(data.len(), 84 + n * 50);
    }
}
