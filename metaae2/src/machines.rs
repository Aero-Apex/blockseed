//! The machines. Each one finds the nearest vault by itself and works for it.
use crate::recipes::{self, Way};
use crate::store::*;
use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// How far a vault may be, in blocks each way.
pub const REACH: i32 = 24;
pub const CARDS: u8 = 4;
/// Server ticks since the game began.
pub static NOW: AtomicI64 = AtomicI64::new(0);
pub fn now() -> i64 { NOW.load(Ordering::Relaxed) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Work { Miner, Crafter, Grower, Collector, Port }
pub static WORKS: [(Work, &str); 5] = [(Work::Miner, "miner"), (Work::Crafter, "crafter"), (Work::Grower, "grower"), (Work::Collector, "collector"), (Work::Port, "port")];

/// What a machine is doing: the screen says it in words.
pub mod said {
    pub const WORKING: u8 = 0;
    pub const NO_VAULT: u8 = 1;
    pub const FULL: u8 = 2;
    pub const WAITING: u8 = 3;
    pub const MISSING: u8 = 4;
    pub const DONE: u8 = 5;
    pub const OFF: u8 = 6;
    pub const READING: u8 = 7;
    /// Nothing asked for yet.
    pub const RULES: u8 = 8;
}

/// How the player set a machine.
#[derive(Clone, Default, PartialEq)]
pub struct Setup { pub off: bool, pub cards: u8, pub mode: u8, pub rules: Vec<(String, i64)> }
pub static SETUP: AttachmentType<Arc<Setup>> = AttachmentType {
    namespace: "metaae2",
    name: "setup",
    default: Arc::default,
    codec: Some(AttachmentCodec {
        encode: |s| {
            let rules = s.rules.iter().map(|(id, n)| Tag::Compound([("id".into(), Tag::String(id.as_str().into())), ("n".into(), Tag::Long(*n))].into())).collect();
            Ok([("off".into(), Tag::Byte(s.off as i8)), ("cards".into(), Tag::Byte(s.cards as i8)), ("mode".into(), Tag::Byte(s.mode as i8)), ("rules".into(), Tag::List(rules))].into())
        },
        decode: |c| {
            let byte = |k: &str| match c.get(&k.into()) { Some(Tag::Byte(b)) => *b as u8, _ => 0 };
            let mut rules = vec![];
            if let Some(Tag::List(list)) = c.get(&"rules".into()) {
                for r in list {
                    let Tag::Compound(r) = r else { continue };
                    if let (Some(Tag::String(id)), Some(Tag::Long(n))) = (r.get(&"id".into()), r.get(&"n".into())) { rules.push((id.to_string_lossy(), *n)); }
                }
            }
            Ok(Arc::new(Setup { off: byte("off") != 0, cards: byte("cards").min(CARDS), mode: byte("mode"), rules }))
        },
    }),
    copy_on_death: false,
    sync: false,
};
pub fn setup(host: &mut dyn ServerHost, pos: [i32; 3]) -> Arc<Setup> { SETUP.get_existing(host, Holder::BlockEntity(pos)).ok().flatten().unwrap_or_default() }
pub fn set_up(host: &mut dyn ServerHost, pos: [i32; 3], s: Setup) { let _ = SETUP.set(host, Holder::BlockEntity(pos), Arc::new(s)); }

type Place = (&'static str, [i32; 3]);
/// The vaults that ticked lately, so that machines needn't search the world.
static VAULTS: LazyLock<Mutex<HashMap<Place, (usize, i64)>>> = LazyLock::new(Default::default);
/// What each machine said last, and about which item.
static SAID: LazyLock<Mutex<HashMap<Place, (u8, String)>>> = LazyLock::new(Default::default);
pub fn forget() { VAULTS.lock().unwrap().clear(); SAID.lock().unwrap().clear(); }
pub fn seen(dim: &'static str, pos: [i32; 3], tier: usize) { VAULTS.lock().unwrap().insert((dim, pos), (tier, now())); }
pub fn gone(dim: &'static str, pos: [i32; 3]) { VAULTS.lock().unwrap().remove(&(dim, pos)); SAID.lock().unwrap().remove(&(dim, pos)); }
pub fn nearest(dim: &'static str, pos: [i32; 3]) -> Option<([i32; 3], usize)> {
    let far = |p: &[i32; 3]| (0..3).map(|i| (p[i] - pos[i]).abs()).max().unwrap_or(0);
    let near = VAULTS.lock().unwrap();
    near.iter().filter(|((d, p), (_, at))| *d == dim && now() - at < 60 && far(p) <= REACH).min_by_key(|((_, p), (tier, _))| (far(p), usize::MAX - tier, *p)).map(|((_, p), (t, _))| (*p, *t))
}
pub fn last(dim: &'static str, pos: [i32; 3]) -> (u8, String) { SAID.lock().unwrap().get(&(dim, pos)).cloned().unwrap_or((said::WAITING, String::new())) }

/// Ticks between two turns, by speed cards.
fn pause(work: Work, cards: u8) -> i64 {
    let c = cards.min(CARDS) as usize;
    match work {
        Work::Miner => [20, 10, 5, 2, 1][c],
        Work::Crafter | Work::Port => [20, 10, 5, 3, 2][c],
        Work::Grower => [100, 60, 40, 20, 10][c],
        Work::Collector => [20, 15, 10, 5, 5][c],
    }
}
pub fn spot(pos: [i32; 3], facing: &str) -> [i32; 3] {
    let [x, y, z] = pos;
    match facing { "north" => [x, y, z - 1], "south" => [x, y, z + 1], "west" => [x - 1, y, z], "east" => [x + 1, y, z], "up" => [x, y + 1, z], _ => [x, y - 1, z] }
}
pub fn key(host: &dyn ServerHost, id: &str) -> Option<ItemKey> { host.item_key(&Identifier::parse(id).ok()?) }

pub fn turn(host: &mut dyn ServerHost, work: Work, pos: [i32; 3]) {
    let dim = host.dimension();
    let set = setup(host, pos);
    let time = now() + i64::from(pos[0] * 7 + pos[1] * 3 + pos[2] * 11);
    if time.rem_euclid(pause(work, set.cards)) != 0 { return; }
    let word = if set.off {
        (said::OFF, String::new())
    } else if let Some((at, tier)) = nearest(dim, pos) {
        let Some(level) = host.level(dim) else { return };
        let mut held = stock(host, at);
        let before = held.clone();
        let word = match work {
            Work::Miner => mine(host, level, pos, &set, at, tier),
            Work::Crafter => craft_rules(host, level, &set, Arc::make_mut(&mut held), tier),
            Work::Grower => grow(host, &set, Arc::make_mut(&mut held), tier),
            Work::Collector => collect(host, level, pos, &set, at, tier),
            // These three write by themselves: the vault has to have it before the world loses it.
            Work::Port => port(host, level, pos, &set, at, tier),
        };
        if matches!(work, Work::Crafter | Work::Grower) && !same(&before, &held) { keep(host, at, held); }
        word
    } else { (said::NO_VAULT, String::new()) };
    SAID.lock().unwrap().insert((dim, pos), word);
}
fn same(a: &Stock, b: &Stock) -> bool { a.slots.len() == b.slots.len() && a.slots.iter().zip(&b.slots).all(|(a, b)| a.n == b.n && a.item == b.item) }
fn store(host: &dyn ServerHost, held: &mut Stock, tier: usize, stack: &ItemStack) -> i64 {
    let item = ItemResource::of(stack);
    held.put(|| item.item().id(host).to_string(), &item, i64::from(stack.count()), tier)
}

// --- miner ---
fn tool(host: &dyn ServerHost, mode: u8) -> Option<ItemStack> {
    let mut stack = ItemStack::of(key(host, "minecraft:netherite_pickaxe")?);
    let (name, level) = match mode { 1 => ("minecraft:fortune", 3), 2 => ("minecraft:silk_touch", 1), _ => return Some(stack) };
    let levels: Compound = [(name.into(), Tag::Int(level))].into();
    stack.apply_components(&[("minecraft:enchantments".into(), Tag::Compound(levels))].into()).ok()?;
    Some(stack)
}
fn facing(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block_property(host, pos, "facing").map(|f| f.to_string())
}
fn mine(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], set: &Setup, vault: [i32; 3], tier: usize) -> (u8, String) {
    let nothing = |w| (w, String::new());
    let Some(at) = facing(host, level, pos).map(|f| spot(pos, &f)) else { return nothing(said::WAITING) };
    let Some(state) = level.block_state(host, at) else { return nothing(said::WAITING) };
    let id = state.block().id(&*host).to_string();
    if id.starts_with("metaae2:") || id.ends_with(":air") { return nothing(said::WAITING); }
    // What a gift chest holds comes first, or it would lie around on the ground.
    if let Some(there) = level.capability(host, &ITEMS, at, None) {
        let (shelf, mut got) = (Shelf { pos: vault, tier }, false);
        for i in 0..there.size(host).min(256) {
            let (Some(item), n) = (there.resource(host, i), there.amount(host, i)) else { continue };
            if n == 0 { continue; }
            let moved = host.transaction(|host, tx| {
                let came = there.extract(host, tx, i, &item, n);
                if came > 0 && shelf.insert_any(host, tx, &item, came) == came { Ok(()) } else { Err(came) }
            });
            match moved { Ok(()) => got = true, Err(0) => {} Err(_) => return (said::FULL, item.item().id(&*host).to_string()) }
        }
        if got { return nothing(said::WORKING); }
    }
    if host.block_states().destroy_speed(state).is_none_or(|s| s < 0.0) { return (said::WAITING, id); }
    let Some(tool) = tool(host, set.mode) else { return nothing(said::WAITING) };
    let drops = level.block_drops(host, at, Some(&tool), None).ok().flatten().unwrap_or_default();
    let holds = host.block_entity(level, at).is_some();
    let before = stock(host, vault);
    let mut held = before.clone();
    if !drops.iter().all(|s| store(host, Arc::make_mut(&mut held), tier, s) == i64::from(s.count())) { return nothing(said::FULL); }
    if !drops.is_empty() && !keep(host, vault, held) { return nothing(said::FULL); }
    if level.destroy_block(host, at, false, Some(&tool), false).is_err() || level.block_state(host, at) == Some(state) {
        if !drops.is_empty() { keep(host, vault, before); }
        return (said::WAITING, id);
    }
    // A chest nobody has opened yet only drops what is in it now.
    if holds { gather(host, level, at, 1.0, vault, tier); }
    (said::WORKING, id)
}

// --- crafter ---
struct Crafting<'a> { host: &'a mut dyn ServerHost, level: LevelRef, tier: usize, left: i32, missing: String }
fn craft_rules(host: &mut dyn ServerHost, level: LevelRef, set: &Setup, held: &mut Stock, tier: usize) -> (u8, String) {
    if set.rules.is_empty() { return (said::RULES, String::new()); }
    if recipes::ready() < 1.0 { return (said::READING, format!("{}", (recipes::ready() * 100.0) as i32)); }
    let batch = [1i64, 4, 16, 64, 256][set.cards.min(CARDS) as usize];
    let first = now() as usize / pause(Work::Crafter, set.cards) as usize;
    let mut word = (said::DONE, String::new());
    for i in 0..set.rules.len() {
        let (id, want) = &set.rules[(first + i) % set.rules.len()];
        let have = held.count(id, tier);
        if have >= *want { continue; }
        let mut c = Crafting { host: &mut *host, level, tier, left: 48, missing: String::new() };
        if c.make(held, id, (want - have).min(batch), &mut vec![]) { return (said::WORKING, id.clone()); }
        word = (said::MISSING, if c.missing.is_empty() { id.clone() } else { c.missing });
    }
    word
}
impl Crafting<'_> {
    /// Makes at least `want` of `id` from what is held, parts first. On failure nothing is changed.
    fn make(&mut self, held: &mut Stock, id: &str, want: i64, path: &mut Vec<String>) -> bool {
        if path.len() >= 8 || path.iter().any(|p| p == id) { return false; }
        path.push(id.to_owned());
        for way in recipes::ways(id) {
            if self.left <= 0 { break; }
            self.left -= 1;
            let before = held.clone();
            if self.try_way(held, &way, (want + way.n - 1) / way.n, path) { path.pop(); return true; }
            *held = before;
        }
        path.pop();
        if self.missing.is_empty() { self.missing = id.to_owned(); }
        false
    }
    fn try_way(&mut self, held: &mut Stock, way: &recipes::Make, times: i64, path: &mut Vec<String>) -> bool {
        let mut used: Vec<ItemStack> = vec![];
        for need in &way.needs {
            let n = need.n * times;
            let best = need.any.iter().max_by_key(|id| held.count(id, self.tier).min(n));
            let Some(mut id) = best else { return false };
            let short = n - held.count(id, self.tier);
            if short > 0 {
                // Nothing at hand is enough: make some, the first kind that works.
                let made = need.any.iter().take(6).find(|id| { let short = n - held.count(id, self.tier); self.make(held, id, short, path) });
                let Some(made) = made else { return false };
                id = made;
            }
            if held.take_id(id, n, self.tier) < n { return false; }
            let Some(key) = key(self.host, id) else { return false };
            used.push(ItemStack::of(key));
        }
        match &way.way {
            Way::Machine => {
                let Some(key) = key(self.host, &way.out) else { return false };
                let item = ItemResource::of(&ItemStack::of(key));
                held.put(|| way.out.clone(), &item, way.n * times, self.tier) == way.n * times
            }
            Way::Grid { w, h, slots } => {
                let grid = RecipeInput::Crafting { width: *w, height: *h, slots: slots.iter().map(|s| s.map(|i| used[i].clone())).collect() };
                let Ok(kind) = Identifier::parse("minecraft:crafting") else { return false };
                let Ok(Some(hit)) = self.level.recipe_for(&*self.host, &kind, &grid) else { return false };
                if hit.output.item().id(&*self.host).to_string() != way.out { return false; }
                let all = std::iter::once(&hit.output).chain(hit.remainders.iter().flatten());
                for stack in all {
                    let n = i64::from(stack.count()) * times;
                    let item = ItemResource::of(stack);
                    let name = item.item().id(&*self.host).to_string();
                    if held.put(|| name, &item, n, self.tier) < n { return false; }
                }
                true
            }
        }
    }
}

// --- grower ---
/// What one plant gives in a turn. The seed stays in the vault.
pub const PLANTS: &[(&str, &[(&str, i64)])] = &[
    ("minecraft:wheat_seeds", &[("minecraft:wheat", 2), ("minecraft:wheat_seeds", 1)]),
    ("minecraft:carrot", &[("minecraft:carrot", 3)]),
    ("minecraft:potato", &[("minecraft:potato", 3)]),
    ("minecraft:beetroot_seeds", &[("minecraft:beetroot", 2), ("minecraft:beetroot_seeds", 1)]),
    ("minecraft:pumpkin_seeds", &[("minecraft:pumpkin", 1)]),
    ("minecraft:melon_seeds", &[("minecraft:melon_slice", 5)]),
    ("minecraft:sugar_cane", &[("minecraft:sugar_cane", 2)]),
    ("minecraft:bamboo", &[("minecraft:bamboo", 4)]),
    ("minecraft:cactus", &[("minecraft:cactus", 2)]),
    ("minecraft:kelp", &[("minecraft:kelp", 3)]),
    ("minecraft:cocoa_beans", &[("minecraft:cocoa_beans", 3)]),
    ("minecraft:sweet_berries", &[("minecraft:sweet_berries", 3)]),
    ("minecraft:glow_berries", &[("minecraft:glow_berries", 2)]),
    ("minecraft:nether_wart", &[("minecraft:nether_wart", 3)]),
    ("minecraft:chorus_flower", &[("minecraft:chorus_fruit", 3)]),
    ("minecraft:brown_mushroom", &[("minecraft:brown_mushroom", 2)]),
    ("minecraft:red_mushroom", &[("minecraft:red_mushroom", 2)]),
    ("minecraft:oak_sapling", &[("minecraft:oak_log", 5), ("minecraft:oak_sapling", 1), ("minecraft:apple", 1)]),
    ("minecraft:birch_sapling", &[("minecraft:birch_log", 5), ("minecraft:birch_sapling", 1)]),
    ("minecraft:spruce_sapling", &[("minecraft:spruce_log", 6), ("minecraft:spruce_sapling", 1)]),
    ("minecraft:jungle_sapling", &[("minecraft:jungle_log", 6), ("minecraft:jungle_sapling", 1)]),
    ("minecraft:acacia_sapling", &[("minecraft:acacia_log", 5), ("minecraft:acacia_sapling", 1)]),
    ("minecraft:dark_oak_sapling", &[("minecraft:dark_oak_log", 7), ("minecraft:dark_oak_sapling", 1)]),
    ("minecraft:cherry_sapling", &[("minecraft:cherry_log", 5), ("minecraft:cherry_sapling", 1)]),
    ("minecraft:mangrove_propagule", &[("minecraft:mangrove_log", 5), ("minecraft:mangrove_propagule", 1)]),
    ("minecraft:pale_oak_sapling", &[("minecraft:pale_oak_log", 5), ("minecraft:pale_oak_sapling", 1), ("minecraft:resin_clump", 1)]),
    ("minecraft:crimson_fungus", &[("minecraft:crimson_stem", 5), ("minecraft:crimson_fungus", 1)]),
    ("minecraft:warped_fungus", &[("minecraft:warped_stem", 5), ("minecraft:warped_fungus", 1)]),
    ("minecraft:budding_amethyst", &[("minecraft:amethyst_shard", 4)]),
    ("ae2:flawless_budding_quartz", &[("ae2:certus_quartz_crystal", 4)]),
];
/// The crops of MetaSeeds: the seed, its petal, and how many turns one petal takes.
pub const PETALS: [(&str, &str, i64); 20] = [
    ("metaseeds:coal_seeds", "metaseeds:coal_petal", 4),
    ("metaseeds:copper_seeds", "metaseeds:copper_petal", 4),
    ("metaseeds:iron_seeds", "metaseeds:iron_petal", 4),
    ("metaseeds:clay_seeds", "metaseeds:clay_petal", 4),
    ("metaseeds:slime_seeds", "metaseeds:slime_petal", 4),
    ("metaseeds:gold_seeds", "metaseeds:gold_petal", 8),
    ("metaseeds:redstone_seeds", "metaseeds:redstone_petal", 8),
    ("metaseeds:lapis_seeds", "metaseeds:lapis_petal", 8),
    ("metaseeds:quartz_seeds", "metaseeds:quartz_petal", 8),
    ("metaseeds:glowstone_seeds", "metaseeds:glowstone_petal", 8),
    ("metaseeds:tin_seeds", "metaseeds:tin_petal", 8),
    ("metaseeds:diamond_seeds", "metaseeds:diamond_petal", 20),
    ("metaseeds:emerald_seeds", "metaseeds:emerald_petal", 20),
    ("metaseeds:amethyst_seeds", "metaseeds:amethyst_petal", 20),
    ("metaseeds:ender_seeds", "metaseeds:ender_petal", 20),
    ("metaseeds:blaze_seeds", "metaseeds:blaze_petal", 20),
    ("metaseeds:certus_seeds", "metaseeds:certus_petal", 20),
    ("metaseeds:silver_seeds", "metaseeds:silver_petal", 20),
    ("metaseeds:netherite_seeds", "metaseeds:netherite_petal", 60),
    ("metaseeds:iridium_seeds", "metaseeds:iridium_petal", 60),
];
fn grow(host: &mut dyn ServerHost, set: &Setup, held: &mut Stock, tier: usize) -> (u8, String) {
    let (mut any, mut full) = (false, String::new());
    for (seed, gives) in PLANTS {
        if held.count(seed, tier) < 1 || (!set.rules.is_empty() && !set.rules.iter().any(|(id, _)| id == seed)) { continue; }
        for (id, n) in *gives {
            // With a rule, the harvest stops at its number.
            let most = set.rules.iter().find(|(s, _)| s == seed).map_or(i64::MAX, |(_, n)| *n);
            let room = most - held.count(id, tier);
            if room <= 0 { continue; }
            let Some(key) = key(host, id) else { continue };
            let n = (n * i64::from(set.cards + 1)).min(room);
            if held.put(|| (*id).to_owned(), &ItemResource::of(&ItemStack::of(key)), n, tier) > 0 { any = true } else { full = (*id).to_owned() }
        }
    }
    let turn = now() / pause(Work::Grower, set.cards);
    for (seed, petal, turns) in PETALS {
        if held.count(seed, tier) < 1 || (!set.rules.is_empty() && !set.rules.iter().any(|(id, _)| id == seed)) { continue; }
        let most = set.rules.iter().find(|(s, _)| s == seed).map_or(i64::MAX, |(_, n)| *n);
        if held.count(petal, tier) >= most { continue; }
        // It grows in between, too.
        if turn % turns != 0 { any = true; continue; }
        let Some(key) = key(host, petal) else { continue };
        if held.put(|| petal.to_owned(), &ItemResource::of(&ItemStack::of(key)), 1, tier) > 0 { any = true } else { full = petal.to_owned() }
    }
    if any { (said::WORKING, String::new()) } else if full.is_empty() { (said::WAITING, String::new()) } else { (said::FULL, full) }
}

// --- collector ---
fn collect(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], set: &Setup, vault: [i32; 3], tier: usize) -> (u8, String) {
    let r = 6.0 + 4.0 * f64::from(set.cards);
    gather(host, level, pos, r, vault, tier)
}
/// Puts the items that lie around a place into the vault.
fn gather(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], r: f64, vault: [i32; 3], tier: usize) -> (u8, String) {
    let mid = pos.map(|v| f64::from(v) + 0.5);
    let found = level.entities_in(host, mid.map(|v| v - r), mid.map(|v| v + r)).unwrap_or_default();
    let (mut any, mut full) = (false, String::new());
    let mut held = stock(host, vault);
    let mut taken = vec![];
    for entity in found {
        let Some(item) = host.item_entity(entity) else { continue };
        let Some(mut stack) = item.stack(&*host) else { continue };
        let went = store(host, Arc::make_mut(&mut held), tier, &stack);
        let left = i64::from(stack.count()) - went;
        if went == 0 { full = stack.item().id(&*host).to_string(); continue; }
        any = true;
        taken.push((entity, item, if left > 0 && stack.set_count(left as u32).is_ok() { Some(stack) } else { None }));
    }
    if any {
        if !keep(host, vault, held) { return (said::FULL, String::new()); }
        for (entity, item, rest) in taken { match rest { Some(rest) => { let _ = item.set_stack(host, rest); } None => { entity.discard(host); } } }
    }
    if any { (said::WORKING, String::new()) } else if full.is_empty() { (said::WAITING, String::new()) } else { (said::FULL, full) }
}

