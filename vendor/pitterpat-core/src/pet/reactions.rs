use super::*;
use crate::moves::DIZZY;

const NEAR: Vec2 = Vec2::new(0.1, 0.5);
const GRIPS: [Grip; 6] = [Grip::Scruff, Grip::Belly, Grip::Cling, Grip::Flap, Grip::Ball, Grip::Shell];

type Scene = (&'static str, fn(&mut Stage));

struct Stage {
    pet: Pet,
    at: Vec2,
    fps: f32,
    worst: f32,
}

#[derive(Clone, Copy)]
struct Hand {
    at: Vec2,
    held: bool,
    clicked: bool,
    scroll: f32,
}

fn hover(at: Vec2) -> Hand {
    Hand { at, held: false, clicked: false, scroll: 0.0 }
}

fn hold(at: Vec2) -> Hand {
    Hand { held: true, ..hover(at) }
}

fn click(at: Vec2) -> Hand {
    Hand { clicked: true, ..hover(at) }
}

impl Stage {
    fn new(species: Species, fps: f32) -> Stage {
        let mut pet = Pet::with_grain(species, 0, Accessory::None, 7, 0.06);
        pet.begin(Mood::Idle);
        let mut stage = Stage { pet, at: Vec2::ZERO, fps, worst: 0.0 };
        stage.play(0.7, |_| hover(NEAR));
        stage.worst = 0.0;
        stage
    }

    fn instant(species: Species, fps: f32) -> Stage {
        let mut stage = Stage::new(species, fps);
        stage.pet.temper.speed = INSTANT;
        stage.play(1.0, |_| hover(NEAR));
        stage
    }

    fn step(&mut self, hand: Hand) {
        let was = self.pet.after;
        let ticked = self.pet.lag + 1.0 / self.fps >= TICK;
        self.at += self.pet.update(
            1.0 / self.fps,
            Input {
                pointer: Some(hand.at - self.at),
                clicked: hand.clicked,
                held: hand.held,
                scroll: hand.scroll,
            },
        );
        let pet = &self.pet;
        let name = pet.species.id();
        assert!(self.at.is_finite() && pet.after.is_finite(), "{name} {:?}", pet.state);
        if ticked && self.fps >= 59.0 && was.sink < 0.3 {
            let eyes = (was.eyes, was.eye_open);
            let mut was = was;
            for (rope, now) in was.rope.iter_mut().zip(pet.after.rope) {
                *rope = rope.lerp(now, 0.4);
            }
            if pet.species.is_bird() {
                was.feet[..2].copy_from_slice(&pet.after.feet[..2]);
            }
            let now = Pose { eyes: eyes.0, eye_open: eyes.1, ..pet.after }.apart(&was);
            self.worst = self.worst.max(now);
        }
        let low = pet.lowest(&pet.after) + pet.after.sink;
        assert!(low > -0.16, "{name} {:?} sinks to {low}", pet.state);
    }

    fn play(&mut self, seconds: f32, path: impl Fn(f32) -> Hand) {
        self.watch(seconds, path, |_, _| {});
    }

    fn watch(&mut self, seconds: f32, path: impl Fn(f32) -> Hand, mut see: impl FnMut(&Stage, Hand)) {
        for i in 1..=(seconds * self.fps).round() as usize {
            let hand = path(i as f32 / self.fps);
            self.step(hand);
            see(self, hand);
        }
    }

    fn click(&mut self, at: Vec2) {
        self.step(Hand { held: true, ..click(at) });
        let long = (0.08 * self.fps) as usize;
        for _ in 0..long {
            self.step(hold(at));
        }
        self.step(hover(at));
    }

    fn assert_smooth(&self, most: f32, what: &str) {
        assert!(self.worst < most, "{} {what} jumps by {}", self.pet.species.id(), self.worst);
    }
}

fn shaken(t: f32) -> Vec2 {
    NEAR + vec2(0.9 * (t * 3.2 * TAU).sin(), 0.0)
}

fn carried(t: f32) -> Vec2 {
    NEAR + vec2(1.4 * (t * 2.6).sin(), 0.7 * (1.0 - (t * 1.7).cos()))
}

fn assert_within_canvas(pet: &Pet, canvas: &mut Canvas, what: &str) {
    pet.draw(canvas, 32.0, Outline::Sticker, true);
    let (w, h) = (canvas.width, canvas.height);
    let clear = |x: usize, y: usize| canvas.pixels[y * w + x] >> 24 == 0;
    let whole =
        (0..w).all(|x| clear(x, 0) && clear(x, h - 1)) && (0..h).all(|y| clear(0, y) && clear(w - 1, y));
    assert!(whole, "{} is cut off while {what} {:?}", pet.species.id(), pet.state);
}

#[test]
fn a_click_never_picks_an_animal_up() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        for i in 0..6 {
            let wobble = vec2(0.03 * (i % 2) as f32, 0.02);
            stage.click(NEAR + wobble);
            stage.watch(0.1 * i as f32, |_| hover(NEAR), |s, _| assert_ne!(s.pet.mood(), Some(Mood::Held)));
        }
    }
}

