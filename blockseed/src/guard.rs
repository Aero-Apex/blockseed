//! Apotheosis builds towers and dungeons near players, right through whatever stands there.
//! The game says which mod set a block and what was there before, so a building goes back as it was.
use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard};

/// A tower or a dungeon sets several hundred blocks in one tick, everything else in that mod a few.
const WHOLE: usize = 150;
/// So close to the block no tower stays, not even in empty sky. The mod sets them 55 blocks from the player.
const HOME: i32 = 24;
/// The same around the trial hall.
const HALL: ([i32; 2], i32) = ([0, 20_000], 224);
/// And around the middle of an island: beside it a tower may stand.
const ISLE: i32 = 34;
/// Who hears that a structure is gone again: everyone the mod may have told about it.
const HEARS: f64 = 160.0;

/// No drops and no neighbours that pop off: the lanterns of a tower would lie around.
fn quiet() -> BlockUpdateFlags { BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE | BlockUpdateFlags::SUPPRESS_DROPS | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS }

struct Old { dimension: String, pos: [i32; 3], state: BlockState, data: Option<Compound> }
static SEEN: LazyLock<Mutex<Vec<Old>>> = LazyLock::new(Default::default);
fn seen() -> MutexGuard<'static, Vec<Old>> { SEEN.lock().unwrap_or_else(|e| e.into_inner()) }

pub fn forget() { seen().clear(); BACK.lock().unwrap_or_else(|e| e.into_inner()).clear(); }
fn name(dimension: &LevelDimension) -> String {
    match dimension {
        LevelDimension::Overworld => "minecraft:overworld".into(),
        LevelDimension::Nether => "minecraft:the_nether".into(),
        LevelDimension::End => "minecraft:the_end".into(),
        LevelDimension::Custom(key) => key.to_string(),
    }
}

pub fn changed(event: &BlockChangedByEvent<'_>) {
    if !matches!(event.cause, BlockChangeCause::Mod { id } if id == "apotheosis") { return; }
    let mut seen = seen();
    if seen.len() < 4096 {
        seen.push(Old { dimension: name(&event.dimension), pos: [event.pos.x, event.pos.y, event.pos.z], state: event.old, data: event.old_block_entity.clone() });
    }
}

/// Whether a structure over these blocks has to go: something stood there, or it is too close to home.
pub fn unwanted(pos: [i32; 3], all_air: bool) -> bool {
    let near = |x: i32, z: i32, r: i32| (pos[0] - x).abs() <= r && (pos[2] - z).abs() <= r;
    !all_air || near(0, 0, HOME) || near(HALL.0[0], HALL.0[1], HALL.1)
}

/// What goes back in this tick: the drops went one tick earlier, or a hopper would swallow them again.
static BACK: Mutex<Vec<Old>> = Mutex::new(Vec::new());

pub fn tick(host: &mut dyn ServerHost) {
    let back = std::mem::take(&mut *BACK.lock().unwrap_or_else(|e| e.into_inner()));
    if !back.is_empty() { restore(host, &back); }
    let mut olds = { let mut s = seen(); if s.is_empty() { return; } std::mem::take(&mut *s) };
    // A tower writes some places twice: only what was there first counts.
    let mut first = std::collections::HashSet::new();
    olds.retain(|o| first.insert((o.dimension.clone(), o.pos)));
    if olds.len() < WHOLE { return; }
    let mid = olds[olds.len() / 2].pos;
    let air = |s: BlockState| { let id = s.block().id(&*host).to_string(); id == "minecraft:air" || id.ends_with("_air") };
    if !unwanted(mid, olds.iter().all(|o| air(o.state))) && !crate::isles::near(&*host, mid, ISLE) { fill(host, &olds); return; }
    for old in &olds {
        let Some(level) = host.level(&old.dimension) else { continue };
        // What was inside fell out when the tower came. Blocks that keep their things elsewhere say
        // nothing here: what they dropped stays, so that nothing is lost.
        if let Some(Tag::List(items)) = old.data.as_ref().and_then(|d| d.get(&"Items".into())) { sweep(host, level, old.pos, items); }
    }
    *BACK.lock().unwrap_or_else(|e| e.into_inner()) = olds;
}
/// What a chest gets besides its loot table: the first always, two of the rest. Early, middle and late phases.
const EXTRA: [&[(&str, u8)]; 3] = [
    &[("apotheosis:mysterious_scrap_metal", 4), ("apotheosis:timeworn_fabric", 2), ("metabees:bee_jar", 2), ("metabees:honey_drop", 8), ("metamobs:mob_net", 1)],
    &[("apotheosis:gem_dust", 6), ("apotheosis:timeworn_fabric", 4), ("apotheosis:luminous_crystal_shard", 1), ("metabees:tide_honey", 2), ("metamobs:mob_net", 2)],
    &[("apotheosis:luminous_crystal_shard", 3), ("apotheosis:gem_dust", 12), ("apotheosis:arcane_sands", 2), ("metabees:royal_honey", 1), ("metaae2:meta_crystal", 4)],
];
fn step(phase: i32) -> usize { match phase { ..5 => 0, 5..10 => 1, _ => 2 } }

