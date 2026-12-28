//! What a machine draws besides its blocks: the missing parts as small ghosts, and the heart in the middle.
use crate::frame::*;
use crate::work::Work;
use mod_api::*;

/// A box around the middle, `r` texels each way, that shines by itself.
pub fn gem(d: &mut dyn BlockEntityDrawContext, sprite: &str, r: f32, tint: u32) {
    d.cube([-r, -r, -r], [r, r, r], [Some(CubeFace::new(sprite).with_uv([0.0, 0.0, 16.0, 16.0])); 6], tint);
}
fn turned(d: &mut dyn BlockEntityDrawContext, axis: [f32; 3], degrees: f32, run: &mut dyn FnMut(&mut dyn BlockEntityDrawContext)) {
    d.push();
    d.rotate_about(axis, degrees, [0.0; 3]);
    run(d);
    d.pop();
}
/// The parts that are missing, half their size and breathing softly.
pub fn ghosts(host: &dyn ClientHost, core: [i32; 3], d: &mut dyn BlockEntityDrawContext) {
    let Some(level) = host.level(host.dimension()) else { return };
    let t = d.animation_time() as f32 / 20.0;
    d.unlit(true);
    for (at, id) in SHAPE {
        let there = level.block(host, plus(core, at)).map(|b| b.id(host).to_string());
        if there.as_deref() == Some(id) { continue; }
        let wrong = there.is_some_and(|b| !b.ends_with("air"));
        let Some(block) = host.block_key(id) else { continue };
        let s = if wrong { 1.04 } else { 0.42 + 0.05 * (t * 2.4 + (at[0] + at[1] + at[2]) as f32).sin() };
        d.push();
        d.translate([at[0] as f32 + 0.5, at[1] as f32 + 0.5, at[2] as f32 + 0.5]);
        // Something else stands here: a red box around it says so.
        if wrong { d.scale([s; 3]); gem(d, "metamachines:block/wrong", 8.0, 0xFF_FFFF); } else {
            d.scale([s; 3]);
            d.translate([-0.5; 3]);
            d.block(block, &[]);
        }
        d.pop();
    }
    d.unlit(false);
}
/// The heart of a whole machine, one block above its core.
pub fn heart(work: Work, on: bool, full: f32, item: Option<&ItemStack>, d: &mut dyn BlockEntityDrawContext) {
    let t = d.animation_time() as f32;
    let speed = if on { 1.0 } else { 0.12 };
    let beat = if on { 1.0 + 0.06 * (t * 0.18).sin() } else { 0.9 };
    d.push();
    d.translate([0.5, 1.5 + 0.05 * (t * 0.07).sin(), 0.5]);
    d.unlit(true);
    match work {
        Work::Bloom => {
            d.scale([beat; 3]);
            turned(d, [0.0, 1.0, 0.0], t * 1.8 * speed, &mut |d| turned(d, [1.0, 0.0, 1.0], 54.7, &mut |d| gem(d, "metamachines:block/heart_bloom", 3.5, 0xFF_FFFF)));
            // Four leaves go round it.
            for i in 0..4 {
                turned(d, [0.0, 1.0, 0.0], t * -2.6 * speed + i as f32 * 90.0, &mut |d| {
                    d.translate([0.46, 0.10 * (t * 0.1 + i as f32 * 1.6).sin(), 0.0]);
                    d.rotate_about([0.0, 0.0, 1.0], 45.0, [0.0; 3]);
                    gem(d, "metamachines:block/heart_bloom", 1.0, 0xC8_FF9E);
                });
            }
        }
        Work::Forge => {
            d.push();
            d.scale([0.9 * beat; 3]);
            turned(d, [0.0, 1.0, 0.0], t * 2.2 * speed, &mut |d| gem(d, "metamachines:block/heart_ember", if on { 4.0 } else { 3.0 }, if on { 0xFF_FFFF } else { 0x7A_6258 }));
            d.pop();
            if let Some(stack) = item {
                for i in 0..3 {
                    turned(d, [0.0, 1.0, 0.0], t * -3.0 * speed + i as f32 * 120.0, &mut |d| { d.translate([0.52, 0.0, 0.0]); d.scale([0.42; 3]); let _ = d.item(stack, ItemDisplayContext::Fixed, None, 0); });
                }
            }
        }
        Work::Quarry => {
            // A small world with what it digs for around it.
            turned(d, [0.2, 1.0, 0.0], t * 1.1 * speed, &mut |d| gem(d, "metamachines:block/heart_sky", 4.0 * beat, 0xFF_FFFF));
            for (i, axis) in [[1.0, 0.25, 0.0], [0.0, 0.25, 1.0]].into_iter().enumerate() {
                turned(d, axis, t * 3.4 * speed + i as f32 * 40.0, &mut |d| for (a, b) in [([-7.0, -0.5, -7.0], [7.0, 0.5, -6.0]), ([-7.0, -0.5, 6.0], [7.0, 0.5, 7.0]), ([-7.0, -0.5, -6.0], [-6.0, 0.5, 6.0]), ([6.0, -0.5, -6.0], [7.0, 0.5, 6.0])] {
                    d.cube(a, b, [Some(CubeFace::new("metamachines:block/heart_ring").with_uv([0.0, 0.0, 16.0, 1.0])); 6], 0xFF_FFFF);
                });
            }
            if let Some(stack) = item { d.push(); d.translate([0.0, 0.42, 0.0]); d.rotate_about([0.0, 1.0, 0.0], t * 2.0, [0.0; 3]); d.scale([0.34; 3]); let _ = d.item(stack, ItemDisplayContext::Fixed, None, 0); d.pop(); }
        }
        Work::Star => {
            // Three boxes turned into each other make a star; it grows as it fills.
            let size = 2.6 + 1.6 * full;
            for (i, (axis, by)) in [([0.0, 1.0, 0.0], 3.0), ([1.0, 1.0, 0.0], -2.3), ([0.0, 1.0, 1.0], 1.7)].into_iter().enumerate() {
                let tint = if on { [0xFF_FFFF, 0xF0_D8FF, 0xD9_B0FF][i] } else { [0x6E_6580, 0x5E_5670, 0x50_4860][i] };
                turned(d, axis, t * by * speed + i as f32 * 30.0, &mut |d| gem(d, "metamachines:block/heart_star", size * beat, tint));
            }
        }
    }
    d.unlit(false);
    d.pop();
}