#[test]
fn dragging_or_holding_picks_it_up() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        stage.play(0.2, |t| hold(NEAR + vec2(t, 0.0)));
        assert_eq!(stage.pet.mood(), Some(Mood::Held), "{} ignores a drag", s.id());
        let mut stage = Stage::new(s, 60.0);
        stage.play(HELD_FOR + 0.1, |_| hold(NEAR));
        assert_eq!(stage.pet.mood(), Some(Mood::Held), "{} ignores a hold", s.id());
    }
}

#[test]
fn a_held_animal_hangs_exactly_from_the_pointer() {
    for (s, fps) in Species::ALL.into_iter().zip([30.0, 60.0, 144.0].into_iter().cycle()) {
        let mut stage = Stage::new(s, fps);
        stage.play(1.6, |t| hold(carried(t)));
        let start = stage.at - carried(1.6);
        stage.watch(
            2.5,
            |t| hold(carried(1.6 + t)),
            |stage, hand| {
                let off = stage.at - hand.at;
                assert!(off.x.abs() < 1e-3, "{} slips sideways by {}", s.id(), off.x);
                assert!((off.y - start.y).abs() < 0.12, "{} slips by {}", s.id(), off.y - start.y);
                let up = ground_to_screen((hand.at - stage.at).extend(0.0)).y;
                assert!(up < -0.1, "{} is held by nothing", s.id());
            },
        );
    }
}

#[test]
fn every_grip_suits_every_animal() {
    for s in Species::ALL {
        for grip in GRIPS {
            let mut stage = Stage::new(s, 60.0);
            let mut canvas = Canvas::default();
            let mut count = 0;
            let shake = |t: f32| if t < 1.6 { carried(t) } else { carried(1.6) + shaken(t - 1.6) - NEAR };
            for i in 1..=170 {
                stage.step(hold(shake(i as f32 / 60.0)));
                stage.pet.grip = grip;
                count += 1;
                if count % 9 == 0 {
                    assert_within_canvas(&stage.pet, &mut canvas, "held");
                }
            }
            assert_eq!(stage.pet.mood(), Some(Mood::Held));
            assert_eq!(stage.pet.wanted_fps(), FULL_RATE);
            stage.assert_smooth(0.3, &format!("held by {grip:?}"));
        }
    }
}