// --- port ---
fn port(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], set: &Setup, vault: [i32; 3], tier: usize) -> (u8, String) {
    let Some(at) = facing(host, level, pos).map(|f| spot(pos, &f)) else { return (said::WAITING, String::new()) };
    let (shelf, most) = (Shelf { pos: vault, tier }, 64u32 << (2 * set.cards.min(CARDS)));
    let Some(there) = (if at == vault { None } else { level.capability(host, &ITEMS, at, None) }) else { return (said::WAITING, String::new()) };
    if set.mode == 0 && set.rules.is_empty() { return (said::RULES, String::new()); }
    let mut moved = 0u32;
    if set.mode == 1 {
        // In: everything, or only what the rules name.
        for i in 0..there.size(host).min(512) {
            if moved >= most { break; }
            let (Some(item), n) = (there.resource(host, i), there.amount(host, i)) else { continue };
            let name = item.item().id(&*host).to_string();
            if n == 0 || (!set.rules.is_empty() && !set.rules.iter().any(|(id, _)| *id == name)) { continue; }
            moved += host.transaction(|host, tx| {
                let came = there.extract(host, tx, i, &item, n.min(most - moved));
                if came > 0 && shelf.insert_any(host, tx, &item, came) == came { Ok(came) } else { Err(()) }
            }).unwrap_or(0);
        }
    } else {
        for (id, want) in &set.rules {
            let Some(key) = key(host, id) else { continue };
            let item = ItemResource::of(&ItemStack::of(key));
            let mut have = 0i64;
            for i in 0..there.size(host).min(512) { if there.resource(host, i).is_some_and(|r| r == item) { have += i64::from(there.amount(host, i)); } }
            let n = (want - have).clamp(0, i64::from(most - moved)) as u32;
            if n == 0 { continue; }
            moved += host.transaction(|host, tx| {
                let went = there.insert_any(host, tx, &item, n);
                if went > 0 && shelf.extract_any(host, tx, &item, went) == went { Ok(went) } else { Err(()) }
            }).unwrap_or(0);
        }
    }
    (if moved > 0 { said::WORKING } else { said::DONE }, String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_plant_is_known_once() {
        let mut seeds: Vec<&str> = PLANTS.iter().map(|p| p.0).chain(PETALS.iter().map(|p| p.0)).collect();
        let n = seeds.len();
        seeds.sort();
        seeds.dedup();
        assert_eq!(seeds.len(), n);
        for (seed, petal, turns) in PETALS { assert_eq!(seed.replace("_seeds", "_petal"), petal); assert!(turns > 0); }
    }
    #[test]
    fn cards_only_make_it_faster() {
        for work in [Work::Miner, Work::Crafter, Work::Port, Work::Grower, Work::Collector] { for c in 0..CARDS { assert!(pause(work, c + 1) <= pause(work, c)); } }
    }
}
