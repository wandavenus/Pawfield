use crate::raster::PITCH;
use glam::{Vec2, vec2};

const LOOSE: f32 = 0.12;
const BRISK: f32 = 4.6;
const FRANTIC: f32 = 7.5;
const HARMLESS: f32 = 5.0;
const FADES: f32 = 2.2;
const GIDDY: f32 = 5.0;
const REELING: f32 = 14.0;
const RESPITE: f32 = 9.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Daze {
    seen: Option<Vec2>,
    trail: Vec2,
    way: Vec2,
    speed: f32,
    churn: f32,
    level: f32,
    respite: f32,
}

impl Daze {
    pub fn watch(&mut self, pointer: Option<Vec2>, dt: f32) {
        self.respite -= dt;
        self.level *= (-dt / FADES).exp();
        let Some(p) = pointer.map(|p| vec2(p.x, p.y * PITCH.sin())) else {
            self.seen = None;
            return;
        };
        let last = self.seen.replace(p).unwrap_or_else(|| {
            self.trail = p;
            p
        });
        self.speed += (last.distance(p) / dt - self.speed) * (1.0 - (-dt / 0.12).exp());
        let gap = p - self.trail;
        let mut turned = 0.0;
        if gap.length() > LOOSE {
            let way = gap.normalize();
            self.trail = p - way * LOOSE;
            turned = if self.way == Vec2::ZERO { 0.0 } else { self.way.angle_to(way).abs() };
            self.way = way;
        }
        let hasty = ((self.speed - BRISK) / (FRANTIC - BRISK)).clamp(0.0, 1.0);
        self.churn += (turned * hasty / dt - self.churn) * (1.0 - (-dt / 0.3).exp());
        self.level = (self.level + (self.churn - HARMLESS).max(0.0) * dt).min(REELING * 1.3);
    }

    pub fn shift(&mut self, by: Vec2) {
        let by = vec2(by.x, by.y * PITCH.sin());
        self.seen = self.seen.map(|p| p - by);
        self.trail -= by;
    }

    pub fn amount(&self) -> f32 {
        let x = ((self.level - GIDDY) / (REELING - GIDDY)).clamp(0.0, 1.0);
        if self.respite > 0.0 { x * 0.6 } else { x }
    }

    pub fn is_reeling(&self) -> bool {
        self.level > REELING && self.respite < 0.0
    }

    pub fn give_in(&mut self) {
        self.level = 0.0;
        self.respite = RESPITE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn worst(fps: f32, seconds: f32, path: impl Fn(f32) -> Vec2) -> (f32, bool) {
        let mut daze = Daze::default();
        let (mut most, mut reeled) = (0.0f32, false);
        for i in 0..(seconds * fps) as usize {
            let screen = path(i as f32 / fps);
            daze.watch(Some(vec2(screen.x, screen.y / PITCH.sin())), 1.0 / fps);
            most = most.max(daze.amount());
            reeled |= daze.is_reeling();
        }
        (most, reeled)
    }

    fn circle(radius: f32, hz: f32) -> impl Fn(f32) -> Vec2 {
        move |t| Vec2::from_angle(t * hz * TAU) * radius
    }

    fn sweep(wide: f32, hz: f32) -> impl Fn(f32) -> Vec2 {
        move |t| vec2(wide * 0.5 * (t * hz * TAU).sin(), 0.1 * t)
    }

    #[test]
    fn shaking_and_tight_circles_make_it_reel() {
        for fps in [60.0, 144.0] {
            for hz in [2.5, 3.0, 4.0] {
                assert!(worst(fps, 3.5, sweep(1.8, hz)).1, "shaken {hz} times a second");
                assert!(worst(fps, 3.5, circle(0.5, hz)).1, "circled {hz} times a second");
            }
        }
    }

    #[test]
    fn a_short_shake_only_makes_it_wobble() {
        let (most, reeled) = worst(60.0, 1.2, sweep(1.8, 3.0));
        assert!(most > 0.1 && !reeled, "{most}");
    }

    #[test]
    fn ordinary_mouse_use_leaves_it_steady() {
        let still = |name: &str, path: &dyn Fn(f32) -> Vec2| {
            let (most, reeled) = worst(60.0, 30.0, path);
            assert!(most == 0.0 && !reeled, "{name} made it dizzy: {most}");
        };
        still("going between two windows", &sweep(12.0, 0.5));
        still("hurrying between two windows", &sweep(12.0, 1.0));
        still("a slow circle", &circle(1.5, 0.5));
        still("a big quick circle", &circle(3.0, 0.75));
        still("handwriting", &|t| vec2(0.15 * (t * 4.0 * TAU).sin() + t * 0.3, 0.12 * (t * 5.0 * TAU).cos()));
        still("following a line of text", &|t| vec2((t % 3.0) * 2.0, (t / 3.0).floor() * 0.25));
        still("a trembling hand", &|t| vec2(0.03 * (t * 11.0 * TAU).sin(), 0.03 * (t * 9.0 * TAU).cos()));
        still("jumping between screens", &|t| vec2(if t % 2.0 < 1.0 { 0.0 } else { 40.0 }, 0.0));
    }

    #[test]
    fn it_recovers_and_is_left_in_peace_for_a_while() {
        let mut daze = Daze::default();
        let shake = |daze: &mut Daze, seconds: f32| {
            (0..(seconds * 60.0) as usize).any(|i| {
                daze.watch(Some(sweep(2.0, 4.0)(i as f32 / 60.0)), 1.0 / 60.0);
                daze.is_reeling()
            })
        };
        assert!(shake(&mut daze, 4.0));
        daze.give_in();
        assert!(!shake(&mut daze, 6.0), "it fell over twice in a row");
        assert!(shake(&mut daze, 6.0), "it never falls again");
        for _ in 0..600 {
            daze.watch(Some(Vec2::ZERO), 1.0 / 60.0);
        }
        assert_eq!(daze.amount(), 0.0);
    }
}
