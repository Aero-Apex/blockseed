//! What a cage does: a net with a creature in it gives that creature's drops, one round after the other.
use crate::base::*;
use crate::mobs::*;
use crate::model::index;
use mod_api::*;

pub const NET: &str = "metamobs:mob_net";
pub const FULL: &str = "metamobs:full_net";
pub const OUT: std::ops::Range<usize> = 4..13;
pub const MOST_XP: i64 = 30_000;
/// Sheep's wool by the number the game keeps, with the colour it is drawn in.
const WOOL: [(&str, u32); 16] = [("white", 0xF0F4F4), ("orange", 0xF07F1C), ("magenta", 0xC24CB8), ("light_blue", 0x3DACD6), ("yellow", 0xF5C32F), ("lime", 0x79B91D), ("pink", 0xEB87A6), ("gray", 0x40484B), ("light_gray", 0x8D8D86), ("cyan", 0x168A91), ("purple", 0x7A2CAA), ("blue", 0x363D9B), ("brown", 0x73482A), ("green", 0x546D1A), ("red", 0x9F2823), ("black", 0x1B1C21)];

pub mod said { pub const EMPTY: i64 = 0; pub const WORKS: i64 = 1; pub const FULL: i64 = 2; pub const NONE: i64 = 3; }
#[derive(Clone, Copy, PartialEq)]
pub struct Cage { pub nets: usize, pub creative: bool }
pub fn cage(block: &str) -> Option<Cage> { match block { "metamobs:mob_cage" => Some(Cage { nets: 1, creative: false }), "metamobs:creative_cage" => Some(Cage { nets: 4, creative: true }), _ => None } }

