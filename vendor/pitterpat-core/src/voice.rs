use crate::animals::Species;
use crate::moves::Sound;
use std::f32::consts::TAU;

pub const RATE: u32 = 22_050;
pub const LONGEST: f32 = 2.6;

#[derive(Clone, Copy)]
struct Note {
    long: f32,
    gap: f32,
    times: u8,
    pitch: [f32; 4],
    trill: f32,
    breath: f32,
    rough: f32,
    slide: f32,
}

impl Note {
    const fn new(long: f32, pitch: [f32; 4]) -> Note {
        Note { long, gap: 0.04, times: 1, pitch, trill: 0.0, breath: 0.04, rough: 0.0, slide: 0.94 }
    }

    const fn times(mut self, times: u8, gap: f32) -> Note {
        (self.times, self.gap) = (times, gap);
        self
    }

    const fn trill(mut self, hz: f32) -> Note {
        self.trill = hz;
        self
    }

    const fn breath(mut self, breath: f32) -> Note {
        self.breath = breath;
        self
    }

    const fn rough(mut self, rough: f32) -> Note {
        self.rough = rough;
        self
    }

    const fn slide(mut self, slide: f32) -> Note {
        self.slide = slide;
        self
    }
}

fn note(species: Species, sound: Sound) -> Note {
    match (species, sound) {
        (Species::Wolf, Sound::Call) => Note::new(2.2, [0.62, 1.22, 1.30, 0.80]).breath(0.03),
        (Species::Frog, Sound::Call) => Note::new(0.36, [0.85, 1.25, 1.35, 1.10]).times(3, 0.38).trill(38.0),
        (Species::Duck, Sound::Call) => Note::new(0.17, [1.15, 1.05, 0.90, 0.72]).times(5, 0.10),
        (Species::Duck, Sound::Greet | Sound::Play) => {
            Note::new(0.10, [1.15, 1.10, 0.95, 0.80]).times(3, 0.05)
        }
        (Species::Fox, Sound::Call) => Note::new(0.13, [1.10, 1.55, 1.35, 1.05]).times(6, 0.09).slide(1.03),
        (Species::Shiba, Sound::Call) => Note::new(0.14, [1.25, 1.10, 0.80, 0.60]).times(2, 0.22).rough(0.25),
        (Species::Penguin, Sound::Call) => {
            Note::new(0.34, [0.80, 1.05, 1.05, 0.85]).times(4, 0.14).trill(27.0).rough(0.4)
        }
        (Species::Panda, Sound::Call) => Note::new(0.20, [1.5, 1.9, 1.1, 0.7]).breath(0.7),
        (Species::Bunny, Sound::Call) => Note::new(0.09, [0.30, 0.26, 0.22, 0.20]).times(3, 0.26).breath(0.2),
        (Species::Axolotl, Sound::Call) => Note::new(0.22, [0.55, 0.80, 1.30, 1.90]).times(2, 0.10),
        (Species::Stoat, Sound::Call) => {
            Note::new(0.42, [1.0, 1.28, 1.38, 1.15]).times(3, 0.08).trill(31.0).slide(1.04)
        }
        (Species::Stoat, Sound::Greet | Sound::Play) => {
            Note::new(0.30, [0.95, 1.25, 1.40, 1.30]).trill(34.0).breath(0.08)
        }
        (Species::Ferret, Sound::Call) => {
            Note::new(0.075, [0.80, 1.22, 1.05, 0.68]).times(11, 0.055).slide(1.012).breath(0.14)
        }
        (Species::Ferret, Sound::Greet | Sound::Play | Sound::Happy) => {
            Note::new(0.070, [0.85, 1.20, 1.00, 0.70]).times(5, 0.060).slide(0.985).breath(0.12)
        }
        (Species::Birb, Sound::Call) => {
            Note::new(0.11, [1.0, 1.45, 1.15, 1.6]).times(12, 0.05).trill(46.0).slide(1.02)
        }
        (Species::Birb, Sound::Greet | Sound::Play) => Note::new(0.07, [1.1, 1.6, 1.35, 1.2]).times(3, 0.05),
        (Species::Birb, Sound::Happy) => Note::new(0.05, [1.0, 1.35, 1.5, 1.3]).times(8, 0.04).slide(1.01),
        (Species::Parrot, Sound::Call) => {
            Note::new(0.42, [0.85, 1.70, 1.05, 1.55]).times(3, 0.16).breath(0.10).slide(1.06)
        }
        (Species::Parrot, Sound::Greet) => Note::new(0.26, [0.9, 1.7, 1.75, 1.2]).times(2, 0.08).breath(0.10),
        (Species::Parrot, Sound::Play) => Note::new(0.15, [1.3, 1.5, 1.2, 0.9]).times(2, 0.07).rough(0.5),
        (Species::Gecko, Sound::Call) => {
            Note::new(0.085, [1.0, 1.75, 1.45, 0.85]).times(6, 0.075).slide(0.975).breath(0.06)
        }
        (Species::Gecko, Sound::Greet | Sound::Play) => {
            Note::new(0.070, [1.0, 1.60, 1.80, 1.30]).times(2, 0.060).breath(0.06)
        }
        (Species::Gecko, Sound::Happy) => {
            Note::new(0.055, [1.1, 1.40, 1.55, 1.25]).times(7, 0.050).slide(1.015)
        }
        (Species::Dragon, Sound::Call) => {
            Note::new(0.46, [0.70, 1.05, 0.95, 0.60]).times(2, 0.16).breath(0.55)
        }
        (Species::Dragon, Sound::Greet | Sound::Play) => {
            Note::new(0.20, [0.85, 1.25, 1.20, 0.90]).breath(0.34).trill(29.0)
        }
        (Species::Dragon, Sound::Happy) => Note::new(0.60, [0.85, 1.0, 1.05, 0.90]).trill(18.0).breath(0.24),
        (Species::Tortoise, Sound::Call) => {
            Note::new(0.24, [0.90, 1.12, 1.45, 1.20]).times(3, 0.20).slide(1.05).breath(0.16)
        }
        (Species::Tortoise, Sound::Greet | Sound::Play) => {
            Note::new(0.30, [0.80, 0.95, 1.35, 1.10]).breath(0.18)
        }
        (Species::Tortoise, Sound::Happy) => {
            Note::new(0.32, [0.90, 1.20, 1.05, 1.25]).times(2, 0.10).trill(14.0).breath(0.14)
        }
        (Species::Frog | Species::Shiba, Sound::Play) => Note::new(0.09, [1.0, 1.3, 1.5, 1.5]).times(2, 0.05),
        (Species::Mouse, Sound::Call) => Note::new(0.07, [1.10, 1.55, 1.50, 1.20]).times(4, 0.07).slide(1.02),
        (Species::Mouse, Sound::Greet) => Note::new(0.08, [1.0, 1.35, 1.40, 1.15]).times(2, 0.06),
        (Species::Mouse, Sound::Play) => Note::new(0.06, [1.0, 1.45, 1.60, 1.55]).times(3, 0.05).slide(1.05),
        (Species::Mouse, Sound::Happy) => {
            Note::new(0.10, [1.05, 1.30, 1.35, 1.15]).times(5, 0.09).slide(1.01)
        }
        (Species::Rat, Sound::Call) => Note::new(0.16, [0.90, 1.30, 1.25, 0.95]).times(2, 0.10),
        (Species::Rat, Sound::Play) => Note::new(0.06, [1.05, 1.35, 1.50, 1.60]).times(5, 0.045).slide(1.03),
        (Species::Rat, Sound::Happy) => Note::new(1.10, [0.42, 0.46, 0.44, 0.40]).trill(13.0).breath(0.45),
        (Species::Hedgehog, Sound::Call) => {
            Note::new(0.16, [0.40, 0.46, 0.38, 0.30]).times(4, 0.30).breath(1.1)
        }
        (Species::Hedgehog, Sound::Play) => {
            Note::new(0.10, [0.70, 0.95, 1.15, 1.05]).times(3, 0.07).breath(0.4)
        }
        (Species::Hedgehog, Sound::Happy) => {
            Note::new(1.20, [0.50, 0.54, 0.54, 0.48]).trill(19.0).breath(0.30)
        }
        (Species::Cow, Sound::Call) => Note::new(1.30, [0.72, 1.02, 1.06, 0.78]).breath(0.06),
        (Species::Cow, Sound::Greet | Sound::Play) => Note::new(0.62, [0.70, 0.98, 1.04, 0.84]),
        (Species::Cow, Sound::Happy) => Note::new(0.95, [0.82, 0.88, 0.92, 0.80]).breath(0.10),
        (Species::Pig, Sound::Call) => Note::new(0.13, [0.80, 1.25, 1.05, 0.70]).times(4, 0.09).breath(0.5),
        (Species::Pig, Sound::Greet) => Note::new(0.12, [0.80, 1.15, 0.95, 0.75]).times(2, 0.08).breath(0.5),
        (Species::Pig, Sound::Play) => Note::new(0.34, [1.6, 2.5, 2.7, 1.9]).breath(0.10),
        (Species::Pig, Sound::Happy) => {
            Note::new(0.10, [0.70, 0.90, 0.85, 0.65]).times(6, 0.10).breath(0.6).trill(26.0)
        }
        (Species::Sheep, Sound::Call) => Note::new(0.80, [1.0, 1.10, 1.02, 0.86]).trill(11.0).breath(0.06),
        (Species::Sheep, Sound::Greet | Sound::Play) => {
            Note::new(0.46, [1.0, 1.14, 1.06, 0.92]).trill(12.0).breath(0.06)
        }
        (Species::Sheep, Sound::Happy) => {
            Note::new(0.34, [0.92, 1.04, 1.02, 0.90]).times(2, 0.12).trill(12.0)
        }
        (Species::Goat, Sound::Call) => {
            Note::new(0.55, [1.10, 1.40, 1.30, 1.05]).times(2, 0.12).trill(17.0).slide(0.94)
        }
        (Species::Goat, Sound::Greet | Sound::Play) => {
            Note::new(0.32, [1.10, 1.36, 1.28, 1.10]).trill(18.0).breath(0.08)
        }
        (Species::Goat, Sound::Happy) => Note::new(0.20, [1.0, 1.25, 1.20, 1.0]).times(3, 0.08).trill(18.0),
        (Species::Horse, Sound::Call) => Note::new(1.25, [1.45, 1.80, 1.25, 0.70]).trill(14.0).breath(0.10),
        (Species::Horse, Sound::Greet | Sound::Play) => {
            Note::new(0.60, [0.62, 0.74, 0.70, 0.56]).trill(20.0).breath(0.30)
        }
        (Species::Horse, Sound::Happy) => Note::new(0.70, [0.50, 0.56, 0.54, 0.46]).trill(24.0).breath(0.8),
        (Species::Donkey, Sound::Call) => {
            Note::new(0.36, [1.70, 1.85, 0.95, 0.72]).times(4, 0.07).rough(0.45).slide(0.96).breath(0.20)
        }
        (Species::Donkey, Sound::Greet | Sound::Play) => {
            Note::new(0.32, [1.55, 1.75, 0.95, 0.75]).times(2, 0.07).rough(0.35).breath(0.16)
        }
        (Species::Donkey, Sound::Happy) => Note::new(0.55, [0.62, 0.74, 0.72, 0.60]).trill(16.0).breath(0.35),
        (Species::Chicken, Sound::Call) => {
            Note::new(0.09, [0.95, 1.10, 1.00, 0.85]).times(9, 0.09).slide(1.035).rough(0.3)
        }
        (Species::Chicken, Sound::Greet | Sound::Play) => {
            Note::new(0.08, [0.95, 1.15, 1.05, 0.85]).times(3, 0.10).rough(0.3)
        }
        (Species::Chicken, Sound::Happy) => {
            Note::new(0.30, [0.80, 0.92, 0.96, 0.84]).times(3, 0.10).trill(20.0).breath(0.12)
        }
        (_, Sound::Greet) => Note::new(0.24, [1.0, 1.25, 1.35, 1.0]),
        (_, Sound::Play) => Note::new(0.17, [1.0, 1.3, 1.5, 1.55]),
        (_, Sound::Happy) => Note::new(0.80, [1.0, 1.05, 1.05, 0.98]).trill(24.0).breath(0.10),
        (_, Sound::Yawn) => Note::new(0.62, [1.0, 1.18, 1.0, 0.62]).breath(0.12),
        (_, Sound::Call) => Note::new(0.30, [1.0, 1.35, 1.40, 1.05]).times(2, 0.12),
    }
}

