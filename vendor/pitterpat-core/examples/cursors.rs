use pitterpat_core::cursor::*;
use std::io::Write;

fn main() {
    let side = 96;
    let (wide, tall) = (side * 6, side * 2);
    let mut out = vec![0u8; wide * tall * 4];
    for (row, shape) in Shape::ALL.into_iter().enumerate() {
        for (column, colour) in Colour::ALL.into_iter().enumerate() {
            let art = Cursor { shape, colour }.art(side);
            for (i, p) in art.pixels.iter().enumerate() {
                let at = ((row * side + i / side) * wide + column * side + i % side) * 4;
                out[at..at + 4].copy_from_slice(&p.to_le_bytes());
            }
        }
    }
    let mut f =
        std::fs::File::create(std::env::args().nth(1).expect("a file name")).expect("a writable file");
    write!(f, "P7\nWIDTH {wide}\nHEIGHT {tall}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")
        .expect("written");
    f.write_all(&out).expect("written");
}
