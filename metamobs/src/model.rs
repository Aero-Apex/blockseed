//! Creatures behind bars: vanilla's own models, kept by the game once each, turned slowly.
use crate::mobs::*;
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// By creature: its model and what lies over it. None for one the game has no model of.
static KEPT: Mutex<Option<HashMap<usize, [Option<KeptModel>; 2]>>> = Mutex::new(None);
static WANTED: Mutex<Vec<usize>> = Mutex::new(Vec::new());

pub fn index(id: &str) -> Option<usize> { MOBS.binary_search_by(|m| m.id.cmp(id)).ok() }
/// Hands the game the models that a cage asked for, two in a tick at most.
pub fn prepare(host: &mut dyn ClientHost) {
    let next: Vec<usize> = { let mut w = WANTED.lock().unwrap(); let n = w.len().min(2); w.drain(..n).collect() };
    for i in next {
        let m = &MOBS[i];
        let mut keep = |name: String, layer: &str| { let part = host.bake_layer(layer)?; host.keep_model(&Identifier::parse(&name).ok()?, &part).ok() };
        let short = m.id.trim_start_matches("minecraft:");
        let main = keep(format!("metamobs:{short}"), m.layer);
        let over = m.over.and_then(|(layer, _)| keep(format!("metamobs:{short}_over"), layer));
        KEPT.lock().unwrap().get_or_insert_default().insert(i, [main, over]);
    }
}
fn of(i: usize) -> Option<[Option<KeptModel>; 2]> {
    let found = KEPT.lock().unwrap().as_ref().and_then(|k| k.get(&i).copied());
    if found.is_none() { let mut w = WANTED.lock().unwrap(); if !w.contains(&i) { w.push(i); } }
    found
}
/// A creature standing at `at`, no wider and higher than `room` (in blocks). `hurt` from 0 to 1.
pub fn draw(d: &mut dyn BlockEntityDrawContext, i: usize, at: [f32; 3], room: [f32; 2], turn: f32, hurt: f32, wool: u32) -> bool {
    let Some([main, over]) = of(i) else { return false };
    let Some(main) = main else { return false };
    let m = &MOBS[i];
    // What turns needs room for its diagonal, but most creatures are long and thin.
    let size = (room[0] / (m.wide * 0.88)).min(room[1] / m.high).min(1.0 / 16.0 * 0.62) * 16.0;
    d.push();
    d.translate(at);
    d.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
    if hurt > 0.0 { d.rotate_about([0.0, 0.0, 1.0], 9.0 * hurt, [0.0; 3]); }
    d.scale([size, -size, -size]);
    d.translate([-m.mid[0] / 16.0, -m.mid[1] / 16.0, -m.mid[2] / 16.0]);
    let red = |c: u32| if hurt > 0.0 { let k = |s: u32| { let v = (c >> s & 255) as f32; (v * (1.0 - 0.6 * hurt)) as u32 }; (c & 0xFF_0000) | k(8) << 8 | k(0) } else { c };
    d.kept_model(main, &[], m.skin, red(0xFF_FFFF));
    if let (Some(over), Some((_, skin))) = (over, m.over) { d.kept_model(over, &[], skin, red(if m.id == "minecraft:sheep" { wool } else { 0xFF_FFFF })); }
    d.pop();
    true
}
