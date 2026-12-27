use pitterpat_core::{animals::Species, model::Model, raster::*, rig::Pose, wear::Accessory};
use std::time::Instant;

fn main() {
    for (scale, grain) in [(60.0, 0.027), (90.0, 0.027), (230.0, 0.027), (360.0, 0.018), (560.0, 0.014)] {
        let t = Instant::now();
        let m = Model::build_at(Species::Cat, 0, Accessory::Scarf, grain);
        let built = t.elapsed();
        let pose = Pose::rest(&m.blueprint);
        let mut c = Canvas::default();
        let shot = Shot { scale, outline: Outline::Sticker, shadow: true, fine: true };
        c.draw(&m, &pose, &shot);
        let t = Instant::now();
        for _ in 0..200 {
            c.draw(&m, &pose, &shot);
        }
        println!(
            "scale {scale}, grain {grain}: built {built:.1?}, {} triangles, {:.2?} a frame, {}x{}",
            m.body.triangles.len(),
            t.elapsed() / 200,
            c.width,
            c.height
        );
    }
}
