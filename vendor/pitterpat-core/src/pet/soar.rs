use super::{Pet, State, TICK, smooth};
use crate::glide::{Glide, Medium, Wish};
use crate::raster::Glyph;
use crate::rig::Pose;
use crate::sim::Sim;
use glam::{Quat, Vec2, Vec3, vec2, vec3};

const LEGS_OUT: f32 = 0.30;
const DIHEDRAL: f32 = 0.30;
const WINGSPAN: f32 = 1.65;
const TIED_FROM: f32 = 0.45;

impl Pet {
    pub(super) fn glides(&mut self) -> bool {
        let Some(g) = self.species.glide().filter(|_| !self.on_foot) else {
            return false;
        };
        let travels = self.state == State::Travel;
        let tied = self.leash.taut.then_some(self.leash.velocity);
        let gap = self.gap().unwrap_or(Vec2::ZERO);
        if self.glider.up && !travels {
            self.glider.give_up();
        } else if travels && !self.glider.up && self.is_worth_it(&g, gap, tied) {
            self.glider.set_off(self.sim.velocity.truncate(), self.sim.heading());
            self.airy = 0.0;
            self.rush = 0.0;
            for _ in 0..3 {
                self.scatter(Glyph::Dust);
            }
        }
        if self.glider.aloft <= 0.0 && !self.glider.up {
            return false;
        }
        let thrill = if self.thrill > 0.0 { 1.15 } else { 1.0 };
        let zest = self.zest() * self.temper.speed.clamp(0.3, 1.0) * thrill;
        self.glider.tick(&g, Wish { gap, zest, tied, stay: self.pointer.is_none() }, TICK);
        if !self.glider.up {
            return false;
        }
        let v = self.glider.velocity;
        let at = self.sim.position + v.extend(0.0) * TICK;
        self.sim = Sim::new(&self.body, at, self.glider.heading);
        self.sim.velocity = v.clamp_length_max(self.body.gait.max_speed).extend(0.0);
        true
    }

    fn is_worth_it(&self, g: &Glide, gap: Vec2, tied: Option<Vec2>) -> bool {
        match tied {
            Some(v) => v.length() > g.speed * TIED_FROM,
            None => gap.length() > g.from && self.clock > 0.12,
        }
    }

