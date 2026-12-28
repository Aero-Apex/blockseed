//! The six sky islands. Each one is built the first time somebody goes there, in empty sky far from the
//! block. The scoreboard keeps where it stands: `#isle0` is 1 once it is there, `#isle0x` and `#isle0z` its middle.
use crate::data::ISLES;
use crate::model::{Isle, Spot};
use mod_api::*;
use std::sync::{LazyLock, Mutex};

const HIGH: i32 = 100;
/// How far from the block the ring of islands is, and how much further it looks when a place is taken.
const FAR: f64 = 620.0;
const FURTHER: f64 = 208.0;
/// Seconds until a boss is back.
const BACK: i32 = 1200;

/// A place that is being made ready, and who waits for it.
struct Trip { isle: usize, attempt: u32, at: [i32; 2], waits: Vec<u128>, ticks: u32, stood: bool }
#[derive(Default)]
struct Isles { trips: Vec<Trip>, empty: [u8; 6], lonely: [u16; 6], clock: u32 }
static NOW: LazyLock<Mutex<Isles>> = LazyLock::new(Default::default);

pub fn forget() { *NOW.lock().unwrap() = Isles::default(); }
pub fn run(host: &mut dyn ServerHost, line: &str) -> bool { host.commands().run_command(line) }
fn at(host: &mut dyn ServerHost, [x, y, z]: Spot, line: &str) -> bool { run(host, &format!("execute in minecraft:overworld positioned {x} {y} {z} run {line}")) }
pub fn get(host: &dyn ServerHost, key: &str) -> i32 { host.scoreboard_score(key, "bs").unwrap_or(0) }
fn set(host: &mut dyn ServerHost, key: &str, n: i32) { run(host, &format!("scoreboard players set {key} bs {n}")); }
fn uuid(id: u128) -> String { let h = format!("{id:032x}"); format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]) }
fn place(n: usize, attempt: u32) -> [i32; 2] {
    let turn = (n as f64 * 60.0 + 30.0).to_radians();
    let r = FAR + FURTHER * f64::from(attempt);
    [(turn.cos() * r).round() as i32, (turn.sin() * r).round() as i32]
}
fn middle(host: &dyn ServerHost, n: usize) -> Option<[i32; 2]> { (get(host, &format!("#isle{n}")) > 0).then(|| [get(host, &format!("#isle{n}x")), get(host, &format!("#isle{n}z"))]) }
fn on([x, z]: [i32; 2], p: Spot) -> Spot { [x + p[0], HIGH + p[1], z + p[2]] }

/// Whether this column is that close to the middle of an island.
pub fn near(host: &dyn ServerHost, pos: Spot, r: i32) -> bool {
    (0..ISLES.len()).filter_map(|n| middle(host, n)).any(|[x, z]| (pos[0] - x).abs() < r && (pos[2] - z).abs() < r)
}
/// What the book shows: minutes until each boss is back, 255 while it fights.
pub fn waits(host: &dyn ServerHost) -> Vec<u8> {
    (0..ISLES.len()).map(|n| if get(host, &format!("#isle{n}f")) == 1 { 255 } else { (get(host, &format!("#isle{n}w")).max(0) as u32).div_ceil(60).min(200) as u8 }).collect()
}
/// Whether a player is on one of the islands.
pub fn away(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let Some([x, _, z]) = player.entity().position(host) else { return false };
    player.dimension(host).is_some_and(|d| d.to_string() == "minecraft:overworld") && near(host, [x as i32, 0, z as i32], 72)
}

pub fn go(host: &mut dyn ServerHost, player: PlayerRef, n: usize) {
    if n >= ISLES.len() || get(host, "#phase") < i32::from(ISLES[n].opens) { return; }
    if let Some(m) = middle(host, n) { arrive(host, player.uuid(), n, m); return; }
    let mut now = NOW.lock().unwrap();
    if let Some(t) = now.trips.iter_mut().find(|t| t.isle == n) { if !t.waits.contains(&player.uuid()) { t.waits.push(player.uuid()); } return; }
    let m = place(n, 0);
    now.trips.push(Trip { isle: n, attempt: 0, at: m, waits: vec![player.uuid()], ticks: 0, stood: false });
    drop(now);
    hold(host, m, true);
    let _ = player.action_bar(host, Text::translate("blockseed.isle.rises", vec![]));
}
fn hold(host: &mut dyn ServerHost, [x, z]: [i32; 2], on: bool) {
    run(host, &format!("execute in minecraft:overworld run forceload {} {} {} {} {}", if on { "add" } else { "remove" }, x - 32, z - 32, x + 32, z + 32));
}
fn arrive(host: &mut dyn ServerHost, player: u128, n: usize, m: [i32; 2]) {
    let ([x, y, z], [bx, _, bz]) = (on(m, ISLES[n].arrive), on(m, ISLES[n].boss));
    // The island is in front of whoever arrives.
    let yaw = f64::from(-(bx - x)).atan2(f64::from(bz - z)).to_degrees();
    let who = uuid(player);
    run(host, &format!("execute in minecraft:overworld run tp {who} {x}.5 {y} {z}.5 {yaw:.0} 0"));
    run(host, &format!("execute as {who} at @s run function blockseed:isle/{n}/come"));
}