#[test]
fn a_released_animal_lands_and_carries_on() {
    for s in Species::ALL {
        for speed in [0.0, 2.0, 9.0] {
            let mut stage = Stage::new(s, 60.0);
            let path = |t: f32| NEAR + vec2(0.2 * t.min(1.0) + speed * (t - 1.0).max(0.0), 0.0);
            stage.play(1.2, |t| hold(path(t)));
            let from = stage.at;
            let end = path(1.2);
            let mut landed = false;
            let mut canvas = Canvas::default();
            stage.play(1.0 / 60.0, |_| hover(end));
            assert_eq!(stage.pet.mood(), Some(Mood::Fall));
            stage.watch(
                0.9,
                |_| hover(end),
                |stage, _| {
                    landed |= stage.pet.mood() != Some(Mood::Fall);
                    assert_within_canvas(&stage.pet, &mut canvas, "landing");
                },
            );
            assert!(landed, "{} never lands", s.id());
            assert!(stage.pet.loft.shift.z < 0.4);
            let flown = stage.at.x - from.x;
            assert!((-0.05..4.0).contains(&flown), "{} flies {flown}", s.id());
            assert!(speed < 5.0 || flown > 0.5, "{} drops like a stone", s.id());
            stage.play(3.0, |_| hover(end));
            let settled = !matches!(stage.pet.mood(), Some(Mood::Fall | Mood::Tumble | Mood::Shake));
            assert!(settled && stage.pet.loft.is_grounded(), "{} {:?}", s.id(), stage.pet.state);
            stage.assert_smooth(0.3, "thrown");
        }
    }
}

#[test]
fn a_toy_dragged_from_afar_is_caught_and_held_on_to() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        let far = vec2(1.9, 0.0);
        stage.play(0.1, |_| hold(far));
        assert_ne!(stage.pet.mood(), Some(Mood::Held), "{} is grabbed from afar", s.id());
        let mut was_toying = false;
        stage.watch(1.5, |t| hold(far - vec2(t * 0.8, 0.0)), |s, _| was_toying |= s.pet.is_toying());
        assert!(was_toying);
        assert_eq!(stage.pet.mood(), Some(Mood::Held), "{} lets the toy go", s.id());
        assert!(matches!(stage.pet.grip, Grip::Cling | Grip::Flap));
        stage.assert_smooth(0.3, "catching a toy");
    }
}

#[test]
fn a_small_scroll_pushes_and_a_big_one_topples() {
    for s in Species::ALL {
        for way in [-1.0, 1.0] {
            let mut stage = Stage::new(s, 60.0);
            let from = stage.at;
            stage.step(Hand { scroll: way, ..hover(NEAR) });
            stage.play(0.5, |_| hover(NEAR));
            let slid = (stage.at.y - from.y) * way;
            assert!((0.2..1.2).contains(&slid), "{} slides {slid}", s.id());
            assert_ne!(stage.pet.mood(), Some(Mood::Tumble));

            let mut stage = Stage::new(s, 60.0);
            for _ in 0..6 {
                stage.step(Hand { scroll: way, ..hover(NEAR) });
            }
            assert_eq!(stage.pet.mood(), Some(Mood::Tumble), "{} stands its ground", s.id());
            assert!(stage.pet.way.y * way > 0.9);
            let mut canvas = Canvas::default();
            stage.watch(1.5, |_| hover(NEAR), |s, _| assert_within_canvas(&s.pet, &mut canvas, "toppling"));
            stage.play(1.5, |_| hover(NEAR));
            assert_ne!(stage.pet.mood(), Some(Mood::Tumble));
            stage.assert_smooth(0.3, "toppled");
        }
    }
}

#[test]
fn a_small_scroll_only_stirs_a_nap() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        stage.pet.begin(Mood::Nap);
        stage.play(3.0, |_| hover(NEAR));
        let from = stage.at;
        stage.step(Hand { scroll: 1.0, ..hover(NEAR) });
        assert_eq!(stage.pet.wanted_fps(), 60.0);
        stage.play(3.0, |_| hover(NEAR));
        assert_eq!(stage.pet.mood(), Some(Mood::Nap), "{} is woken", s.id());
        assert!(stage.at.distance(from) > 0.1);
        assert!(stage.pet.wanted_fps() <= 12.0, "{} keeps working in its sleep", s.id());
    }
}

#[test]
fn shaking_makes_it_dizzy_and_then_it_carries_on() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        let mut canvas = Canvas::default();
        let mut dizzy = false;
        stage.watch(
            4.0,
            |t| hover(shaken(t)),
            |stage, _| {
                dizzy |= stage.pet.mood() == Some(Mood::Dizzy);
                assert_within_canvas(&stage.pet, &mut canvas, "dizzy");
            },
        );
        assert!(dizzy, "{} is never dizzy", s.id());
        stage.play(DIZZY + 1.5, |_| hover(NEAR));
        assert_ne!(stage.pet.mood(), Some(Mood::Dizzy));
        assert!(!stage.pet.has_puffs() || stage.pet.stars == 0.0);
        stage.assert_smooth(0.3, "shaken");
    }
}

