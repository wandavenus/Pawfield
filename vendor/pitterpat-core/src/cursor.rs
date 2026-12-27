use crate::anatomy::rgb;
use crate::sdf::smooth_min;
use glam::{Vec2, Vec3, vec2, vec3};

const NOMINAL: f32 = 24.0;
const INK: u32 = 0x332438;
const PAPER: u32 = 0xFCFFF8;
const INK_WIDTH: f32 = 1.7;
const PAPER_WIDTH: f32 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Dot,
    Chevron,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    Coral,
    Sun,
    Leaf,
    Sky,
    Grape,
    Pink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub shape: Shape,
    pub colour: Colour,
}

#[derive(Clone, Debug)]
pub struct Art {
    pub side: usize,
    pub hot: (usize, usize),
    pub pixels: Vec<u32>,
}

impl Shape {
    pub const ALL: [Shape; 2] = [Shape::Dot, Shape::Chevron];

    pub fn id(self) -> &'static str {
        match self {
            Shape::Dot => "dot",
            Shape::Chevron => "chevron",
        }
    }

    fn distance(self, p: Vec2) -> f32 {
        match self {
            Shape::Dot => p.distance(Vec2::splat(NOMINAL * 0.5)) - 5.6,
            Shape::Chevron => {
                let tip = Vec2::splat(8.0);
                let arm = |end: Vec2| {
                    let along = ((p - tip).dot(end) / end.length_squared()).clamp(0.0, 1.0);
                    p.distance(tip + end * along) - 3.1
                };
                smooth_min(arm(vec2(2.4, 8.9)), arm(vec2(8.9, 2.4)), 4.0)
            }
        }
    }

    fn hot(self) -> f32 {
        match self {
            Shape::Dot => NOMINAL * 0.5,
            Shape::Chevron => 5.2,
        }
    }
}

impl Colour {
    pub const ALL: [Colour; 6] =
        [Colour::Coral, Colour::Sun, Colour::Leaf, Colour::Sky, Colour::Grape, Colour::Pink];

    pub fn id(self) -> &'static str {
        match self {
            Colour::Coral => "coral",
            Colour::Sun => "sun",
            Colour::Leaf => "leaf",
            Colour::Sky => "sky",
            Colour::Grape => "grape",
            Colour::Pink => "pink",
        }
    }

    pub fn hex(self) -> u32 {
        match self {
            Colour::Coral => 0xFF6F61,
            Colour::Sun => 0xFFC94D,
            Colour::Leaf => 0x7CC66A,
            Colour::Sky => 0x56B4F0,
            Colour::Grape => 0xA78BFA,
            Colour::Pink => 0xFF8FB8,
        }
    }
}

impl Cursor {
    pub fn code(&self) -> String {
        format!("{}.{}", self.shape.id(), self.colour.id())
    }

    pub fn parse(code: &str) -> Result<Cursor, String> {
        let mut cursor = Cursor { shape: Shape::Chevron, colour: Colour::Coral };
        for word in code.trim().split('.').filter(|w| !w.is_empty()) {
            if let Some(s) = Shape::ALL.into_iter().find(|s| s.id().eq_ignore_ascii_case(word)) {
                cursor.shape = s;
            } else if let Some(c) = Colour::ALL.into_iter().find(|c| c.id().eq_ignore_ascii_case(word)) {
                cursor.colour = c;
            } else {
                let colours: Vec<_> = Colour::ALL.iter().map(|c| c.id()).collect();
                return Err(format!("{word:?} is not dot, chevron or a colour ({})", colours.join(", ")));
            }
        }
        Ok(cursor)
    }

    pub fn art(&self, side: usize) -> Art {
        const FINE: usize = 4;
        let unit = NOMINAL / side as f32;
        let fill = rgb(self.colour.hex());
        let shade = fill * vec3(0.82, 0.73, 0.86);
        let hot = ((self.shape.hot() / unit) as usize).min(side - 1);
        let at = |p: Vec2| -> Option<Vec3> {
            let d = self.shape.distance(p);
            let shine = p.distance(Vec2::splat(self.shape.hot()));
            let glint = match self.shape {
                Shape::Dot => p.distance(Vec2::splat(NOMINAL * 0.5 - 2.0)) < 1.3,
                Shape::Chevron => (3.2..4.9).contains(&shine) && d < -1.6,
            };
            match d {
                _ if d > INK_WIDTH + PAPER_WIDTH => None,
                _ if d > INK_WIDTH => Some(rgb(PAPER)),
                _ if d > 0.0 => Some(rgb(INK)),
                _ if glint => Some(Vec3::ONE),
                _ if self.shape.distance(p + vec2(1.2, 1.7)) > -0.4 => Some(shade),
                _ => Some(fill),
            }
        };
        let pixels = (0..side * side)
            .map(|i| {
                let mut sum = Vec3::ZERO;
                let mut hits = 0.0;
                for s in 0..FINE * FINE {
                    let fine = vec2((s % FINE) as f32 + 0.5, (s / FINE) as f32 + 0.5) / FINE as f32;
                    if let Some(c) = at((vec2((i % side) as f32, (i / side) as f32) + fine) * unit) {
                        sum += c;
                        hits += 1.0;
                    }
                }
                let share = 255.0 / (FINE * FINE) as f32;
                let c = (sum * share + 0.5).as_uvec3();
                c.x | c.y << 8 | c.z << 16 | ((hits * share + 0.5) as u32) << 24
            })
            .collect();
        Art { side, hot: (hot, hot), pixels }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every() -> impl Iterator<Item = Cursor> {
        Shape::ALL.into_iter().flat_map(|shape| Colour::ALL.map(|colour| Cursor { shape, colour }))
    }

    #[test]
    fn codes_round_trip() {
        for c in every() {
            assert_eq!(Cursor::parse(&c.code()), Ok(c));
        }
        assert!(Cursor::parse("square").is_err());
    }

    #[test]
    fn cursors_fit_their_square_and_point_at_themselves() {
        for c in every() {
            for side in [24, 32, 48, 96] {
                let a = c.art(side);
                let edge = |i: usize| {
                    i.is_multiple_of(side) || i < side || i % side == side - 1 || i >= side * (side - 1)
                };
                let worst = (0..side * side).filter(|i| edge(*i)).map(|i| a.pixels[i] >> 24).max();
                assert!(worst < Some(160), "{} at {side}: {worst:?}", c.code());
                assert!(a.pixels[a.hot.1 * side + a.hot.0] >> 24 > 200, "{} at {side}", c.code());
            }
        }
    }
}