fn part<'a>(c: &'a Compound, key: &str) -> Option<&'a Compound> { match c.get(&key.into()) { Some(Tag::Compound(c)) => Some(c), _ => None } }
fn word(c: &Compound, key: &str) -> String { match c.get(&key.into()) { Some(Tag::String(s)) => s.to_string_lossy(), _ => String::new() } }
/// What a net holds.
pub struct Held { pub kind: String, pub hp: i64, pub data: Compound }
pub fn held(net: &Thing) -> Option<Held> {
    if net.id != FULL { return None; }
    let all = part(part(&net.data, DATA)?, "metamobs")?;
    let kind = word(all, "kind");
    (!kind.is_empty()).then(|| Held { kind, hp: match all.get(&"hp".into()) { Some(Tag::Int(n)) => i64::from(*n), _ => 20 }, data: part(all, "nbt").cloned().unwrap_or_default() })
}
/// A net with this creature in it, in the creature's colours and with its name.
pub fn filled(kind: &str, hp: f32, mut nbt: Compound, name: Text) -> Thing {
    for key in ["UUID", "Pos", "Motion", "leash", "Passengers", "id", "OnGround", "FallDistance", "fall_distance", "PortalCooldown", "Fire", "HurtTime", "Brain", "TicksFrozen"] { nbt.remove(&key.into()); }
    let all: Compound = [("kind".into(), Tag::String(kind.into())), ("hp".into(), Tag::Int(hp.ceil() as i32)), ("nbt".into(), Tag::Compound(nbt))].into();
    let (a, b) = index(kind).map_or((0xE2_485A, 0x70_1828), |i| (MOBS[i].a, MOBS[i].b));
    let mut t = Thing::new(FULL, 1);
    t.data.insert(DATA.into(), Tag::Compound([("metamobs".into(), Tag::Compound(all))].into()));
    t.data.insert("minecraft:custom_model_data".into(), Tag::Compound([("colors".into(), Tag::List([a, b].iter().map(|c| Tag::Int(*c)).collect()))].into()));
    let _ = name;
    t
}
pub fn wool(h: &Held) -> (&'static str, u32) { WOOL[match h.data.get(&"Color".into()) { Some(Tag::Byte(n)) => *n as usize, _ => 0 } & 15] }
/// How long one round takes, in seconds: strong creatures take longer.
pub fn secs(h: &Held) -> i64 { 15 + h.hp.clamp(5, 225) }
/// What a creature gives, as (item, least, most, in a thousand); nothing for one only its own mod knows.
pub fn gives(h: &Held) -> Vec<(String, i64, i64, u64)> {
    let Some(i) = index(&h.kind) else { return vec![] };
    MOBS[i].drops.iter().map(|(id, a, b, c)| (if *id == "@wool" { format!("minecraft:{}_wool", wool(h).0) } else { (*id).to_owned() }, *a, *b, *c)).collect()
}
fn roll(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, h: &Held) -> Vec<Thing> {
    if index(&h.kind).is_some() {
        return gives(h).into_iter().filter_map(|(id, a, b, c)| { let n = if below(1000) < c { a + below((b - a + 1).max(1) as u64) as i64 } else { 0 }; (n > 0).then(|| Thing::new(id, n)) }).collect();
    }
    // Other mods' creatures: their own loot table, rolled by the game.
    let Some((ns, name)) = h.kind.split_once(':') else { return vec![] };
    let got = level.roll_loot(host, &format!("{ns}:entities/{name}"), mid(pos), None, None).ok().flatten().unwrap_or_default();
    got.iter().map(|s| Thing::of(&*host, s)).collect()
}

pub fn turn(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, c: Cage) {
    if !due(pos, 20) { return; }
    let old = kept(host, pos);
    let mut k = (*old).clone();
    let pace = if c.creative { 200 } else { 10 * (2 + k.num("cards")) };
    let mut why = said::EMPTY;
    let mut tag = Compound::new();
    let (mut kinds, mut times) = (vec![], vec![]);
    for i in 0..c.nets {
        let Some(h) = held(k.slot(i)) else { kinds.push(String::new()); times.push(0); continue };
        let need = secs(&h) * 20;
        let key = format!("p{i}");
        let known = index(&h.kind).is_none_or(|i| !MOBS[i].drops.is_empty());
        if !known { why = why.max(said::NONE); }
        // Drops wait inside until there is room for them; nothing is thrown away.
        let mut stuck = false;
        if k.add(&key, pace) >= need {
            let got = roll(host, level, pos, &h);
            let mut next = k.clone();
            if got.iter().all(|t| next.put(OUT, t, 64) == 0) {
                next.add(&key, -need);
                let xp = index(&h.kind).map_or(3, |i| MOBS[i].xp) * if c.creative { 2 } else { 1 };
                next.set("xp", (next.num("xp") + xp).min(MOST_XP));
                k = next;
                if below(3) == 0 { ring(host, level, pos, "minecraft:entity.player.attack.sweep", 0.12, 1.3); }
            } else { stuck = true; k.set(&key, need); }
        }
        if stuck { why = said::FULL; } else if known && why != said::FULL { why = said::WORKS; }
        times.push(if stuck { 0 } else { (need / pace.max(1) * 20) as i32 });
        if h.kind == "minecraft:sheep" { tag.insert(format!("wool{i}").as_str().into(), Tag::Int(wool(&h).1 as i32)); }
        kinds.push(h.kind);
    }
    k.set("said", why);
    if k != *old { keep(host, pos, k); }
    hand_on(host, level, pos, OUT, 0);
    tag.insert("kinds".into(), Tag::String(kinds.join(",").as_str().into()));
    tag.insert("times".into(), Tag::List(times.into_iter().map(Tag::Int).collect()));
    show(host, pos, tag);
}

/// A tag as the game's commands write it.
pub fn written(t: &Tag, out: &mut String) {
    use std::fmt::Write;
    let list = |items: Vec<String>, kind: &str, out: &mut String| { let _ = write!(out, "[{kind}{}]", items.join(",")); };
    match t {
        Tag::Byte(n) => { let _ = write!(out, "{n}b"); }
        Tag::Short(n) => { let _ = write!(out, "{n}s"); }
        Tag::Int(n) => { let _ = write!(out, "{n}"); }
        Tag::Long(n) => { let _ = write!(out, "{n}L"); }
        Tag::Float(n) => { let v = f32::from_bits(*n); let _ = write!(out, "{}f", if v.is_finite() { v } else { 0.0 }); }
        Tag::Double(n) => { let v = f64::from_bits(*n); let _ = write!(out, "{}d", if v.is_finite() { v } else { 0.0 }); }
        Tag::String(s) => quoted(&s.to_string_lossy(), out),
        Tag::ByteArray(v) => list(v.iter().map(|n| format!("{n}b")).collect(), "B;", out),
        Tag::IntArray(v) => list(v.iter().map(ToString::to_string).collect(), "I;", out),
        Tag::LongArray(v) => list(v.iter().map(|n| format!("{n}L")).collect(), "L;", out),
        Tag::List(v) => { out.push('['); for (i, t) in v.iter().enumerate() { if i > 0 { out.push(','); } written(t, out); } out.push(']'); }
        Tag::Compound(c) => { out.push('{'); for (i, (k, t)) in c.iter().enumerate() { if i > 0 { out.push(','); } quoted(&k.to_string_lossy(), out); out.push(':'); written(t, out); } out.push('}'); }
        #[allow(unreachable_patterns)]
        _ => out.push_str("0b"),
    }
}
fn quoted(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() { match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"), '\n' => out.push_str("\\n"), c => out.push(c) } }
    out.push('"');
}
/// Lets the creature in `net` out at `at`, as it was. False when the game refuses.
pub fn free(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, net: &Thing, at: [f64; 3]) -> bool {
    let Some(h) = held(net) else { return false };
    if !h.kind.chars().all(|c| c.is_ascii_alphanumeric() || "_:./-".contains(c)) { return false; }
    let mut text = String::new();
    written(&Tag::Compound(h.data), &mut text);
    let line = format!("execute in {} run summon {} {:.3} {:.3} {:.3} {text}", level.dimension_id(), h.kind, at[0], at[1], at[2]);
    if player.entity().run_command_silent(host, &line, PermissionLevel::Gamemasters) { return true; }
    let _ = host.messages().console_log(crate::ID, ConsoleLevel::Warn, &format!("could not let it out: {line}"));
    false
}
