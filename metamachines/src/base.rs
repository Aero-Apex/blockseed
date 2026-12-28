//! What all Meta mods share: what a block keeps, the vault it works for, cards and small helpers.
//! This file is the same in every Meta mod: tools/kit.py copies it from metakit/.
#![allow(dead_code)]
use mod_api::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

pub type Pos = [i32; 3];
/// How far a vault may be, in blocks each way. The same as MetaAE2's own machines.
pub const REACH: i32 = 24;
pub const CARDS: i64 = 4;
pub const SPEED: &str = "metaae2:speed_card";
pub const DATA: &str = "minecraft:custom_data";

/// Server ticks since the game began.
static NOW: AtomicI64 = AtomicI64::new(0);
pub fn now() -> i64 { NOW.load(Ordering::Relaxed) }
pub fn step() -> i64 { NOW.fetch_add(1, Ordering::Relaxed) }
/// Whether a block at `pos` has its turn now: every `n` ticks, not all blocks at once.
pub fn due(pos: Pos, n: i64) -> bool { (now() + i64::from(pos[0] * 7 + pos[1] * 3 + pos[2] * 11)).rem_euclid(n.max(1)) == 0 }

static LUCK: AtomicI64 = AtomicI64::new(0x5EED_B10C);
pub fn luck() -> u64 {
    let mut x = LUCK.load(Ordering::Relaxed) as u64 ^ (now() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    if x == 0 { x = 0x2545_F491_4F6C_DD1D; }
    x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
    LUCK.store(x as i64, Ordering::Relaxed);
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}
pub fn below(n: u64) -> u64 { if n < 2 { 0 } else { (luck() >> 16) % n } }
pub fn part() -> f64 { (luck() >> 11) as f64 / (1u64 << 53) as f64 }
/// `x` as a whole number that is right on average.
pub fn about(x: f64) -> i64 { let whole = x.floor(); whole as i64 + i64::from(part() < x - whole) }

/// Some of one item, with the values that make it more than a plain one.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Thing { pub id: String, pub n: i64, pub data: Compound }
impl Thing {
    pub fn new(id: impl Into<String>, n: i64) -> Self { Self { id: id.into(), n, data: Compound::new() } }
    pub fn of(host: &dyn Host, stack: &ItemStack) -> Self {
        let mut data = stack.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
        if let Some(damage) = stack.damage_component() { data.insert("minecraft:damage".into(), Tag::Int(damage as i32)); }
        Self { id: stack.item().id(host).to_string(), n: i64::from(stack.count()), data }
    }
    pub fn empty(&self) -> bool { self.n < 1 || self.id.is_empty() }
    pub fn plain(&self) -> bool { self.data.is_empty() }
    pub fn same(&self, other: &Thing) -> bool { self.id == other.id && self.data == other.data }
    pub fn stack(&self, host: &dyn Host, n: i64) -> Option<ItemStack> {
        let mut c = saved(self);
        c.insert("count".into(), Tag::Int(1));
        c.remove(&"n".into());
        let mut stack = ItemStack::from_nbt(host, &c)?;
        if n > 1 { stack.set_count(n.clamp(1, 99) as u32).ok()?; }
        Some(stack)
    }
}
fn saved(t: &Thing) -> Compound {
    let mut c: Compound = [("id".into(), Tag::String(t.id.as_str().into())), ("n".into(), Tag::Long(t.n))].into();
    if !t.data.is_empty() { c.insert("components".into(), Tag::Compound(t.data.clone())); }
    c
}
fn read(c: &Compound) -> Thing {
    let id = match c.get(&"id".into()) { Some(Tag::String(s)) => s.to_string_lossy(), _ => String::new() };
    let n = match c.get(&"n".into()) { Some(Tag::Long(n)) => *n, _ => 0 };
    let data = match c.get(&"components".into()) { Some(Tag::Compound(c)) => c.clone(), _ => Compound::new() };
    Thing { id, n, data }
}

/// Everything one block remembers: its slots, its numbers and its words.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Kept { pub slots: Vec<Thing>, pub nums: BTreeMap<String, i64>, pub words: BTreeMap<String, String> }
impl Kept {
    pub fn num(&self, key: &str) -> i64 { self.nums.get(key).copied().unwrap_or(0) }
    pub fn set(&mut self, key: &str, n: i64) { if n == 0 { self.nums.remove(key); } else { self.nums.insert(key.into(), n); } }
    pub fn add(&mut self, key: &str, n: i64) -> i64 { let v = self.num(key).saturating_add(n); self.set(key, v); v }
    pub fn word(&self, key: &str) -> &str { self.words.get(key).map_or("", String::as_str) }
    pub fn say(&mut self, key: &str, word: impl Into<String>) { let w = word.into(); if w.is_empty() { self.words.remove(key); } else { self.words.insert(key.into(), w); } }
    pub fn slot(&self, i: usize) -> &Thing { static NONE: LazyLock<Thing> = LazyLock::new(Thing::default); self.slots.get(i).unwrap_or(&NONE) }
    pub fn slot_mut(&mut self, i: usize) -> &mut Thing { while self.slots.len() <= i { self.slots.push(Thing::default()); } &mut self.slots[i] }
    /// Puts as much of `t` into the slots `range` as fits, `each` at most in one: what is left over.
    pub fn put(&mut self, range: std::ops::Range<usize>, t: &Thing, each: i64) -> i64 {
        let mut left = t.n;
        for free in [false, true] {
            for i in range.clone() {
                if left < 1 { return 0; }
                let s = self.slot_mut(i);
                if s.empty() != free || (!free && !s.same(t)) { continue; }
                let went = left.min(each - if free { 0 } else { s.n }).max(0);
                if went < 1 { continue; }
                if free { *s = Thing { n: went, ..t.clone() } } else { s.n += went }
                left -= went;
            }
        }
        left
    }
    pub fn room(&self, range: std::ops::Range<usize>, t: &Thing, each: i64) -> bool { self.clone().put(range, t, each) == 0 }
    pub fn take(&mut self, i: usize, n: i64) -> Thing {
        let s = self.slot_mut(i);
        let came = Thing { n: n.min(s.n).max(0), ..s.clone() };
        s.n -= came.n;
        if s.n < 1 { *s = Thing::default(); }
        came
    }
    pub fn save(&self) -> Compound {
        let mut c = Compound::new();
        if self.slots.iter().any(|s| !s.empty()) { c.insert("slots".into(), Tag::List(self.slots.iter().map(|s| Tag::Compound(saved(s))).collect())); }
        if !self.nums.is_empty() { c.insert("nums".into(), Tag::Compound(self.nums.iter().map(|(k, n)| (k.as_str().into(), Tag::Long(*n))).collect())); }
        if !self.words.is_empty() { c.insert("words".into(), Tag::Compound(self.words.iter().map(|(k, w)| (k.as_str().into(), Tag::String(w.as_str().into()))).collect())); }
        c
    }
    pub fn load(c: &Compound) -> Self {
        let mut k = Self::default();
        if let Some(Tag::List(l)) = c.get(&"slots".into()) { k.slots = l.iter().map(|t| if let Tag::Compound(c) = t { read(c) } else { Thing::default() }).collect(); }
        if let Some(Tag::Compound(m)) = c.get(&"nums".into()) { for (key, t) in m.iter() { if let Tag::Long(n) = t { k.nums.insert(key.to_string_lossy(), *n); } } }
        if let Some(Tag::Compound(m)) = c.get(&"words".into()) { for (key, t) in m.iter() { if let Tag::String(w) = t { k.words.insert(key.to_string_lossy(), w.to_string_lossy()); } } }
        k
    }
}
pub static KEPT: AttachmentType<Arc<Kept>> = AttachmentType {
    namespace: crate::ID,
    name: "kept",
    default: Arc::default,
    codec: Some(AttachmentCodec { encode: |k| Ok(k.save()), decode: |c| Ok(Arc::new(Kept::load(c))) }),
    copy_on_death: false,
    sync: false,
};
pub fn kept(host: &mut dyn ServerHost, pos: Pos) -> Arc<Kept> { KEPT.get_existing(host, Holder::BlockEntity(pos)).ok().flatten().unwrap_or_default() }
pub fn keep(host: &mut dyn ServerHost, pos: Pos, k: Kept) -> bool { KEPT.set(host, Holder::BlockEntity(pos), Arc::new(k)).is_ok() }
/// Changes what a block keeps; saved only when something is different.
pub fn change<T>(host: &mut dyn ServerHost, pos: Pos, run: impl FnOnce(&mut Kept) -> T) -> T {
    let before = kept(host, pos);
    let mut k = (*before).clone();
    let out = run(&mut k);
    if k != *before { keep(host, pos, k); }
    out
}
/// What was in blocks that are gone, until it is clear whether they stay gone: (place, block, contents, when).
static LOST: Mutex<Vec<(Pos, String, Kept, i64)>> = Mutex::new(Vec::new());
/// Where our blocks with contents are, so that a removed one's level is known.
static HOMES: LazyLock<Mutex<HashMap<Pos, Vec<&'static str>>>> = LazyLock::new(Default::default);
pub fn here(dim: &'static str, pos: Pos) {
    let mut all = HOMES.lock().unwrap();
    let dims = all.entry(pos).or_default();
    if !dims.contains(&dim) { dims.push(dim); }
}
pub fn homes(pos: Pos) -> Vec<&'static str> { HOMES.lock().unwrap().get(&pos).cloned().unwrap_or_default() }
/// Remembers what a block that is taken away kept.
pub fn fall(level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let Some(k) = KEPT.get_existing(level, Holder::BlockEntity(pos)).ok().flatten() else { return };
    if *k != Kept::default() { LOST.lock().unwrap().push((pos, event.entity.id().to_owned(), (*k).clone(), now())); }
}
/// Drops what removed blocks kept. A block that stands again two ticks later (something was built over
/// it and Blockseed put it back) gets its things back instead.
pub fn settle(host: &mut dyn ServerHost, cards: &[(&str, &str)], all: bool) {
    let ripe: Vec<_> = { let mut lost = LOST.lock().unwrap(); if lost.is_empty() { return; } let (a, b) = lost.drain(..).partition(|(.., at)| all || now() - at > 2); *lost = b; a };
    for (pos, id, k, _) in ripe {
        let dims = HOMES.lock().unwrap().get(&pos).cloned().unwrap_or_default();
        let mut home = None;
        for dim in &dims {
            let Some(level) = host.level(dim) else { continue };
            let there = block_at(host, level, pos) == id;
            if there && dims.len() == 1 && *kept(host, pos) == Kept::default() && *dim == host.dimension() { keep(host, pos, k.clone()); home = None; break; }
            if !there { home = Some((*dim, level)); break; }
        }
        let Some((dim, level)) = home else { continue };
        if let Some(d) = HOMES.lock().unwrap().get_mut(&pos) { d.retain(|d| *d != dim); }
        unshow(dim, pos);
        let mut out: Vec<Thing> = k.slots.iter().filter(|s| !s.empty()).cloned().collect();
        for (key, id) in cards { if k.num(key) > 0 { out.push(Thing::new(*id, k.num(key))); } }
        let at = mid(pos);
        for t in out {
            let mut left = t.n;
            let most = key(&*host, &t.id).and_then(|i| host.max_stack_size(i)).map_or(64, i64::from).max(1);
            for _ in 0..128 { if left < 1 { break; } let n = left.min(most); left -= n; if let Some(s) = t.stack(&*host, n) { let _ = level.spawn_item(host, at[0], at[1], at[2], s, 10); } }
        }
    }
}

// --- vaults ---
static LINKS: LazyLock<Mutex<HashMap<(&'static str, Pos), (Option<Pos>, i64)>>> = LazyLock::new(Default::default);
/// Another world may have been open before in the same game: nothing of it counts here.
pub fn forget() { LINKS.lock().unwrap().clear(); SHOWN.lock().unwrap().clear(); HOMES.lock().unwrap().clear(); LOST.lock().unwrap().clear(); }
/// The nearest Meta Vault, looked for every two seconds.
pub fn vault(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> Option<Pos> {
    let key = (level.dimension_id(), pos);
    if let Some((found, at)) = LINKS.lock().unwrap().get(&key) { if now() - at < 40 { return *found; } }
    let far = |p: &Pos| (0..3).map(|i| (p[i] - pos[i]).abs()).max().unwrap_or(0);
    let all = level.block_entities(host, pos.map(|v| v - REACH), pos.map(|v| v + REACH + 1)).unwrap_or_default();
    let found = all.iter().filter(|b| b.id.starts_with("metaae2:vault") || b.id == "metaae2:creative_items").map(|b| b.pos).min_by_key(|p| (far(p), *p));
    LINKS.lock().unwrap().insert(key, (found, now()));
    found
}
type Items = Capability<dyn ResourceHandler<ItemResource>>;
fn door(host: &mut dyn ServerHost, level: LevelRef, at: Pos) -> Option<Items> { level.capability(host, &ITEMS, at, None) }
/// Puts items into the storage at `at`: how many went.
pub fn store(host: &mut dyn ServerHost, level: LevelRef, at: Pos, t: &Thing) -> i64 {
    let Some(there) = door(host, level, at) else { return 0 };
    let Some(stack) = t.stack(&*host, 1) else { return 0 };
    let item = ItemResource::of(&stack);
    let n = t.n.clamp(0, i64::from(i32::MAX)) as u32;
    i64::from(host.transaction(|host, tx| { let went = there.insert_any(host, tx, &item, n); if went > 0 { Ok(went) } else { Err(()) } }).unwrap_or(0))
}
pub fn fetch(host: &mut dyn ServerHost, level: LevelRef, at: Pos, id: &str, n: i64) -> i64 {
    let Some(there) = door(host, level, at) else { return 0 };
    let Some(stack) = Thing::new(id, 1).stack(&*host, 1) else { return 0 };
    let item = ItemResource::of(&stack);
    let n = n.clamp(0, i64::from(i32::MAX)) as u32;
    i64::from(host.transaction(|host, tx| { let came = there.extract_any(host, tx, &item, n); if came > 0 { Ok(came) } else { Err(()) } }).unwrap_or(0))
}
/// Takes up to `n` of exactly this item, its own values included.
pub fn fetch_same(host: &mut dyn ServerHost, level: LevelRef, at: Pos, t: &Thing, n: i64) -> i64 {
    let Some(there) = door(host, level, at) else { return 0 };
    let Some(stack) = t.stack(&*host, 1) else { return 0 };
    let item = ItemResource::of(&stack);
    i64::from(host.transaction(|host, tx| { let came = there.extract_any(host, tx, &item, n.clamp(0, 1 << 30) as u32); if came > 0 { Ok(came) } else { Err(()) } }).unwrap_or(0))
}
pub fn list_same(host: &mut dyn ServerHost, level: LevelRef, at: Pos) -> Vec<Thing> {
    let Some(there) = door(host, level, at) else { return vec![] };
    let mut out = vec![];
    for i in 0..there.size(host).min(512) {
        let (Some(item), n) = (there.resource(host, i), there.amount(host, i)) else { continue };
        if n > 0 { out.push(Thing { n: i64::from(n), ..Thing::of(&*host, item.as_stack()) }); }
    }
    out
}
/// Everything in the storage at `at`, by item name.
pub fn list(host: &mut dyn ServerHost, level: LevelRef, at: Pos) -> Vec<(String, i64)> {
    let Some(there) = door(host, level, at) else { return vec![] };
    let mut out = vec![];
    for i in 0..there.size(host).min(512) {
        let (Some(item), n) = (there.resource(host, i), there.amount(host, i)) else { continue };
        if n > 0 { out.push((item.item().id(&*host).to_string(), i64::from(n))); }
    }
    out
}
/// Sends what lies in the slots `range` to a vault nearby, or into storage right beside or below.
pub fn hand_on(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, range: std::ops::Range<usize>, size: i32) -> bool {
    let k = kept(host, pos);
    if range.clone().all(|i| k.slot(i).empty()) { return false; }
    let mut ways: Vec<Pos> = vault(host, level, pos).into_iter().collect();
    let r = size + 1;
    ways.extend([[0, -1, 0], [r, 0, 0], [-r, 0, 0], [0, 0, r], [0, 0, -r]].map(|w: Pos| [pos[0] + w[0], pos[1] + w[1], pos[2] + w[2]]));
    let mut k = (*k).clone();
    let mut any = false;
    for at in ways {
        for i in range.clone() {
            let t = k.slot(i).clone();
            if t.empty() { continue; }
            let went = store(host, level, at, &t);
            if went > 0 { k.take(i, went); any = true; }
        }
        if range.clone().all(|i| k.slot(i).empty()) { break; }
    }
    if any { keep(host, pos, k); }
    any
}

// --- power and items for other mods ---
pub struct Cell { pub pos: Pos, pub most: i64, pub gives: bool }
impl EnergyHandler for Cell {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 { told(kept(host, self.pos).num("fe")) }
    fn capacity(&self, _: &mut dyn ServerHost) -> u32 { told(self.most) }
    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        if self.gives { return 0; }
        change(host, self.pos, |k| { let went = i64::from(amount).min(self.most - k.num("fe")).max(0); k.add("fe", went); told(went) })
    }
    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        if !self.gives { return 0; }
        change(host, self.pos, |k| { let came = i64::from(amount).min(k.num("fe")); k.add("fe", -came); told(came) })
    }
}
pub fn told(n: i64) -> u32 { n.clamp(0, i64::from(i32::MAX)) as u32 }
/// The slots of a block as other mods see them: some take items, some give them.
pub struct Slots { pub pos: Pos, pub ins: std::ops::Range<usize>, pub outs: std::ops::Range<usize>, pub each: i64, pub takes: fn(&Thing) -> bool }
impl Slots { fn at(&self, i: usize) -> usize { if i < self.ins.len() { self.ins.start + i } else { self.outs.start + i - self.ins.len() } } }
impl ResourceHandler<ItemResource> for Slots {
    fn size(&self, _: &mut dyn ServerHost) -> usize { self.ins.len() + self.outs.len() }
    fn resource(&self, host: &mut dyn ServerHost, i: usize) -> Option<ItemResource> {
        let t = kept(host, self.pos).slot(self.at(i)).clone();
        if t.empty() { None } else { t.stack(&*host, 1).map(|s| ItemResource::of(&s)) }
    }
    fn amount(&self, host: &mut dyn ServerHost, i: usize) -> u32 { told(kept(host, self.pos).slot(self.at(i)).n) }
    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &ItemResource) -> u32 { told(self.each) }
    fn is_valid(&self, host: &mut dyn ServerHost, i: usize, r: &ItemResource) -> bool { i < self.ins.len() && (self.takes)(&Thing::of(&*host, r.as_stack())) }
    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, i: usize, r: &ItemResource, n: u32) -> u32 {
        let t = Thing { n: i64::from(n), ..Thing::of(&*host, r.as_stack()) };
        if i >= self.ins.len() || !(self.takes)(&t) { return 0; }
        let at = self.at(i);
        change(host, self.pos, |k| told(t.n - k.put(at..at + 1, &t, self.each)))
    }
    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, i: usize, r: &ItemResource, n: u32) -> u32 {
        if i < self.ins.len() { return 0; }
        let t = Thing::of(&*host, r.as_stack());
        let at = self.at(i);
        change(host, self.pos, |k| if k.slot(at).same(&t) { told(k.take(at, i64::from(n)).n) } else { 0 })
    }
}