    pub(super) fn soaring_pose(&self, g: &Glide) -> Pose {
        let b = &self.model.blueprint;
        let s = &self.glider;
        let heading = Quat::from_rotation_z(self.sim.heading());
        let stroke = s.stroke();
        let under = b.mass.centre.with_z(0.0);
        let pitch = g.prone - s.nose.at;
        let bank = Quat::from_rotation_x(-s.bank.at);
        let mut pose = Pose::rest(b);
        pose.rotation = heading * bank * Quat::from_rotation_y(pitch);
        pose.position = heading * (b.centre - under);
        pose.head = heading
            * Quat::from_rotation_z(self.look[0].at * 0.5)
            * Quat::from_rotation_x(-s.bank.at * 0.3)
            * Quat::from_rotation_y((self.look[1].at * 0.5 - s.nose.at * 0.25).clamp(-0.45, 0.35));
        let landing = match g.medium {
            Medium::Air => smooth(1.0 - s.height / LEGS_OUT) * smooth(-s.climb * 4.0 + 0.2),
            Medium::Belly => 0.0,
        };
        let trail = match g.medium {
            Medium::Air => vec3(-0.07, 0.0, 0.05).lerp(vec3(0.07, 0.0, -0.01), landing),
            Medium::Belly => vec3(-0.10 + 0.03 * stroke * s.effort, 0.0, 0.10),
        };
        pose.wings = match g.medium {
            Medium::Air => {
                let fold = if s.is_rising_wing() { 0.40 * (1.0 - stroke.abs()) } else { 0.0 };
                let beat = DIHEDRAL + stroke * (0.35 + 0.65 * s.effort) * s.effort.min(1.0);
                [vec2(beat, WINGSPAN - fold * s.effort); 2]
            }
            Medium::Belly => {
                let row = 0.12 + 0.55 * stroke * s.effort;
                [vec2(row - s.bank.at * 0.5, 0.62), vec2(row + s.bank.at * 0.5, 0.62)]
            }
        };
        pose.tail[0].x += -0.12 - 0.5 * s.nose.at.max(0.0);
        pose.stretch = 1.0 - 0.02 * stroke * s.effort;

        pose.feet =
            std::array::from_fn(|leg| pose.position + pose.rotation * (b.foot(leg) + trail - b.centre));
        let bob = match g.medium {
            Medium::Air => -0.028 * stroke * s.effort,
            Medium::Belly => 0.0,
        };
        let low = self.lowest(&pose);
        let up = match g.medium {
            Medium::Air => (s.height + bob).max(-low),
            Medium::Belly => s.height - low,
        };
        pose.position.z += up;
        pose.feet = pose.feet.map(|f| (f + Vec3::Z * up).with_z((f.z + up).max(0.0)));
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use crate::gaits::trained;
    use crate::pet::{Input, Outline};
    use crate::raster::Canvas;
    use crate::wear::Accessory;

    fn gliders() -> impl Iterator<Item = (Species, Glide)> {
        Species::ALL.into_iter().filter_map(|s| Some((s, s.glide()?)))
    }

    fn travel(s: Species, to: Vec2, fps: f32, mut see: impl FnMut(&Pet)) -> (Vec2, f32) {
        let mut pet = Pet::with_grain(s, 0, Accessory::None, 7, 0.06);
        let (mut at, mut came) = (Vec2::ZERO, 0.0);
        for i in 0..(8.0 * fps) as usize {
            at += pet.update(1.0 / fps, Input { pointer: Some(to - at), ..Input::default() });
            if pet.state == State::Travel {
                came = i as f32 / fps;
            }
            see(&pet);
        }
        (at, came)
    }

    #[test]
    fn birds_fly_to_far_places_and_walk_to_near_ones() {
        for (s, g) in gliders() {
            let (mut up, mut walked) = (0, 0);
            let (at, came) = travel(s, vec2(7.0, 2.0), 60.0, |p| {
                up += usize::from(p.glider.up);
                walked += usize::from(!p.glider.up && p.state == State::Travel);
            });
            assert!(up > 60, "{} is only up for {up} frames", s.id());
            assert!(walked > 8, "{} never walks", s.id());
            assert!(came < 5.5, "{} takes {came} s", s.id());
            assert!(at.distance(vec2(7.0, 2.0)) < 1.2, "{} stops at {at}", s.id());
            travel(s, vec2(g.from * 0.8, 0.0), 60.0, |p| assert!(!p.glider.up, "{} is lazy", s.id()));
        }
    }

    #[test]
    fn nobody_flies_in_a_race_on_foot() {
        for (s, _) in gliders() {
            let mut pet = Pet::with_grain(s, 0, Accessory::None, 7, 0.06);
            pet.race_with(trained(s));
            for _ in 0..240 {
                pet.update(TICK, Input { pointer: Some(vec2(9.0, 0.0)), ..Input::default() });
                assert!(!pet.glider.up, "{} cheats", s.id());
            }
        }
    }

    #[test]
    fn it_flies_the_same_way_at_any_frame_rate() {
        for (s, _) in gliders() {
            let to = vec2(-6.0, 3.0);
            let (at, came) = travel(s, to, 60.0, |_| {});
            for fps in [30.0, 144.0] {
                let (other, then) = travel(s, to, fps, |_| {});
                assert!(at.distance(other) < 0.25, "{} {fps} {at} {other}", s.id());
                assert!((came - then).abs() < 0.3, "{} {fps} {came} {then}", s.id());
            }
        }
    }

    #[test]
    fn a_wing_at_full_stretch_stays_in_the_picture() {
        let mut canvas = Canvas::default();
        for (s, _) in gliders() {
            let mut n = 0;
            travel(s, vec2(-6.0, 5.0), 60.0, |p| {
                n += 1;
                if p.glider.aloft > 0.0 && n % 3 == 0 {
                    p.draw(&mut canvas, 32.0, Outline::Sticker, true);
                    let (w, h) = (canvas.width, canvas.height);
                    let edge = (0..w).flat_map(|x| [x, (h - 1) * w + x]);
                    let edge = edge.chain((0..h).flat_map(|y| [y * w, y * w + w - 1]));
                    assert!(edge.into_iter().all(|i| canvas.pixels[i] >> 24 == 0), "{} is cut off", s.id());
                }
            });
        }
    }
}