#[test]
fn a_running_animal_trips_when_it_is_dizzy() {
    let mut stage = Stage::new(Species::Cat, 60.0);
    stage.pet.set_off();
    let mut tumbled = false;
    let run = |t: f32| hover(vec2(5.0 + 1.1 * (t * 3.2 * TAU).sin(), 0.0));
    stage.watch(4.0, run, |s, _| tumbled |= s.pet.mood() == Some(Mood::Tumble) && s.pet.stars > 0.0);
    assert!(tumbled);
}

fn wander(t: f32) -> Vec2 {
    let teleports = if t > 2.0 { vec2(40.0, -9.0) } else { Vec2::ZERO };
    NEAR + teleports + vec2(9.0 * (t * 2.3).sin(), 3.0 * (t * 3.1).sin())
}

#[test]
fn an_instant_animal_never_leaves_the_pointer() {
    for s in Species::ALL {
        for fps in [30.0, 60.0, 144.0] {
            let mut stage = Stage::instant(s, fps);
            stage.watch(
                4.0,
                |t| hover(wander(t)),
                |stage, hand| {
                    let off = stage.at.distance(hand.at);
                    assert!(off < 0.75, "{} at {fps} fps is {off} behind", s.id());
                    assert!(off > 0.3, "{} at {fps} fps covers the pointer", s.id());
                },
            );
            stage.assert_smooth(0.3, "keeping up");
            stage.play(1.5, |_| hover(wander(4.0)));
            assert!(stage.at.distance(wander(4.0)) < 0.75);
            assert_eq!(stage.pet.mood(), Some(Mood::Idle), "{}", s.id());
            assert!(stage.pet.wanted_fps() <= 60.0);
        }
    }
}

#[test]
fn a_running_leash_has_no_lag_at_any_frame_rate() {
    for fps in [30.0, 60.0, 144.0, 240.0] {
        let mut stage = Stage::instant(Species::Fox, fps);
        let steady = |t: f32| hover(NEAR + vec2(12.0 * t, 0.0));
        stage.play(1.0, steady);
        let start = stage.at - steady(1.0).at;
        stage.watch(
            1.0,
            |t| steady(1.0 + t),
            |stage, hand| {
                assert!((stage.at - hand.at).distance(start) < 0.01, "{fps} fps lags");
            },
        );
    }
}

#[test]
fn small_moves_carry_an_instant_animal_without_a_new_pose() {
    for s in Species::ALL {
        let mut stage = Stage::instant(s, 60.0);
        stage.play(1.5, |_| hover(NEAR));
        let sway = |t: f32| hover(NEAR + vec2(0.12 * (t * 3.0).sin(), 0.05 * (t * 4.0).sin()));
        let mut clock = stage.pet.clock;
        stage.watch(1.5, sway, |stage, hand| {
            assert!(matches!(stage.pet.state, State::Act(_)), "{} runs about", s.id());
            assert!(
                stage.pet.clock > clock || stage.pet.mood() != Some(Mood::Idle),
                "{} starts again",
                s.id()
            );
            clock = stage.pet.clock;
            assert!(stage.at.distance(hand.at) < 0.75);
        });
        stage.assert_smooth(0.3, "scooting");
    }
}

#[test]
fn an_instant_nap_ends_by_running() {
    let mut stage = Stage::instant(Species::Capybara, 60.0);
    stage.pet.begin(Mood::Nap);
    stage.play(3.0, |_| hover(NEAR));
    assert!(stage.pet.wanted_fps() <= 12.0);
    stage.play(0.25, |t| hover(NEAR + vec2(8.0 * t, 0.0)));
    assert_eq!(stage.pet.state, State::Travel);
    stage.assert_smooth(0.3, "running from a nap");
}