pub fn tick(host: &mut dyn ServerHost) {
    let trips = std::mem::take(&mut NOW.lock().unwrap().trips);
    for trip in trips { if let Some(trip) = travel(host, trip) { NOW.lock().unwrap().trips.push(trip); } }
    let clock = { let mut now = NOW.lock().unwrap(); now.clock += 1; now.clock };
    if clock % 20 == 0 && get(host, "#world") == 1 { for n in 0..ISLES.len() { second(host, n, clock / 20); } }
}

/// One step of building an island: wait for the land, look whether the sky is empty, build, bring everyone there.
fn travel(host: &mut dyn ServerHost, mut t: Trip) -> Option<Trip> {
    t.ticks += 1;
    if t.ticks % 5 != 0 { return Some(t); }
    let Some(level) = host.level("minecraft:overworld") else { return Some(t) };
    let isle = &ISLES[t.isle];
    if t.stood {
        // It stands: now the chests can be filled and the players come.
        fill(host, isle, t.isle, t.at);
        hold(host, t.at, false);
        let [x, z] = t.at;
        for (key, v) in [("", 1), ("x", x), ("z", z)] { set(host, &format!("#isle{}{key}", t.isle), v); }
        for player in &t.waits { arrive(host, *player, t.isle, t.at); }
        return None;
    }
    let edge = [[-32, -32], [32, -32], [-32, 32], [32, 32], [0, 0]];
    if edge.iter().any(|[x, z]| level.block_state(&*host, on(t.at, [*x, 0, *z])).is_none()) { if t.ticks > 1200 { hold(host, t.at, false); return None; } return Some(t); }
    let free = (isle.lo[1] - 6..isle.lo[1] + isle.size[1] + 6).step_by(3).all(|y| (-31..=31).step_by(3).all(|x| (-31..=31).step_by(3).all(|z| level.block_state(&*host, on(t.at, [x, y, z])).is_none_or(|s| { let id = s.block().id(&*host).to_string(); id == "minecraft:air" || id.ends_with("_air") }))));
    if !free {
        // Somebody built here already: the island keeps away from it.
        hold(host, t.at, false);
        if t.attempt >= 24 { return None; }
        t.attempt += 1;
        t.at = place(t.isle, t.attempt);
        t.ticks = 0;
        hold(host, t.at, true);
        return Some(t);
    }
    let [x, y, z] = on(t.at, isle.lo);
    t.stood = run(host, &format!("execute in minecraft:overworld run place template blockseed:isle/{} {x} {y} {z}", isle.id));
    if !t.stood { hold(host, t.at, false); return None; }
    Some(t)
}
/// A number that looks random, from where and when it is asked for.
pub fn roll(below: usize, pos: Spot, turn: u64) -> usize {
    let clock = u64::from(NOW.lock().unwrap().clock);
    let mut v = pos.iter().fold(turn.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ clock.rotate_left(32), |v, p| (v ^ *p as u32 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    v ^= v >> 30;
    v = v.wrapping_mul(0x94D0_49BB_1331_11EB);
    ((v ^ v >> 31) >> 8) as usize % below.max(1)
}
fn fill(host: &mut dyn ServerHost, isle: &Isle, _: usize, m: [i32; 2]) {
    let mods = host.loaded_mod_ids();
    let there = |id: &str| { let ns = id.split(':').next().unwrap_or(""); mods.iter().any(|m| m == ns || ns == "ae2" && m == "ae2_horizon") };
    for (spot, bee) in isle.nests { if there("metabees:") { let [x, y, z] = on(m, *spot); run(host, &format!("execute in minecraft:overworld run setblock {x} {y} {z} metabees:{bee}_nest keep")); } }
    for (spot, rich) in isle.chests {
        let [x, y, z] = on(m, *spot);
        run(host, &format!("execute in minecraft:overworld run loot insert {x} {y} {z} loot blockseed:isle/{}{}", isle.id, if *rich { "_rich" } else { "" }));
        let mut rest: Vec<_> = isle.loot.iter().filter(|l| !l.0 && there(l.1)).collect();
        let mut gifts: Vec<_> = isle.loot.iter().filter(|l| *rich && l.0 && there(l.1)).collect();
        for turn in 0..if *rich { 3 } else { 2 } { if !rest.is_empty() { gifts.push(rest.swap_remove(roll(rest.len(), [x, y, z], turn))); } }
        for (i, (_, item, count)) in gifts.iter().enumerate() { run(host, &format!("execute in minecraft:overworld run item replace block {x} {y} {z} container.{} with {item} {count}", 18 + i)); }
    }
}

/// Once a second: the boss comes, calls for help, and is gone for a while when somebody wins.
fn second(host: &mut dyn ServerHost, n: usize, clock: u32) {
    let Some(m) = middle(host, n) else { return };
    let key = |k: &str| format!("#isle{n}{k}");
    let wait = get(host, &key("w"));
    if wait > 0 { set(host, &key("w"), wait - 1); }
    let boss = on(m, ISLES[n].boss);
    let mut close = f64::MAX;
    for player in host.players().server_players() {
        if player.is_spectator(&*host) == Some(true) || player.dimension(&*host).is_none_or(|d| d.to_string() != "minecraft:overworld") { continue; }
        let Some(p) = player.entity().position(&*host) else { continue };
        let d = (0..3).map(|i| (p[i] - f64::from(boss[i])).powi(2)).sum::<f64>().sqrt();
        if d < close && !(d < 12.0 && player.is_creative(&*host) == Some(true) && get(host, &key("f")) == 0) { close = d; }
    }
    if get(host, &key("f")) == 0 {
        if wait > 0 || close > 8.5 || get(host, "#still") == 9 { return; }
        run(host, "execute store result score #hard bs run difficulty");
        if get(host, "#hard") == 0 { return; }
        if at(host, boss, &format!("function blockseed:isle/{n}/boss")) { set(host, &key("f"), 1); let mut now = NOW.lock().unwrap(); now.empty[n] = 0; now.lonely[n] = 0; }
        return;
    }
    if close > 56.0 {
        let gone = { let mut now = NOW.lock().unwrap(); now.lonely[n] = now.lonely[n].saturating_add(1); now.empty[n] = 0; now.lonely[n] };
        if gone == 2 { run(host, "bossbar set blockseed:isle players"); }
        return;
    }
    NOW.lock().unwrap().lonely[n] = 0;
    // On Peaceful the game takes its creatures away. That is no victory: the fight starts anew later.
    run(host, "execute store result score #hard bs run difficulty");
    if get(host, "#hard") == 0 {
        set(host, &key("f"), 0);
        run(host, "bossbar set blockseed:isle players");
        if let Some(level) = host.level("minecraft:overworld") { for t in [format!("blockseed.isle{n}"), format!("blockseed.isle{n}h")] { crate::hall::away(host, level, &t, boss, 90.0); } }
        return;
    }
    let tag = format!("blockseed.isle{n}");
    at(host, boss, "function blockseed:isle/angry");
    at(host, boss, &format!("execute store result score #foes bs if entity @e[tag={tag},distance=..90]"));
    if get(host, "#foes") > 0 {
        NOW.lock().unwrap().empty[n] = 0;
        at(host, boss, "bossbar set blockseed:isle players @a[distance=..56]");
        at(host, boss, &format!("execute store result bossbar blockseed:isle value run data get entity @e[tag={tag},limit=1,distance=..90] Health"));
        // Nobody wins by pushing the boss off the island.
        at(host, boss, &format!("execute as @e[tag={tag},distance=26..90] run tp @s ~0.5 ~ ~0.5"));
        at(host, boss, &format!("execute store result score #foes bs if entity @e[tag={tag}h,distance=..60]"));
        if clock % 14 == 0 && get(host, "#foes") < 4 { at(host, boss, &format!("function blockseed:isle/{n}/help")); }
        return;
    }
    // The land may load a moment before its creatures do, so one empty look isn't a win yet.
    let empty = { let mut now = NOW.lock().unwrap(); now.empty[n] = now.empty[n].saturating_add(1); now.empty[n] };
    if empty < 4 { return; }
    set(host, &key("f"), 0);
    set(host, &key("w"), BACK);
    at(host, boss, &format!("function blockseed:isle/{n}/won"));
}