fn glide(pitch: [f32; 4], t: f32) -> f32 {
    let at = t.clamp(0.0, 0.9999) * 3.0;
    let i = at as usize;
    let x = at - i as f32;
    pitch[i] + (pitch[i + 1] - pitch[i]) * x * x * (3.0 - 2.0 * x)
}

pub fn speak(species: Species, sound: Sound) -> Vec<i16> {
    let base = species.blueprint().voice_hz;
    let n = note(species, sound);
    let rough = n.rough.max(match species {
        Species::Duck => 0.75,
        Species::Frog => 0.6,
        Species::Shiba | Species::Panda => 0.35,
        Species::Birb | Species::Parrot => 0.02,
        _ => 0.12,
    });
    let rate = RATE as f32;
    let samples = (n.long * rate) as usize;
    let mut out = Vec::new();
    let mut seed = 0x2545_F491u32;
    for call in 0..n.times {
        let (mut phase, mut smooth) = (0.0f32, 0.0f32);
        let key = base * n.slide.powi(i32::from(call));
        for i in 0..samples {
            let (t, s) = (i as f32 / samples as f32, i as f32 / rate);
            let vibrato = if n.long > 1.0 { 0.012 * (s * 5.5 * TAU).sin() * t } else { 0.0 };
            let wobble = if n.trill > 0.0 { 0.03 * (s * n.trill * TAU).sin() } else { 0.0 };
            phase = (phase + key * glide(n.pitch, t) * (1.0 + vibrato + wobble) / rate).fract();
            let part = |k: f32| (phase * k * TAU).sin();
            let tone = part(1.0) + 0.42 * part(2.0) + 0.18 * part(3.0);
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let hiss = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
            let raw = tone * (1.0 - rough) * 0.6 + (phase * 2.0 - 1.0) * rough + hiss * n.breath;
            smooth += (raw - smooth) * 0.35;
            let gate = if n.trill > 0.0 { 0.55 + 0.45 * (s * n.trill * TAU).cos() } else { 1.0 };
            let rise = (14.0 / n.long.max(1.0) * t).min(1.0);
            let envelope = rise * ((1.0 - t) * 3.5).min(1.0);
            out.push((smooth * envelope * gate * 9000.0).clamp(-32000.0, 32000.0) as i16);
        }
        out.extend(std::iter::repeat_n(0i16, (n.gap * rate) as usize));
    }
    out
}

pub fn wav(samples: &[i16]) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in samples {
        out.extend(s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_audible_and_neither_clip_nor_drag_on() {
        for s in Species::ALL {
            for sound in [Sound::Greet, Sound::Play, Sound::Happy, Sound::Yawn, Sound::Call] {
                let v = speak(s, sound);
                let peak = v.iter().map(|x| x.unsigned_abs()).max().unwrap();
                assert!((1500..32000).contains(&peak), "{} peak {peak}", s.id());
                assert!(v.len() as f32 <= RATE as f32 * LONGEST);
            }
        }
    }
}