#[test]
fn new_motion_does_not_depend_on_the_frame_rate() {
    let ends = |fps: f32| {
        let mut held = Stage::new(Species::Cat, fps);
        held.play(1.0, |t| hold(carried(t)));
        let bob = held.pet.bob.at;
        held.play(0.8, |_| hover(carried(1.0)));
        let mut slid = Stage::new(Species::Cat, fps);
        slid.step(Hand { scroll: 2.0, ..hover(NEAR) });
        slid.play(0.6, |_| hover(NEAR));
        let mut dazed = Stage::new(Species::Cat, fps);
        dazed.play(1.4, |t| hover(shaken(t)));
        (bob, held.at, slid.at, dazed.pet.daze.amount())
    };
    let (bob, held, slid, daze) = ends(60.0);
    for fps in [20.0, 30.0, 144.0, 240.0] {
        let other = ends(fps);
        assert!(other.0.distance(bob) < 0.12, "{fps} fps swings to {} not {bob}", other.0);
        assert!(other.1.distance(held) < 0.25, "{fps} fps throws to {} not {held}", other.1);
        assert!(other.2.distance(slid) < 0.2, "{fps} fps slides to {} not {slid}", other.2);
        assert!((other.3 - daze).abs() < 0.3, "{fps} fps dazes {} not {daze}", other.3);
    }
}

#[test]
fn a_click_is_touched_exactly_where_it_landed() {
    for s in Species::ALL {
        for glued in [false, true] {
            for turn in 0..8 {
                for far in [0.35, 0.6, 1.0] {
                    let mut stage = if glued { Stage::instant(s, 60.0) } else { Stage::new(s, 60.0) };
                    let away = Vec2::from_angle(turn as f32 * TAU / 8.0) * far;
                    let spot = if glued { NEAR + away * 0.3 } else { stage.at + away };
                    stage.play(0.12, |_| hover(spot));
                    stage.worst = 0.0;
                    stage.click(spot);
                    assert_eq!(stage.pet.mood(), Some(Mood::Tap), "{} ignores {away}", s.id());
                    let mut closest = f32::MAX;
                    let mut canvas = Canvas::default();
                    let mut count = 0;
                    stage.watch(
                        1.0,
                        |_| hover(spot),
                        |stage, _| {
                            let pet = &stage.pet;
                            let b = &pet.model.blueprint;
                            let tip = pet.swat.tip(b, &pet.after) + pet.anchor_after.extend(0.0);
                            closest = closest.min(tip.distance((spot + pet.reported - stage.at).extend(0.0)));
                            count += 1;
                            if count % 8 == 0 {
                                assert_within_canvas(pet, &mut canvas, "tapping");
                            }
                        },
                    );
                    let name = format!("{} glued {glued} at {away}", s.id());
                    assert!(closest < 0.08, "{name} misses by {closest}");
                    stage.assert_smooth(0.3, &format!("tapping {away} glued {glued}"));
                }
            }
        }
    }
}

#[test]
fn a_double_click_starts_play_and_the_click_that_wakes_does_not_tap() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        stage.click(NEAR);
        assert_eq!(stage.pet.mood(), Some(Mood::Tap));
        stage.play(0.05, |_| hover(NEAR));
        stage.click(NEAR);
        assert_eq!(stage.pet.mood(), Some(Mood::Play));

        let mut stage = Stage::new(s, 60.0);
        stage.pet.begin(Mood::Nap);
        stage.play(1.0, |_| hover(NEAR));
        stage.click(NEAR);
        assert_eq!(stage.pet.mood(), Some(Mood::Wake));
    }
}

#[test]
fn a_distant_click_is_remembered_only_while_the_pointer_stays() {
    for s in Species::ALL {
        let mut stage = Stage::new(s, 60.0);
        let spot = vec2(3.0, 0.0);
        stage.click(spot);
        assert!(stage.pet.errand.is_some(), "{} forgets at once", s.id());
        stage.play(0.4, |_| hover(spot - vec2(1.4, 0.0)));
        assert!(stage.pet.errand.is_none(), "{} will not let go", s.id());

        let mut stage = Stage::new(s, 60.0);
        stage.click(spot);
        stage.play(0.1, |_| hover(spot));
        stage.pet.carry(vec2(1.9, 0.0));
        stage.play(0.5, |_| hover(spot));
        assert_eq!(stage.pet.mood(), Some(Mood::Tap), "{} never touches the spot", s.id());
    }
}

