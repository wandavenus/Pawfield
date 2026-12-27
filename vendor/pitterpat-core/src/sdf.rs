use glam::{Mat3, Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Ball { c: Vec3, r: Vec3, q: Quat },
    Cone { a: Vec3, b: Vec3, ra: f32, rb: f32, flat: Vec3, squash: f32 },
    Ring { c: Vec3, q: Quat, major: f32, minor: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Points<const N: usize> {
    pub x: [f32; N],
    pub y: [f32; N],
    pub z: [f32; N],
}

impl<const N: usize> Points<N> {
    pub fn new(place: impl Fn(usize) -> Vec3) -> Points<N> {
        let p: [Vec3; N] = std::array::from_fn(place);
        Points { x: p.map(|p| p.x), y: p.map(|p| p.y), z: p.map(|p| p.z) }
    }
}

impl Shape {
    pub fn distance(&self, p: Vec3) -> f32 {
        self.distances(&Points::<1>::new(|_| p))[0]
    }

    pub fn distances<const N: usize>(&self, p: &Points<N>) -> [f32; N] {
        let mut out = [0.0; N];
        match *self {
            Shape::Ball { c, r, q } => {
                let turn = Mat3::from_quat(q.inverse()).transpose();
                let (once, twice) = (r.recip(), (r * r).recip());
                let middle = -r.min_element();
                for (i, o) in out.iter_mut().enumerate() {
                    let l = turned(turn, p.x[i] - c.x, p.y[i] - c.y, p.z[i] - c.z);
                    let k0 = length(l.0 * once.x, l.1 * once.y, l.2 * once.z);
                    let k1 = length(l.0 * twice.x, l.1 * twice.y, l.2 * twice.z);
                    *o = if k1 < 1e-6 { middle } else { k0 * (k0 - 1.0) / k1 };
                }
            }
            Shape::Cone { a, b, ra, rb, flat, squash } => {
                let ab = b - a;
                let share = ab.length_squared().recip();
                let widen = squash.recip() - 1.0;
                for (i, o) in out.iter_mut().enumerate() {
                    let (x, y, z) = (p.x[i] - a.x, p.y[i] - a.y, p.z[i] - a.z);
                    let t = (x * ab.x + y * ab.y + z * ab.z) * share;
                    let t = if t < 0.0 { 0.0 } else { t };
                    let t = if t > 1.0 { 1.0 } else { t };
                    let (x, y, z) = (x - ab.x * t, y - ab.y * t, z - ab.z * t);
                    let n = (x * flat.x + y * flat.y + z * flat.z) * widen;
                    let r = ra + (rb - ra) * t;
                    let len = length(x + flat.x * n, y + flat.y * n, z + flat.z * n);
                    *o = if len < 1e-6 { -r * squash } else { (len - r) * (length(x, y, z) / len) };
                }
            }
            Shape::Ring { c, q, major, minor } => {
                let turn = Mat3::from_quat(q.inverse()).transpose();
                for (i, o) in out.iter_mut().enumerate() {
                    let l = turned(turn, p.x[i] - c.x, p.y[i] - c.y, p.z[i] - c.z);
                    let radial = length(l.0, l.1, 0.0) - major;
                    *o = length(radial, l.2, 0.0) - minor;
                }
            }
        }
        out
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        match *self {
            Shape::Ball { c, r, .. } => {
                let e = Vec3::splat(r.max_element());
                (c - e, c + e)
            }
            Shape::Cone { a, b, ra, rb, .. } => {
                let e = Vec3::splat(ra.max(rb));
                (a.min(b) - e, a.max(b) + e)
            }
            Shape::Ring { c, major, minor, .. } => {
                let e = Vec3::splat(major + minor);
                (c - e, c + e)
            }
        }
    }
}

fn turned(rows: Mat3, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    let along = |r: Vec3| r.x * x + r.y * y + r.z * z;
    (along(rows.x_axis), along(rows.y_axis), along(rows.z_axis))
}

fn length(x: f32, y: f32, z: f32) -> f32 {
    (x * x + y * y + z * z).sqrt()
}

pub fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    let k = if k < 1e-6 { 1e-6 } else { k };
    let gap = (k - (a - b).abs()) / k;
    let h = if gap < 0.0 { 0.0 } else { gap };
    (if a < b { a } else { b }) - h * h * k * 0.25
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_negative_inside_and_positive_outside() {
        let shapes = [
            Shape::Ball { c: Vec3::ZERO, r: Vec3::new(0.2, 0.3, 0.4), q: Quat::IDENTITY },
            Shape::Cone { a: -Vec3::Z * 0.1, b: Vec3::Z * 0.1, ra: 0.2, rb: 0.1, flat: Vec3::X, squash: 0.5 },
        ];
        for s in shapes {
            assert!(s.distance(Vec3::ZERO) < 0.0);
            assert!(s.distance(Vec3::splat(2.0)) > 0.0);
        }
    }

    #[test]
    fn smooth_min_never_exceeds_hard_min() {
        for i in -10..10 {
            let b = i as f32 * 0.02;
            assert!(smooth_min(0.0, b, 0.1) <= 0.0f32.min(b));
        }
    }
}