// --- small things ---
pub fn key(host: &dyn Host, id: &str) -> Option<ItemKey> { host.item_key(&Identifier::parse(id).ok()?) }
pub fn known(host: &dyn Host, id: &str) -> bool { key(host, id).is_some() }
pub fn mid(pos: Pos) -> [f64; 3] { pos.map(|v| f64::from(v) + 0.5) }
pub fn ring(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, sound: &str, volume: f32, pitch: f32) { level.play_sound(host, sound, mid(pos), SoundSource::Blocks, volume, pitch); }
/// Particles, as the command writes them (`minecraft:end_rod`, `minecraft:dust{color:[1.0,0.8,0.2],scale:1.0}`).
pub fn sparks(host: &mut dyn ServerHost, level: LevelRef, kind: &str, at: [f64; 3], spread: f64, count: i32) {
    host.commands().run_command(&format!("execute in {} run particle {kind} {:.2} {:.2} {:.2} {spread} {spread} {spread} 0.02 {count}", level.dimension_id(), at[0], at[1], at[2]));
}
pub fn player(host: &dyn ServerHost, id: u128) -> Option<PlayerRef> { host.players().server_players().into_iter().find(|p| p.uuid() == id) }
pub fn hint(host: &mut dyn ServerHost, player: PlayerRef, key: &str) { let _ = player.action_bar(host, Text::translate(&format!("{}.{key}", crate::ID), vec![])); }
/// Takes one `id` from a player's inventory. Free in creative mode.
pub fn pay(host: &mut dyn ServerHost, player: PlayerRef, id: &str, n: i64) -> bool {
    if player.is_creative(host) == Some(true) { return true; }
    let slots = player.inventory_slots(host).unwrap_or_default();
    let mine: Vec<(u32, ItemStack)> = slots.into_iter().filter(|(_, s)| s.item().id(&*host).to_string() == id).collect();
    if mine.iter().map(|(_, s)| i64::from(s.count())).sum::<i64>() < n { return false; }
    let mut left = n;
    for (slot, mut stack) in mine {
        if left < 1 { break; }
        let have = i64::from(stack.count());
        let rest = if have > left { stack.set_count((have - left) as u32).ok().map(|()| stack) } else { None };
        if player.set_inventory_slot(host, slot, rest).is_ok() { left -= have.min(left); }
    }
    left < 1
}
pub fn give(host: &mut dyn ServerHost, player: PlayerRef, t: &Thing) {
    let mut left = t.n;
    while left > 0 {
        let Some(one) = t.stack(&*host, 1) else { return };
        let n = left.min(i64::from(host.max_stack_size(one.item()).unwrap_or(64)).max(1));
        if let Some(stack) = t.stack(&*host, n) { let _ = player.give_stack(host, stack); }
        left -= n;
    }
}
/// Where a creature of this size has room beside the clicked side of a block, or on top of it: its feet.
pub fn room(host: &dyn ServerHost, level: LevelRef, pos: Pos, face: Pos, wide: f64, high: f64) -> Option<[f64; 3]> {
    [face, [0, 1, 0]].into_iter().find_map(|way| {
        let m = mid(std::array::from_fn(|i| pos[i] + way[i]));
        // Under a ceiling it hangs right below it.
        let feet = if way[1] < 0 { m[1] + 0.45 - high } else { m[1] - 0.48 };
        let r = wide / 2.0;
        (level.has_collisions(host, [m[0] - r, feet, m[2] - r, m[0] + r, feet + high, m[2] + r]) == Some(false)).then_some([m[0], feet, m[2]])
    })
}
/// Turns a block to the player who places it.
pub fn turned(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
    let way = ["north", "east", "south", "west"][((event.context.yaw / 90.0).round() as i32).rem_euclid(4) as usize];
    Some(Some(level.state_with_property(event.state, "facing", way)?))
}
/// Sets one property of the block at `pos`; nothing happens when it has that value already.
pub fn mark(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, key: &str, value: &str) -> bool {
    if level.block_property(host, pos, key).is_none_or(|v| v == value) { return false; }
    let Some(state) = level.block_state(host, pos) else { return false };
    let Ok(state) = state.with(&host.block_states(), key, value) else { return false };
    level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS) == Ok(true)
}
pub fn block_at(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> String { level.block_state(host, pos).map(|s| s.block().id(host).to_string()).unwrap_or_default() }
/// What a block draws besides its model, as the players' games get it.
static SHOWN: LazyLock<Mutex<HashMap<(&'static str, Pos), Compound>>> = LazyLock::new(Default::default);
pub fn show(host: &mut dyn ServerHost, pos: Pos, tag: Compound) {
    let key = (host.dimension(), pos);
    { let mut all = SHOWN.lock().unwrap(); if all.get(&key) == Some(&tag) { return; } all.insert(key, tag); }
    host.block_entity_sync(pos);
}
pub fn shown(level: LevelRef, pos: Pos) -> Option<Compound> { SHOWN.lock().unwrap().get(&(level.dimension_id(), pos)).cloned() }
pub fn unshow(dim: &'static str, pos: Pos) { SHOWN.lock().unwrap().remove(&(dim, pos)); }

#[cfg(test)]
mod keeps {
    use super::*;
    #[test]
    fn what_a_block_keeps_comes_back() {
        let mut k = Kept::default();
        assert_eq!(k.put(3..5, &Thing::new("minecraft:diamond", 100), 64), 0);
        assert_eq!((k.slot(3).n, k.slot(4).n), (64, 36));
        assert_eq!(k.put(3..5, &Thing::new("minecraft:diamond", 100), 64), 72, "what has no room is handed back");
        let mut named = Thing::new("minecraft:diamond_sword", 1);
        named.data.insert("minecraft:custom_data".into(), Tag::String("v2|weapon|epic".into()));
        assert_eq!(k.put(0..1, &named, 1), 0);
        k.set("fe", 5_000_000_000);
        k.say("owner", "someone");
        let back = Kept::load(&k.save());
        assert!(back == k, "a saved block must come back the same");
        assert_eq!(back.slot(0).data, named.data);
        assert_eq!(k.take(4, 1000).n, 64);
        assert!(k.slot(4).empty());
    }
}