#[test]
fn it_can_vanish_from_every_reaction() {
    let scenes: [Scene; 5] = [
        ("held", |s| s.play(0.8, |t| hold(carried(t)))),
        ("falling", |s| {
            s.play(0.8, |t| hold(carried(t)));
            s.play(0.05, |_| hover(carried(0.8)));
        }),
        ("tumbling", |s| {
            s.step(Hand { scroll: 8.0, ..hover(NEAR) });
            s.play(0.3, |_| hover(NEAR));
        }),
        ("dizzy", |s| s.play(3.4, |t| hover(shaken(t)))),
        ("instant", |s| {
            s.pet.temper.speed = INSTANT;
            s.play(1.0, |t| hover(wander(t)));
        }),
    ];
    for s in Species::ALL {
        for (name, scene) in scenes {
            let mut stage = Stage::new(s, 60.0);
            scene(&mut stage);
            stage.pet.hide();
            stage.play(HIDING + 0.2, |_| hover(NEAR));
            assert!(stage.pet.hidden() && !stage.pet.has_puffs(), "{} {name}", s.id());
            assert!(stage.pet.wanted_fps() < 5.0);
            let mut canvas = Canvas::default();
            stage.pet.draw(&mut canvas, 40.0, Outline::Sticker, true);
            assert!(canvas.pixels.iter().all(|p| p >> 24 == 0), "{} {name} can still be seen", s.id());
            stage.play(0.5, |t| Hand { scroll: 2.0, held: true, clicked: true, ..hover(shaken(t)) });
            assert!(stage.pet.hidden());
            stage.pet.emerge();
            stage.play(3.0, |_| hover(NEAR));
            assert!(!stage.pet.hidden() && stage.pet.after.sink < 0.02, "{} {name} is stuck", s.id());
            stage.assert_smooth(0.3, name);
        }
    }
}

#[test]
fn a_long_carry_keeps_its_place_when_the_ground_is_renumbered() {
    for instant in [false, true] {
        let mut stage =
            if instant { Stage::instant(Species::Fox, 60.0) } else { Stage::new(Species::Fox, 60.0) };
        let path = |t: f32| Hand { held: !instant, ..hover(NEAR + vec2(30.0, 11.0) * (t - 0.1).max(0.0)) };
        stage.watch(9.0, path, |stage, hand| {
            assert!(stage.at.distance(hand.at) < if instant { 0.75 } else { 1.9 });
        });
        assert!(stage.pet.reported.length() < 65.0);
        stage.assert_smooth(0.3, "carried far");
    }
}

#[test]
fn a_leashed_animal_rests_at_the_edge_of_the_screen() {
    for held in [false, true] {
        let mut stage = Stage::instant(Species::Fox, 60.0);
        let hand = |t: f32| Hand { held, ..hover(NEAR - vec2((t * 4.0).min(3.0), 0.0)) };
        let edge = stage.at.x - 1.5;
        for i in 0..240 {
            stage.step(hand(i as f32 / 60.0));
            let short = vec2((edge - stage.at.x).max(0.0), 0.0);
            stage.pet.nudge(short);
            stage.at += short;
        }
        assert!((stage.at.x - edge).abs() < 1e-3, "{}", stage.at);
        assert!(stage.pet.leash.velocity.length() < 0.02, "it runs on the spot");
        assert!(held || stage.pet.mood() == Some(Mood::Idle), "{:?}", stage.pet.state);
        stage.assert_smooth(0.3, "stopped at an edge");
        stage.play(1.0, |t| hover(hand(4.0).at + vec2(t * 3.0, 0.0)));
        assert!(stage.at.distance(hand(4.0).at + vec2(3.0, 0.0)) < 1.6);
    }
}
