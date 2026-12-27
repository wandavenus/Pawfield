use crate::animals::Species;
use crate::policy::Policy;

macro_rules! gait {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/gaits/", $name, ".gait"))
    };
}

pub fn trained(species: Species) -> Policy {
    let bytes: &[u8] = match species {
        Species::Cat => gait!("cat"),
        Species::Shiba => gait!("shiba"),
        Species::Fox => gait!("fox"),
        Species::Bunny => gait!("bunny"),
        Species::Panda => gait!("panda"),
        Species::Capybara => gait!("capybara"),
        Species::Axolotl => gait!("axolotl"),
        Species::Frog => gait!("frog"),
        Species::Duck => gait!("duck"),
        Species::Penguin => gait!("penguin"),
        Species::Wolf => gait!("wolf"),
        Species::Stoat => gait!("stoat"),
        Species::Ferret => gait!("ferret"),
        Species::Mouse => gait!("mouse"),
        Species::Rat => gait!("rat"),
        Species::Hedgehog => gait!("hedgehog"),
        Species::Birb => gait!("birb"),
        Species::Parrot => gait!("parrot"),
        Species::Gecko => gait!("gecko"),
        Species::Dragon => gait!("dragon"),
        Species::Tortoise => gait!("tortoise"),
        Species::Cow => gait!("cow"),
        Species::Pig => gait!("pig"),
        Species::Sheep => gait!("sheep"),
        Species::Goat => gait!("goat"),
        Species::Horse => gait!("horse"),
        Species::Donkey => gait!("donkey"),
        Species::Chicken => gait!("chicken"),
    };
    Policy::decode(bytes).unwrap_or_else(Policy::zero)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Body, Command, Sim};
    use glam::Vec3;

    fn walk(species: Species, forward: f32, turn: f32) -> (Sim, Body, f32) {
        let body = Body::new(&species.blueprint());
        let policy = trained(species);
        let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
        let mut turned = 0.0;
        for i in 0..240 {
            let ease = (i as f32 / 30.0).min(1.0);
            let goal = Command { forward: forward * ease, turn: turn * ease };
            sim.steer(&body, goal);
            sim.step(&body, &policy);
            turned += sim.spin.z / crate::sim::POLICY_HZ;
            assert!(!sim.fallen(&body), "{} fell at step {i}", species.id());
        }
        (sim, body, turned)
    }

    #[test]
    fn trained_animals_walk_and_run_where_they_are_told() {
        for s in Species::ALL {
            for pace in [0.3, 0.6, 0.95] {
                let want = s.blueprint().gait.max_speed * pace;
                let (sim, _, _) = walk(s, want, 0.0);
                let went = sim.position.truncate().length() / 3.75;
                assert!(
                    went > want * 0.65 && went < want * 1.35,
                    "{} asked for {want:.2} got {went:.2}",
                    s.id()
                );
            }
        }
    }

    #[test]
    fn trained_animals_turn_both_ways_on_the_spot() {
        for s in Species::ALL {
            let turn = s.blueprint().gait.max_turn * 0.6;
            assert!(walk(s, 0.0, turn).2 > 1.2, "{} left", s.id());
            assert!(walk(s, 0.0, -turn).2 < -1.2, "{} right", s.id());
        }
    }

    struct Track {
        body: Body,
        steps: Vec<(f32, [bool; 4], [bool; 4], f32)>,
    }

    fn track(species: Species, forward: f32) -> Track {
        let body = Body::new(&species.blueprint());
        let policy = trained(species);
        let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
        let mut steps = vec![];
        for i in 0..420 {
            sim.steer(&body, Command { forward, turn: 0.0 });
            sim.step(&body, &policy);
            if i >= 180 {
                let rhythm = sim.rhythm(&body);
                let due = |leg| {
                    let resting = rhythm.moving < 0.3;
                    resting || body.beat(leg, sim.phase, &rhythm) < body.duty(leg, &rhythm)
                };
                let down = sim.contact.map(|c| c > 0.0);
                steps.push((sim.phase, down, std::array::from_fn(due), sim.rest));
            }
        }
        Track { body, steps }
    }

    impl Track {
        fn share(&self, of: impl Fn(&[bool; 4]) -> bool) -> f32 {
            self.steps.iter().filter(|s| of(&s.1)).count() as f32 / self.steps.len() as f32
        }

        fn strides_each_second(&self) -> f32 {
            let turns = self.steps.windows(2).filter(|w| w[1].0 < w[0].0 - 0.5).count();
            turns as f32 * crate::sim::POLICY_HZ / self.steps.len() as f32
        }
    }

    #[test]
    fn feet_land_when_that_animal_would_put_them_down() {
        for s in Species::ALL {
            for pace in [0.25, 0.5, 0.9] {
                let t = track(s, s.blueprint().gait.max_speed * pace);
                let legs = t.body.legs();
                let right = |step: &(f32, [bool; 4], [bool; 4], f32)| {
                    legs.clone().filter(|leg| step.1[*leg] == step.2[*leg]).count()
                };
                let hits: usize = t.steps.iter().map(right).sum();
                let share = hits as f32 / (legs.len() * t.steps.len()) as f32;
                assert!(share > 0.82, "{} at {pace} is in step {share:.2} of the time", s.id());
            }
        }
    }

    #[test]
    fn no_animal_scurries_faster_than_the_eye_can_follow() {
        for s in Species::ALL {
            for pace in [0.1, 0.25, 0.5, 1.0] {
                let hz = track(s, s.blueprint().gait.max_speed * pace).strides_each_second();
                assert!(hz < 4.8, "{} takes {hz:.1} strides a second at {pace}", s.id());
            }
        }
    }

    #[test]
    fn a_slow_rabbit_hops_and_then_sits_for_a_moment() {
        let t = track(Species::Bunny, 0.5);
        let hops = t.strides_each_second();
        assert!((0.5..1.5).contains(&hops), "{hops:.1} hops a second");
        let sitting = t.share(|down| down.iter().all(|d| *d));
        assert!(sitting > 0.3, "sits for only {sitting:.2} of the time");
    }

    #[test]
    fn cats_and_dogs_walk_trot_and_then_gallop() {
        for s in [Species::Cat, Species::Shiba, Species::Fox, Species::Wolf] {
            let body = Body::new(&s.blueprint());
            let walk = track(s, body.shifts_at(1) * 0.7);
            let flying = walk.share(|d| !d.iter().any(|d| *d));
            assert!(flying < 0.02, "{} leaves the ground while walking", s.id());
            let trot = track(s, (body.shifts_at(1) + body.shifts_at(2)) * 0.5);
            let pairs = trot.share(|d| d[0] == d[3] && d[1] == d[2]);
            assert!(pairs > 0.75, "{} trots in diagonal pairs {pairs:.2} of the time", s.id());
            let run = track(s, body.gait.max_speed);
            let pairs = run.share(|d| d[0] == d[3] && d[1] == d[2]);
            assert!(pairs < 0.7, "{} still trots at full speed", s.id());
        }
    }
}
