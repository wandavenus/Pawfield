use pitterpat_core::look::Look;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::Canvas;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, file, code, side] = args.as_slice() else {
        eprintln!("portrait out.pam fox.arctic.scarf 512");
        return;
    };
    let look = Look::parse(code).expect("a look code");
    let side: usize = side.parse().expect("a size in pixels");
    let pet = Pet::with_grain(look.species, look.coat, look.accessory, 1, 0.014);
    let mut canvas = Canvas::default();
    pet.draw_portrait(&mut canvas, side as f32 * 0.9, look.outline);
    let [_, top, _, bottom] = canvas.solid_bounds();
    if bottom - top > side {
        let fits = side as f32 / (bottom - top + 2) as f32;
        pet.draw_portrait(&mut canvas, side as f32 * 0.9 * fits, look.outline);
    }
    let [x0, y0, x1, y1] = canvas.solid_bounds().map(|v| v as i64);
    let (left, top) = ((x0 + x1 - side as i64) / 2, (y0 + y1 - side as i64) / 2);
    let mut out = std::fs::File::create(file).expect("a writable file");
    write!(out, "P7\nWIDTH {side}\nHEIGHT {side}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .expect("written");
    let mut bytes = Vec::with_capacity(side * side * 4);
    for y in top..top + side as i64 {
        for x in left..left + side as i64 {
            let inside = (0..canvas.width as i64).contains(&x) && (0..canvas.height as i64).contains(&y);
            let p = if inside { canvas.pixels[y as usize * canvas.width + x as usize] } else { 0 };
            let [r, g, b, a] = p.to_le_bytes();
            let whole = |v: u8| (u32::from(v) * 255 / u32::from(a.max(1))).min(255) as u8;
            bytes.extend([whole(r), whole(g), whole(b), a]);
        }
    }
    out.write_all(&bytes).expect("written");
}
