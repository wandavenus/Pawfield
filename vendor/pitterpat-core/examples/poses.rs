use pitterpat_core::animals::Species;
use pitterpat_core::glam::vec2;
use pitterpat_core::{moves::*, pet::*, raster::*, wear::Accessory};
use std::io::Write;

const SHOTS: usize = 8;
const FPS: f32 = 60.0;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, who) = (&args[1], Species::from_id(&args[2]).unwrap_or_default());
    let scale: f32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(80.0);
    let only: Option<usize> = args.get(4).and_then(|s| s.parse().ok());
    let known = who.habits().moves.iter().map(|m| (m.mood, m.label));
    let shared = [(Mood::Idle, "Idle"), (Mood::Wake, "Wake"), (Mood::Hide, "Hide"), (Mood::Emerge, "Emerge")];
    let rows: Vec<_> =
        known.chain(shared).enumerate().filter(|(i, _)| only.is_none_or(|o| o == *i)).collect();
    let near = Input { pointer: Some(vec2(0.55, -0.75)), clicked: false, ..Input::default() };
    let mut cells = vec![];
    for (i, (mood, label)) in &rows {
        let whole = seconds(who, *mood);
        let whole = if whole.is_finite() { whole } else { 6.0 };
        println!("{i} {label} {whole}s");
        let mut pet = Pet::new(who, 0, Accessory::None, 5);
        for _ in 0..60 {
            pet.update(1.0 / FPS, near);
        }
        pet.start(*mood);
        let mut done = 0;
        for shot in 0..SHOTS {
            let until = ((shot as f32 + 0.6) / SHOTS as f32 * whole * FPS) as usize;
            while done < until {
                pet.update(1.0 / FPS, near);
                done += 1;
            }
            let mut c = Canvas::default();
            pet.draw(&mut c, scale, Outline::Sticker, true);
            cells.push(c);
        }
    }
    let (w, h) = (cells[0].width, cells[0].height);
    let (cw, ch, ox0, oy0) = (w * 7 / 10, h * 88 / 100, w * 15 / 100, h * 12 / 100);
    let mut pixels = vec![0u8; cw * SHOTS * ch * rows.len() * 3];
    for (i, c) in cells.iter().enumerate() {
        let (ox, oy) = (i % SHOTS * cw, i / SHOTS * ch);
        let bg = if (i / SHOTS).is_multiple_of(2) { [0x9Fu32, 0xC8, 0xD8] } else { [0xC9, 0xBF, 0xDD] };
        for y in 0..ch {
            for x in 0..cw {
                let p = c.pixels[(y + oy0) * w + x + ox0];
                let a = p >> 24;
                let o = ((oy + y) * cw * SHOTS + ox + x) * 3;
                for k in 0..3 {
                    pixels[o + k] = (((p >> (8 * k)) & 255) + bg[k] * (255 - a) / 255).min(255) as u8;
                }
            }
        }
    }
    let mut f = std::fs::File::create(out).unwrap();
    writeln!(f, "P6 {} {} 255", cw * SHOTS, ch * rows.len()).unwrap();
    f.write_all(&pixels).unwrap();
}
