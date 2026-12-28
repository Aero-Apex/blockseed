//! What the four machines do once their frame is whole.
use crate::base::*;
use crate::frame::*;
use mod_api::*;

pub const RANGE: &str = "metamachines:range_card";
pub const HARVEST: &str = "metamachines:harvest_card";
/// Nine places for what goes in, nine for what comes out.
pub const IN: std::ops::Range<usize> = 0..9;
pub const OUT: std::ops::Range<usize> = 9..18;
pub const EACH: i64 = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Work { Bloom, Forge, Quarry, Star }
pub struct Kind { pub work: Work, pub id: &'static str, pub color: u32, pub holds: i64 }
pub static KINDS: [Kind; 4] = [
    Kind { work: Work::Bloom, id: "bloom_engine", color: 0xFF8C_E05A, holds: 0 },
    Kind { work: Work::Forge, id: "ember_forge", color: 0xFFFF_9A3C, holds: 2_000_000 },
    Kind { work: Work::Quarry, id: "sky_quarry", color: 0xFF5C_C8F2, holds: 20_000_000 },
    Kind { work: Work::Star, id: "star_reactor", color: 0xFFC8_8CFF, holds: 1_000_000_000 },
];
pub fn kind_of(block: &str) -> Option<&'static Kind> { KINDS.iter().find(|k| block.strip_prefix("metamachines:") == Some(k.id)) }

/// What the screen says about a machine: its mood and a text key.
pub mod said {
    pub const WORKS: i64 = 1;
    pub const NOTHING: i64 = 2;
    pub const POWER: i64 = 3;
    pub const FULL: i64 = 4;
    pub const OFF: i64 = 5;
    pub const PHASE: i64 = 6;
}

pub fn turn(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, kind: &Kind) {
    if due(pos, 20) {
        let whole = missing(host, level, pos).is_empty();
        let was = level.block_property(host, pos, "formed").as_deref() == Some("yes");
        if whole != was { form(host, level, pos, whole); }
        if !whole { return; }
        // A machine next door may have dimmed a part they share.
        if due(pos, 100) { light(host, level, pos, true); }
    } else if level.block_property(host, pos, "formed").as_deref() != Some("yes") { return; }
    let k = kept(host, pos);
    let word = if k.num("off") != 0 { if !due(pos, 10) { return; } said::OFF } else {
        match kind.work {
            Work::Bloom => match bloom(host, level, pos, &k) { Some(w) => w, None => return },
            Work::Forge => { if !due(pos, 10) { return; } forge(host, level, pos, &k) }
            Work::Quarry => { if !due(pos, 20) { return; } quarry(host, level, pos, &k) }
            Work::Star => star(host, level, pos, &k, kind.holds),
        }
    };
    let before = kept(host, pos).num("said");
    if before != word {
        change(host, pos, |k| k.set("said", word));
        mark(host, level, pos, "working", if word == said::WORKS { "yes" } else { "no" });
    }
    tell_all(host, pos, kind);
}
/// Sends the players what the heart of the machine shows.
pub fn tell_all(host: &mut dyn ServerHost, pos: Pos, kind: &Kind) {
    let k = kept(host, pos);
    let full = if kind.holds > 0 { (k.num("fe") * 20 / kind.holds) as i32 * 5 } else { 0 };
    show(host, pos, [("on".into(), Tag::Byte((k.num("said") == said::WORKS) as i8)), ("full".into(), Tag::Int(full)), ("shows".into(), Tag::String(k.word("shows").into()))].into());
}

// --- the Bloom Engine: real random ticks for every plant around it ---
pub fn reach(k: &Kept) -> i32 { if k.num("range") > 0 { 8 } else { 4 } }
pub fn boost(k: &Kept) -> i64 { 50 + 50 * k.num("cards") }
const LOW: i32 = -2;
const HIGH: i32 = 3;
fn plant(host: &dyn ServerHost, state: BlockState) -> bool {
    let b = state.block();
    ["minecraft:crops", "minecraft:saplings", "minecraft:bee_growables"].iter().any(|t| host.block_in_tag(b, t) == Some(true)) || {
        let id = b.id(host).to_string();
        matches!(id.as_str(), "minecraft:sugar_cane" | "minecraft:cactus" | "minecraft:bamboo" | "minecraft:bamboo_sapling" | "minecraft:kelp" | "minecraft:nether_wart" | "minecraft:cocoa"
            | "minecraft:chorus_flower" | "minecraft:budding_amethyst" | "minecraft:cave_vines" | "minecraft:cave_vines_plant" | "minecraft:brown_mushroom" | "minecraft:red_mushroom" | "minecraft:sweet_berry_bush")
            || id.starts_with("ae2:") && id.ends_with("budding_quartz")
    }
}
fn bloom(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, k: &Kept) -> Option<i64> {
    let r = reach(k);
    let (side, tall) = (i64::from(2 * r + 1), i64::from(HIGH - LOW + 1));
    let spots = side * side * tall;
    // The game itself ticks three of the 4096 blocks of a chunk section each tick; this adds `boost` percent.
    let times = about(spots as f64 * 3.0 / 4096.0 * boost(k) as f64 / 100.0);
    let spot = |n: i64| [pos[0] - r + (n % side) as i32, pos[1] + LOW + (n / (side * side)) as i32, pos[2] - r + (n / side % side) as i32];
    for _ in 0..times.min(64) {
        let at = spot(below(spots as u64) as i64);
        let Some(state) = level.block_state(host, at) else { continue };
        if !plant(host, state) || !level.block_random_tick(host, at) { continue; }
        if level.block_state(host, at) != Some(state) { sparks(host, level, "minecraft:happy_villager", mid(at), 0.3, 3); }
    }
    // The harvest looks at a twentieth of the field each tick.
    if k.num("harvest") > 0 {
        let step = spots / 20 + 1;
        let from = now().rem_euclid(20) * step;
        for n in from..(from + step).min(spots) { reap(host, level, pos, spot(n)); }
        if due(pos, 20) { hand_on(host, level, pos, OUT, 1); }
    }
    if !due(pos, 100) { return None; }
    // Is there anything that still grows?
    let grows = |s: BlockState| plant(host, s) && match level_age(host, s) { Some(age) => s.with(&host.block_states(), "age", &(age + 1).to_string()).is_ok(), None => true };
    Some(if (0..spots).any(|n| level.block_state(host, spot(n)).is_some_and(grows)) { said::WORKS } else { said::NOTHING })
}
/// How old a plant is, if it has an age.
fn level_age(host: &dyn ServerHost, state: BlockState) -> Option<i32> { state.property(&host.block_states(), "age").ok().flatten().and_then(|a| a.parse().ok()) }
/// Harvests one ripe plant and plants it again.
fn reap(host: &mut dyn ServerHost, level: LevelRef, core: Pos, at: Pos) {
    let Some(state) = level.block_state(host, at) else { return };
    if !plant(host, state) { let id = state.block().id(&*host).to_string(); if id != "minecraft:pumpkin" && id != "minecraft:melon" { return; } return cut(host, level, core, at, None); }
    let id = state.block().id(&*host).to_string();
    if matches!(id.as_str(), "minecraft:sugar_cane" | "minecraft:cactus" | "minecraft:bamboo" | "minecraft:kelp") {
        if block_at(host, level, [at[0], at[1] - 1, at[2]]) == id { cut(host, level, core, at, None); }
        return;
    }
    let Some(age) = level.block_property(host, at, "age").and_then(|a| a.parse::<i32>().ok()) else { return };
    let states = host.block_states();
    // Ripe is what has no next step.
    if state.with(&states, "age", &(age + 1).to_string()).is_ok() || age == 0 { return; }
    let Ok(young) = state.with(&states, "age", "0") else { return };
    drop(states);
    cut(host, level, core, at, Some(young));
}
fn cut(host: &mut dyn ServerHost, level: LevelRef, core: Pos, at: Pos, young: Option<BlockState>) {
    let Ok(Some(drops)) = level.block_drops(host, at, None, None) else { return };
    let mut things: Vec<Thing> = drops.iter().map(|s| Thing::of(&*host, s)).collect();
    if young.is_some() {
        // One seed stays in the ground.
let seed = |t: &Thing| { let short = t.id.split(':').next_back().unwrap_or(""); if short.contains("seed") { 2 } else { i32::from(["wart", "carrot", "potato", "cocoa_beans"].iter().any(|s| short.ends_with(s))) } };
        if let Some(t) = things.iter_mut().filter(|t| t.n > 0 && seed(t) > 0).max_by_key(|t| seed(t)) { t.n -= 1; }
    }
    let mut k = (*kept(host, core)).clone();
    if !things.iter().filter(|t| t.n > 0).all(|t| k.put(OUT, t, 1024) == 0) { return; }
    let state = level.block_state(host, at);
    let done = match young { Some(y) => level.set_block(host, at, y, BlockUpdateFlags::CLIENTS) == Ok(true), None => level.destroy_block(host, at, false, None, false).is_ok() };
    if done {
        keep(host, core, k);
        if let (Some(state), true) = (state, below(3) == 0) { let _ = level.block_break_effect(host, at, state); }
    }
}

// --- the Ember Forge: nine stacks at once ---
pub const HEAT: i64 = 400;
fn ore(id: &str) -> bool { let short = id.split(':').next_back().unwrap_or(""); short.starts_with("raw_") || short.ends_with("_ore") || short == "ancient_debris" }
/// Quarters of an ingot each ore gives: two whole ones, and half a one more with every two cards.
pub fn gives(cards: i64) -> i64 { 8 + cards.min(CARDS) }
fn forge(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, k: &Kept) -> i64 {
    if k.num("auto") > 0 && due(pos, 20) { feed(host, level, pos); }
    let mut k = (*kept(host, pos)).clone();
    let before = k.clone();
    let most = 1i64 << k.num("cards");
    let (mut worked, mut why) = (false, said::NOTHING);
    let Ok(smelting) = Identifier::parse("minecraft:smelting") else { return why };
    for i in IN {
        let t = k.slot(i).clone();
        if t.empty() { continue; }
        let Some(one) = t.stack(&*host, 1) else { continue };
        let Ok(Some(hit)) = level.recipe_for(&*host, &smelting, &RecipeInput::Single(one)) else { continue };
        let n = most.min(t.n).min(k.num("fe") / HEAT);
        if n < 1 { why = said::POWER; continue; }
        let out = Thing::of(&*host, &hit.output);
        let quarters = if ore(&t.id) { gives(k.num("cards")) } else { 4 };
        let many = about(n as f64 * out.n as f64 * quarters as f64 / 4.0);
        let made = Thing { n: many, ..out };
        // What has no room waits. The other slots go on, and what they made stays.
        let mut next = k.clone();
        if made.n > 0 && next.put(OUT, &made, 1024) > 0 { why = said::FULL; continue; }
        k = next;
        k.take(i, n);
        k.add("fe", -n * HEAT);
        k.say("shows", made.id);
        worked = true;
    }
    if k != before { keep(host, pos, k); }
    hand_on(host, level, pos, OUT, 1);
    if worked && due(pos, 40) { ring(host, level, pos, "minecraft:block.blastfurnace.fire_crackle", 0.6, 0.9); }
    if worked { said::WORKS } else { why }
}
/// Fetches ores out of the vault nearby.
fn feed(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let Some(at) = vault(host, level, pos) else { return };
    for (id, n) in list(host, level, at) {
        if !ore(&id) { continue; }
        let k = kept(host, pos);
        let have: i64 = IN.map(|i| k.slot(i)).filter(|s| s.id == id).map(|s| s.n).sum();
        let want = (64 - have).min(n);
        let t = Thing::new(id.clone(), want);
        if want < 1 || !k.room(IN, &t, EACH) { continue; }
        let came = fetch(host, level, at, &id, want);
        change(host, pos, |k| k.put(IN, &Thing::new(id, came), EACH));
    }
}

// --- the Sky Quarry: ores of the phases that are done, out of power ---
/// The phase that has to be done first, the item, how often it comes and what one costs.
pub static ORES: [(i32, &str, i64); 17] = [
    (3, "minecraft:cobblestone", 500), (3, "minecraft:coal", 1_000), (3, "minecraft:raw_copper", 1_500), (3, "minecraft:raw_iron", 2_000),
    (4, "minecraft:redstone", 2_000), (4, "minecraft:raw_gold", 5_000), (5, "minecraft:lapis_lazuli", 3_000), (5, "minecraft:sand", 500),
    (7, "minecraft:emerald", 20_000), (8, "minecraft:clay_ball", 500), (9, "minecraft:amethyst_shard", 4_000), (9, "minecraft:diamond", 25_000),
    (10, "minecraft:quartz", 4_000), (10, "minecraft:glowstone_dust", 3_000), (11, "ae2:certus_quartz_crystal", 8_000), (10, "minecraft:netherite_scrap", 400_000), (13, "minecraft:ender_pearl", 40_000),
];
/// Phases that are done: all of them in worlds without the block.
pub fn done(host: &dyn ServerHost) -> i32 { if host.scoreboard_score("#world", "bs") == Some(1) { host.scoreboard_score("#phase", "bs").unwrap_or(0) } else { 99 } }
fn quarry(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, k: &Kept) -> i64 {
    let i = k.num("ore").clamp(0, ORES.len() as i64 - 1) as usize;
    let (phase, id, cost) = ORES[i];
    if done(host) < phase || !known(&*host, id) { return said::PHASE; }
    hand_on(host, level, pos, OUT, 1);
    let mut k = (*kept(host, pos)).clone();
    // Dear things come one by one, cheap ones by the dozen: a turn may use so much power.
    let most = 10_000i64 << (2 * k.num("cards"));
    let wish = most as f64 / cost as f64;
    if k.num("fe") < cost { return said::POWER; }
    let n = about(wish).min(k.num("fe") / cost).min(1024);
    if n < 1 { return said::WORKS; }
    let t = Thing::new(id, n);
    let left = k.put(OUT, &t, 1024);
    if left == n { return said::FULL; }
    k.add("fe", -(n - left) * cost);
    keep(host, pos, k);
    if due(pos, 60) { ring(host, level, pos, "minecraft:block.beacon.ambient", 0.7, 1.7); }
    said::WORKS
}

// --- the Star Reactor ---
/// Fuel and how many ticks one burns.
pub const FUELS: [(&str, i64); 4] = [("minecraft:nether_star", 12_000), ("minecraft:honeycomb_block", 480), ("minecraft:honeycomb", 100), ("minecraft:blaze_rod", 60)];
pub fn burns(id: &str) -> i64 { FUELS.iter().find(|(f, _)| *f == id).map_or(if id.starts_with("metabees:") && id.ends_with("_comb") { 300 } else { 0 }, |(_, t)| *t) }
pub fn makes(cards: i64) -> i64 { 100_000 + 50_000 * cards }
fn star(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, k: &Kept, holds: i64) -> i64 {
    let mut n = k.clone();
    let full = n.num("fe") >= holds;
    if !full && n.num("burn") < 1 {
        if let Some(i) = IN.clone().find(|i| burns(&n.slot(*i).id) > 0) {
            let t = burns(&n.take(i, 1).id);
            n.set("burn", t);
            n.set("burn_most", t);
            ring(host, level, pos, "minecraft:entity.blaze.shoot", 0.4, 0.6);
        }
    }
    let on = !full && n.num("burn") > 0;
    if on { n.add("burn", -1); let fe = (n.num("fe") + makes(n.num("cards"))).min(holds); n.set("fe", fe); }
    // Out through the middle of every side.
    let ways: [(Pos, Direction); 5] = [([2, 1, 0], Direction::West), ([-2, 1, 0], Direction::East), ([0, 1, 2], Direction::North), ([0, 1, -2], Direction::South), ([0, -1, 0], Direction::Up)];
    if n.num("fe") > 0 {
        // Everyone who takes power gets the same share; what one leaves goes to the next.
        let takers: Vec<_> = ways.into_iter().filter_map(|(way, side)| level.capability(host, &ENERGY, plus(pos, way), Some(side))).collect();
        for (i, there) in takers.iter().enumerate() {
            let most = (n.num("fe") / (takers.len() - i) as i64).min(5_000_000);
            if most < 1 { break; }
            let went = host.transaction(|host, tx| Ok::<_, ()>(there.insert(host, tx, told(most)))).unwrap_or(0);
            n.add("fe", -i64::from(went));
        }
    }
    if n != *k { keep(host, pos, n); }
    if on && due(pos, 80) { ring(host, level, pos, "minecraft:block.conduit.ambient", 0.8, 0.7); }
    if on { said::WORKS } else if full { said::FULL } else { said::NOTHING }
}
