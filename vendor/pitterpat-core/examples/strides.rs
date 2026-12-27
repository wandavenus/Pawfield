use pitterpat_core::animals::Species;
use pitterpat_core::glam::vec2;
use pitterpat_core::policy::Policy;
use pitterpat_core::{pet::*, raster::*, wear::Accessory};
use std::io::Write;

const SHOTS: usize = 10;
const EVERY: usize = 3;
const FPS: f32 = 60.0;
const PACES: [f32; 4] = [0.3, 0.5, 0.75, 1.0];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, who) = (&args[1], Species::from_id(&args[2]).unwrap_or_default());
    let scale: f32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(62.0);
    let gait = args.get(4).and_then(|folder| std::fs::read(format!("{folder}/{}.gait", who.id())).ok());
    let mut cells = vec![];
    for pace in PACES {
        let mut pet = Pet::new(who, 0, Accessory::None, 5);
        if let Some(policy) = gait.as_ref().and_then(|bytes| Policy::decode(bytes)) {
            pet.race_with(policy);
        }
        pet.temper.speed = pace;
        pet.set_off();
        let far = Input { pointer: Some(vec2(40.0, 0.0)), ..Input::default() };
        for _ in 0..150 {
            pet.update(1.0 / FPS, far);
        }
        for _ in 0..SHOTS {
            for _ in 0..EVERY {
                pet.update(1.0 / FPS, far);
            }
            let mut c = Canvas::default();
            pet.draw(&mut c, scale, Outline::Sticker, true);
            cells.push(c);
        }
    }
    let (w, h) = (cells[0].width, cells[0].height);
    let (cw, ch, left, top) = (w * 7 / 10, h * 7 / 10, w * 15 / 100, h * 22 / 100);
    let mut pixels = vec![0u8; cw * SHOTS * ch * PACES.len() * 3];
    for (i, c) in cells.iter().enumerate() {
        let (ox, oy) = (i % SHOTS * cw, i / SHOTS * ch);
        for y in 0..ch {
            for x in 0..cw {
                let p = c.pixels[(y + top) * w + x + left];
                let a = p >> 24;
                let o = ((oy + y) * cw * SHOTS + ox + x) * 3;
                for (k, bg) in [0xD9u32, 0xE6, 0xEC].into_iter().enumerate() {
                    pixels[o + k] = (((p >> (8 * k)) & 255) + bg * (255 - a) / 255).min(255) as u8;
                }
            }
        }
    }
    let mut f = std::fs::File::create(out).unwrap();
    writeln!(f, "P6 {} {} 255", cw * SHOTS, ch * PACES.len()).unwrap();
    f.write_all(&pixels).unwrap();
}