/// Apotheosis leaves the chest and the spawner of what it builds empty, so a way there would be for nothing.
fn fill(host: &mut dyn ServerHost, olds: &[Old]) {
    use crate::isles::{get, roll, run};
    let step = step(get(&*host, "#phase"));
    let mods = host.loaded_mod_ids();
    for old in olds {
        let Some(level) = host.level(&old.dimension) else { continue };
        let Some(block) = level.block_state(&*host, old.pos).map(|s| s.block().id(&*host).to_string()) else { continue };
        let ([x, y, z], at) = (old.pos, format!("execute in {} run", old.dimension));
        if block == "minecraft:spawner" {
            // Dungeons lie deep down, towers don't.
            let who = if y < 40 { "skeleton" } else { "zombie" };
            run(host, &format!("{at} data merge block {x} {y} {z} {{SpawnData:{{entity:{{id:\"minecraft:{who}\"}}}}}}"));
        }
        if block != "minecraft:chest" { continue; }
        run(host, &format!("{at} loot insert {x} {y} {z} loot blockseed:tower/{step}"));
        let mut rest: Vec<_> = EXTRA[step].iter().filter(|e| mods.iter().any(|m| Some(m.as_str()) == e.0.split(':').next())).collect();
        if rest.is_empty() { continue; }
        let mut gifts = vec![rest.remove(0)];
        for turn in 0..2 { if !rest.is_empty() { gifts.push(rest.swap_remove(roll(rest.len(), old.pos, turn))); } }
        for (i, (item, count)) in gifts.iter().enumerate() { run(host, &format!("{at} item replace block {x} {y} {z} container.{} with {item} {count}", 18 + i)); }
    }
}
fn restore(host: &mut dyn ServerHost, olds: &[Old]) {
    let (mut back, mid) = (0, &olds[olds.len() / 2]);
    for old in olds {
        let Some(level) = host.level(&old.dimension) else { continue };
        if level.set_block(host, old.pos, old.state, quiet()) == Ok(true) { back += 1; }
        if let (Some(data), Some(there)) = (&old.data, host.block_entity(level, old.pos)) { let _ = there.replace_data(host, data.clone()); }
    }
    let _ = host.messages().console_log("blockseed", ConsoleLevel::Info, &format!("kept a structure of Apotheosis away from {:?}, {back} blocks back", mid.pos));
    // The mod has just written that it stands there. Without a word people look for it.
    let near: Vec<PlayerRef> = host.players().server_players().into_iter().filter(|p| {
        let there = p.dimension(&*host).is_some_and(|d| d.to_string() == mid.dimension);
        there && p.entity().position(&*host).is_some_and(|[x, _, z]| (x - f64::from(mid.pos[0])).hypot(z - f64::from(mid.pos[2])) < HEARS)
    }).collect();
    for player in near { let _ = player.tell(host, Text::translate("blockseed.guard.gone", vec![])); }
}
/// Removes just what fell out of a chest that has it back, and nothing else that lies there.
fn sweep(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], items: &[Tag]) {
    let mut back: std::collections::HashMap<String, i64> = Default::default();
    for item in items {
        let Tag::Compound(c) = item else { continue };
        let n = match c.get(&"count".into()) { Some(Tag::Int(n)) => i64::from(*n), Some(Tag::Byte(n)) => i64::from(*n), _ => 1 };
        if let Some(Tag::String(id)) = c.get(&"id".into()) { *back.entry(id.to_string_lossy()).or_default() += n; }
    }
    let mid = pos.map(|v| f64::from(v) + 0.5);
    for entity in level.entities_in(host, mid.map(|v| v - 3.0), mid.map(|v| v + 3.0)).unwrap_or_default() {
        let Some(stack) = host.item_entity(entity).and_then(|i| i.stack(&*host)) else { continue };
        let Some(left) = back.get_mut(&stack.item().id(&*host).to_string()) else { continue };
        let n = i64::from(stack.count());
        if *left >= n { *left -= n; entity.discard(host); }
    }
}

#[cfg(test)]
mod tests {
    use super::{step, unwanted};
    #[test]
    fn loot_grows_with_the_phase() { assert_eq!([0, 4, 5, 9, 10, 17].map(step), [0, 0, 1, 1, 2, 2]); }
    #[test]
    fn towers_stay_in_empty_sky_only() {
        assert!(!unwanted([-43, 65, -36], true));
        assert!(unwanted([-43, 65, -36], false));
        assert!(unwanted([5, 65, -20], true));
        assert!(unwanted([0, 100, 20_042], true));
        assert!(unwanted([5_000, 70, 5_000], false));
        assert!(!unwanted([5_000, 70, 5_000], true));
    }
}
