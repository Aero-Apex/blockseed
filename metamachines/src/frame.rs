//! The 3 by 3 by 3 frame all machines share: what belongs where, and which machine a part is of.
use crate::base::*;
use mod_api::*;

/// A place in the frame, from the core, and the block that belongs there.
pub const SHAPE: [(Pos, &str); 25] = {
    const F: &str = "metamachines:meta_frame";
    const G: &str = "metamachines:meta_glass";
    [
        ([-1, 0, -1], F), ([0, 0, -1], F), ([1, 0, -1], F), ([-1, 0, 0], F), ([1, 0, 0], F), ([-1, 0, 1], F), ([0, 0, 1], F), ([1, 0, 1], F),
        ([-1, 1, -1], F), ([0, 1, -1], G), ([1, 1, -1], F), ([-1, 1, 0], G), ([1, 1, 0], G), ([-1, 1, 1], F), ([0, 1, 1], G), ([1, 1, 1], F),
        ([-1, 2, -1], F), ([0, 2, -1], G), ([1, 2, -1], F), ([-1, 2, 0], G), ([0, 2, 0], "metamachines:meta_lens"), ([1, 2, 0], G), ([-1, 2, 1], F), ([0, 2, 1], G), ([1, 2, 1], F),
    ]
};
pub const PARTS: [&str; 3] = ["meta_frame", "meta_glass", "meta_lens"];
pub fn plus(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }

/// What is still missing around a core: empty when the machine is whole.
pub fn missing(host: &dyn ServerHost, level: LevelRef, core: Pos) -> Vec<(Pos, &'static str)> {
    let mut out: Vec<(Pos, &'static str)> = SHAPE.iter().filter(|(at, id)| block_at(host, level, plus(core, *at)) != *id).copied().collect();
    if !block_at(host, level, plus(core, [0, 1, 0])).ends_with("air") { out.push(([0, 1, 0], "")); }
    out
}
/// The core of the machine that the part at `pos` belongs to.
pub fn core_of(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> Option<Pos> {
    let near = level.block_entities(host, [pos[0] - 1, pos[1] - 2, pos[2] - 1], [pos[0] + 2, pos[1] + 1, pos[2] + 2])?;     // the far edge is left out
    near.into_iter().find(|b| b.id.starts_with("metamachines:") && level.block_property(host, b.pos, "formed").as_deref() == Some("yes")).map(|b| b.pos)
}
/// Lights a machine up when it is whole, and dims it when a part is gone.
pub fn form(host: &mut dyn ServerHost, level: LevelRef, core: Pos, whole: bool) {
    light(host, level, core, whole);
    let heart = [f64::from(core[0]) + 0.5, f64::from(core[1]) + 1.5, f64::from(core[2]) + 0.5];
    if whole {
        ring(host, level, core, "minecraft:block.beacon.activate", 0.9, 1.35);
        ring(host, level, core, "minecraft:block.amethyst_block.chime", 1.0, 0.8);
        sparks(host, level, "minecraft:end_rod", heart, 1.1, 60);
    } else {
        ring(host, level, core, "minecraft:block.beacon.deactivate", 0.7, 1.2);
    }
}
pub fn light(host: &mut dyn ServerHost, level: LevelRef, core: Pos, whole: bool) {
    let word = if whole { "yes" } else { "no" };
    for (at, _) in SHAPE { mark(host, level, plus(core, at), "formed", word); }
    mark(host, level, core, "formed", word);
}
/// Cores that were taken away: their frames go dark in the next tick.
pub static GONE: std::sync::Mutex<Vec<Pos>> = std::sync::Mutex::new(Vec::new());
pub fn darken(host: &mut dyn ServerHost) {
    let gone = std::mem::take(&mut *GONE.lock().unwrap());
    for pos in gone {
        for dim in homes(pos) {
            let Some(level) = host.level(dim) else { continue };
            if !block_at(host, level, pos).starts_with("metamachines:") { form(host, level, pos, false); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_frame_is_a_cube_with_a_free_heart() {
        let mut all: Vec<Pos> = SHAPE.iter().map(|s| s.0).collect();
        all.extend([[0, 0, 0], [0, 1, 0]]);
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 27);
        let count = |id: &str| SHAPE.iter().filter(|s| s.1.ends_with(id)).count();
        assert_eq!((count("meta_frame"), count("meta_glass"), count("meta_lens")), (16, 8, 1));
        // A machine looks the same from all four sides.
        for (at, id) in SHAPE { assert!(SHAPE.contains(&([-at[2], at[1], at[0]], id))); }
    }
}
