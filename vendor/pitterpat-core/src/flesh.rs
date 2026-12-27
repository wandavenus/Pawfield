use crate::anatomy::TAIL_LINKS;
use glam::{Vec2, Vec3};

const JOINTS: usize = TAIL_LINKS + 1;
const DRAG: f32 = 3.2;
const LEASH: f32 = 0.45;
const FIRM: [f32; JOINTS] = [30.0, 27.0, 23.0, 19.0, 16.0, 14.0];

#[derive(Clone, Copy, Default)]
pub struct Spring {
    pub at: f32,
    pub speed: f32,
}

impl Spring {
    pub fn resting(at: f32) -> Spring {
        Spring { at, speed: 0.0 }
    }

    pub fn pull(&mut self, to: f32, stiffness: f32, damping: f32, dt: f32) {
        self.speed += ((to - self.at) * stiffness * stiffness - 2.0 * damping * stiffness * self.speed) * dt;
        self.at += self.speed * dt;
    }
}

#[derive(Clone, Copy)]
pub struct Rope {
    at: [Vec3; JOINTS],
    goal: [Vec3; JOINTS],
    speed: [Vec3; JOINTS],
}

impl Rope {
    pub fn new(at: [Vec3; JOINTS]) -> Rope {
        Rope { at, goal: at, speed: [Vec3::ZERO; JOINTS] }
    }

    pub fn shift(&mut self, by: Vec3) {
        for p in self.at.iter_mut().chain(&mut self.goal) {
            *p -= by;
        }
    }

    pub fn seen_from(&self, from: Vec2) -> [Vec3; JOINTS] {
        self.at.map(|p| p - from.extend(0.0))
    }

    pub fn follow(&mut self, goal: [Vec3; JOINTS], floor: f32, dt: f32) {
        let was = self.at;
        for i in 1..JOINTS {
            let carried = (goal[i] - self.goal[i]) / dt;
            let k = FIRM[i];
            let pull = (self.goal[i] - self.at[i]) * k * k + (carried - self.speed[i]) * 0.76 * k;
            self.speed[i] += (pull - self.speed[i] * DRAG) * dt;
            self.at[i] += self.speed[i] * dt;
        }
        self.at[0] = goal[0];
        for i in 1..JOINTS {
            let far = LEASH * i as f32 * goal[i].distance(goal[i - 1]);
            self.at[i] = goal[i] + (self.at[i] - goal[i]).clamp_length_max(far);
        }
        for i in 1..JOINTS {
            let long = goal[i].distance(goal[i - 1]);
            let along = (self.at[i] - self.at[i - 1]).try_normalize();
            let along = along.unwrap_or_else(|| (goal[i] - goal[i - 1]).normalize_or(Vec3::NEG_X));
            self.at[i] = self.at[i - 1] + along * long;
            let least = floor + (goal[i].z - floor).clamp(0.0, 0.02);
            self.at[i].z = self.at[i].z.max(least);
        }
        for (i, was) in was.into_iter().enumerate().skip(1) {
            self.speed[i] = (self.at[i] - was) / dt;
        }
        self.goal = goal;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    const DT: f32 = 1.0 / 60.0;

    fn straight(x: f32) -> [Vec3; JOINTS] {
        std::array::from_fn(|i| vec3(x - i as f32 * 0.08, 0.0, 0.3))
    }

    #[test]
    fn a_tail_trails_behind_a_runner_and_comes_to_rest_when_it_stops() {
        let mut rope = Rope::new(straight(0.0));
        let side = |x: f32| straight(0.0).map(|p| p + Vec3::Y * x);
        for i in 0..120 {
            rope.follow(side(i as f32 * DT * 4.0), 0.0, DT);
        }
        let end = side(119.0 * DT * 4.0);
        let late = |i: usize, r: &Rope| end[i].y - r.at[i].y;
        assert!(late(5, &rope) > late(1, &rope) && late(5, &rope) > 0.02);
        for _ in 0..180 {
            rope.follow(end, 0.0, DT);
        }
        assert!(rope.at[5].distance(end[5]) < 1e-3);
    }

    #[test]
    fn a_tail_never_stretches_or_sinks() {
        let mut rope = Rope::new(straight(0.0));
        for i in 0..240 {
            let t = i as f32 * DT;
            let goal = straight(0.0)
                .map(|p| p + vec3((t * 9.0).sin(), (t * 7.0).cos(), -0.25 * (t * 5.0).sin().abs()));
            rope.follow(goal, 0.0, DT);
            for k in 1..JOINTS {
                assert!((rope.at[k].distance(rope.at[k - 1]) - 0.08).abs() < 0.03);
                assert!(rope.at[k].z >= 0.0);
            }
        }
    }
}
