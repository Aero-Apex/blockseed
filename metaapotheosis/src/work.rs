//! What the five blocks do.
use crate::base::*;
use crate::gear::*;
use mod_api::*;
use std::ops::Range;

/// How many relics one vault holds.
pub const ROOM: usize = 270;
pub const IN: Range<usize> = 0..9;
pub const OUT: Range<usize> = 9..18;
pub const STOCK: Range<usize> = 18..24;
const FOE: &str = "metaapotheosis.called";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Relics, Salvager, Reforger, Loom, Altar }
pub fn kind_at(block: &str) -> Option<Kind> {
    Some(match block { "metaapotheosis:relic_vault" => Kind::Relics, "metaapotheosis:meta_salvager" => Kind::Salvager, "metaapotheosis:meta_reforger" => Kind::Reforger, "metaapotheosis:gem_loom" => Kind::Loom, "metaapotheosis:boss_altar" => Kind::Altar, _ => return None })
}
pub mod said { pub const EMPTY: i64 = 0; pub const WORKS: i64 = 1; pub const FULL: i64 = 2; pub const NEEDS: i64 = 3; pub const KEEPS: i64 = 4; pub const DONE: i64 = 5; pub const ALIVE: i64 = 6; pub const WAIT: i64 = 7; pub const ROOM: i64 = 8; pub const READY: i64 = 9; }

/// The nearest Relic Vault, looked for like a Meta Vault.
pub fn relics(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> Option<Pos> {
    let far = |p: &Pos| (0..3).map(|i| (p[i] - pos[i]).abs()).max().unwrap_or(0);
    level.block_entities(host, pos.map(|v| v - REACH), pos.map(|v| v + REACH + 1)).unwrap_or_default().iter().filter(|b| b.id == "metaapotheosis:relic_vault").map(|b| b.pos).min_by_key(|p| (far(p), *p))
}
/// How much of `id` a machine has, its own store and the vault nearby together.
pub fn has(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, id: &str) -> i64 {
    let own: i64 = { let k = kept(host, pos); STOCK.map(|i| k.slot(i)).filter(|s| s.id == id).map(|s| s.n).sum() };
    let there = match vault(host, level, pos) { Some(v) => list(host, level, v).iter().filter(|(i, _)| i == id).map(|(_, n)| n).sum(), None => 0 };
    own + there
}
fn spend(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, id: &str, n: i64) -> bool {
    let mut left = change(host, pos, |k| { let mut left = n; for i in STOCK { if k.slot(i).id == id && left > 0 { left -= k.take(i, left).n; } } left });
    if left > 0 { if let Some(v) = vault(host, level, pos) { left -= fetch(host, level, v, id, left); } }
    if left > 0 && left < n { change(host, pos, |k| { k.put(STOCK, &Thing::new(id, n - left), 64); }); }
    left < 1
}
/// All of `cost`, or nothing.
fn pay_all(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, cost: &[(&str, i64)]) -> bool {
    if cost.iter().any(|(id, n)| has(host, level, pos, id) < *n) { return false; }
    cost.iter().all(|(id, n)| spend(host, level, pos, id, *n))
}
pub fn reforge_cost(r: usize) -> [(&'static str, i64); 2] { [(MATERIAL[r], r as i64 + 1), (DUST, [1, 1, 2, 3, 4][r])] }
/// What joining two gems of rarity `r` costs besides them.
pub fn loom_cost(r: usize) -> [(&'static str, i64); 2] { [(DUST, (r as i64 + 1) * 3), (MATERIAL[(r + 1).min(4)], r as i64 + 2)] }
pub const CALL: [i64; 5] = [6, 10, 18, 32, 56];
fn pace(k: &Kept) -> i64 { 10 * (2 + k.num("cards")) / 2 }

pub fn turn(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, kind: Kind) {
    if !due(pos, 10) { return; }
    match kind {
        Kind::Relics => if due(pos, 40) {
            let k = kept(host, pos);
            // The three best ones stand in the window.
            let mut best: Vec<&Thing> = k.slots.iter().filter(|s| !s.empty()).collect();
            best.sort_by_key(|t| std::cmp::Reverse(rank(t)));
            let names: Vec<&str> = best.iter().take(3).map(|t| t.id.as_str()).collect();
            let tint = best.first().map_or(0, |t| rank(t) as i32);
            show(host, pos, [("items".into(), Tag::String(names.join(",").as_str().into())), ("tint".into(), Tag::Int(tint))].into());
        },
        Kind::Salvager => salvage(host, level, pos),
        Kind::Reforger => reforge(host, level, pos),
        Kind::Loom => weave(host, level, pos),
        Kind::Altar => altar(host, level, pos),
    }
}
/// Says how the machine is doing and what it shows.
fn tell(host: &mut dyn ServerHost, pos: Pos, word: i64, item: &str, tint: usize) {
    change(host, pos, |k| k.set("said", word));
    show(host, pos, [("items".into(), Tag::String(item.into())), ("tint".into(), Tag::Int(tint as i32)), ("on".into(), Tag::Int(i32::from(word == said::WORKS)))].into());
}
/// Takes what `wants` says out of the Relic Vault nearby, one thing.
fn pull(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, wants: impl Fn(&Thing) -> bool) -> Option<Thing> {
    let at = relics(host, level, pos)?;
    let k = kept(host, at);
    let i = (0..k.slots.len()).filter(|i| !k.slot(*i).empty() && wants(k.slot(*i))).min_by_key(|i| rank(k.slot(*i)))?;
    let t = change(host, at, |k| k.take(i, 1));
    (!t.empty()).then_some(t)
}
fn salvage(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    hand_on(host, level, pos, OUT, 0);
    let k = kept(host, pos);
    let upto = k.num("upto") as usize;
    let good = |t: &Thing| rank(t) <= upto;
    if k.num("auto") > 0 && due(pos, 20) && IN.clone().all(|i| k.slot(i).empty()) {
        if let Some(t) = pull(host, level, pos, |t| good(t) && gear(t).is_none_or(|g| g.gems.is_empty())) { change(host, pos, |k| { k.put(IN, &t, 1); }); }
    }
    let k = kept(host, pos);
    let Some(i) = IN.clone().find(|i| relic(k.slot(*i)) && good(k.slot(*i))) else {
        let some = IN.clone().any(|i| !k.slot(i).empty());
        change(host, pos, |k| k.set("time", 0));
        tell(host, pos, if some { said::KEEPS } else { said::EMPTY }, "", 0);
        return;
    };
    let t = k.slot(i).clone();
    let (mut gives, r) = match (gear(&t), gem(&t)) {
        (Some(g), _) => (vec![Thing::new(MATERIAL[g.rarity], 2)], g.rarity),
        (_, Some((_, r))) => (vec![Thing::new(DUST, r as i64 + 2)], r),
        _ => return,
    };
    // Gems come out whole: only the piece itself is taken apart.
    if let Some(g) = gear(&t) { if !creative(&t) { gives.extend(g.gems.iter().map(|(k, r)| new_gem(k, *r))); } }
    let mut next = (*k).clone();
    if gives.iter().any(|g| next.put(OUT, g, 64) > 0) { tell(host, pos, said::FULL, &t.id, r); return; }
    if k.num("time") + pace(&k) < 40 { change(host, pos, |k| { k.add("time", pace(k)); }); tell(host, pos, said::WORKS, &t.id, r); return; }
    next.take(i, 1);
    next.set("time", 0);
    keep(host, pos, next);
    ring(host, level, pos, "minecraft:block.grindstone.use", 0.35, 1.2 + 0.2 * part() as f32);
    let m = mid(pos);
    sparks(host, level, "minecraft:electric_spark", [m[0], m[1] + 0.7, m[2]], 0.2, 5);
    tell(host, pos, said::WORKS, &t.id, r);
}
pub fn creative(t: &Thing) -> bool { matches!(t.data.get(&DATA.into()), Some(Tag::Compound(c)) if c.get(&"metaapotheosis".into()).is_some()) }
fn reforge(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let k = kept(host, pos);
    let t = k.slot(0).clone();
    let r = (k.num("want") as usize).min(4);
    let stop = |host: &mut dyn ServerHost, word: i64| { change(host, pos, |k| { k.set("run", 0); k.set("time", 0); }); tell(host, pos, word, &t.id, rank(&t)); };
    let Some(kind) = kind_of(&t.id).filter(|_| t.n == 1) else { stop(host, said::EMPTY); return };
    if k.num("run") == 0 { tell(host, pos, if k.num("done") > 0 { said::DONE } else { said::READY }, &t.id, rank(&t)); return; }
    if k.num("time") + pace(&k) < 30 { change(host, pos, |k| { k.add("time", pace(k)); }); tell(host, pos, said::WORKS, &t.id, r); return; }
    if !pay_all(host, level, pos, &reforge_cost(r)) { stop(host, said::NEEDS); return; }
    let old = gear(&t);
    let new = roll(kind, r, old.map(|g| g.gems).unwrap_or_default());
    let want = k.word("affix").to_owned();
    let done = want.is_empty() || r == 0 || !pool(kind).contains(&want.as_str()) || new.affixes.iter().any(|(a, _)| *a == want);
    let mut t2 = t.clone();
    set_gear(&mut t2, &new);
    change(host, pos, |k| { *k.slot_mut(0) = t2.clone(); k.add("tries", 1); k.set("time", 0); if done { k.set("run", 0); k.set("done", 1); } });
    let m = mid(pos);
    if done {
        ring(host, level, pos, "minecraft:block.smithing_table.use", 0.9, 0.9);
        ring(host, level, pos, "minecraft:block.amethyst_block.resonate", 1.0, 0.8 + 0.15 * r as f32);
        sparks(host, level, "minecraft:enchant", [m[0], m[1] + 1.0, m[2]], 0.4, 30);
    } else { ring(host, level, pos, "minecraft:block.anvil.use", 0.12, 1.5 + 0.2 * part() as f32); }
    tell(host, pos, if done { said::DONE } else { said::WORKS }, &t2.id, r);
}
fn weave(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    // Finished gems go back to the Relic Vault.
    if let Some(at) = relics(host, level, pos) { let k = kept(host, pos); for i in OUT { let t = k.slot(i).clone(); if t.empty() { continue; } let left = change(host, at, |v| v.put(0..ROOM, &t, 64)); if left < t.n { change(host, pos, |k| { k.take(i, t.n - left); }); } } }
    let k = kept(host, pos);
    let stop = if k.num("upto") > 0 { k.num("upto") as usize } else { 4 };
    let good = |t: &Thing| gem(t).is_some_and(|g| g.1 < stop);
    let pair = |k: &Kept| -> Option<(usize, usize)> {
        for a in IN { if !good(k.slot(a)) { continue; } if k.slot(a).n > 1 { return Some((a, a)); } for b in a + 1..IN.end { if k.slot(a).same(k.slot(b)) { return Some((a, b)); } } }
        None
    };
    if pair(&k).is_none() && k.num("auto") > 0 && due(pos, 20) {
        if let Some(at) = relics(host, level, pos) {
            let v = kept(host, at);
            let all: Vec<usize> = (0..v.slots.len()).filter(|i| good(v.slot(*i))).collect();
            let two = all.iter().find_map(|a| if v.slot(*a).n > 1 { Some((*a, *a)) } else { all.iter().find(|b| *b > a && v.slot(**b).same(v.slot(*a))).map(|b| (*a, *b)) });
            if let Some((a, b)) = two {
                if IN.clone().filter(|i| k.slot(*i).empty()).count() > 1 { let (x, y) = change(host, at, |v| (v.take(a, 1), v.take(b, 1))); change(host, pos, |k| { k.put(IN, &x, 64); k.put(IN, &y, 64); }); }
            }
        }
    }
    let k = kept(host, pos);
    let Some((a, b)) = pair(&k) else { change(host, pos, |k| k.set("time", 0)); tell(host, pos, said::EMPTY, "", 0); return };
    let (name, r) = gem(k.slot(a)).unwrap_or_default();
    let id = k.slot(a).id.clone();
    let new = new_gem(&name, r + 1);
    if !k.room(OUT, &new, 64) { tell(host, pos, said::FULL, &id, r); return; }
    if loom_cost(r).iter().any(|(i, n)| has(host, level, pos, i) < *n) { change(host, pos, |k| { k.set("lacks", r as i64 + 1); }); tell(host, pos, said::NEEDS, &id, r); return; }
    if k.num("time") + pace(&k) < 60 { change(host, pos, |k| { k.add("time", pace(k)); k.set("lacks", 0); }); tell(host, pos, said::WORKS, &id, r); return; }
    if !pay_all(host, level, pos, &loom_cost(r)) { return; }
    change(host, pos, |k| { k.take(a, 1); k.take(b, 1); k.put(OUT, &new, 64); k.set("time", 0); });
    ring(host, level, pos, "minecraft:block.amethyst_cluster.break", 0.8, 0.8 + 0.15 * r as f32);
    let m = mid(pos);
    sparks(host, level, "minecraft:end_rod", [m[0], m[1] + 0.8, m[2]], 0.2, 8);
    tell(host, pos, said::WORKS, &new.id, r + 1);
}

// --- the altar ---
const NAMES: [&str; 12] = ["Grimwald", "Ysolde", "Borrak", "Tamsin", "Oldric", "Verena", "Kaldur", "Morwen", "Hroth", "Selka", "Bram", "Isgrid"];
const WHO: [&str; 10] = ["the Unbroken", "the Lantern Thief", "Breaker of Gates", "the Pale", "Who Never Sleeps", "the Stonehearted", "the Last Guard", "of the Red Road", "the Hollow King", "the Tide Caller"];
const MOBS: [&str; 6] = ["zombie", "husk", "skeleton", "stray", "wither_skeleton", "vindicator"];
pub fn alive(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    let m = mid(pos);
    level.entities_in(host, m.map(|v| v - 40.0), m.map(|v| v + 40.0)).unwrap_or_default().iter().any(|e| e.tags(host).unwrap_or_default().iter().any(|t| t == FOE) && e.is_alive(host) == Some(true))
}
fn free_above(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> bool { (1..4).all(|d| block_at(host, level, [pos[0], pos[1] + d, pos[2]]).ends_with("air")) }
/// Pays for a boss and starts to call it. The player's click.
pub fn call(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let k = kept(host, pos);
    let r = (k.num("want") as usize).min(4);
    if level.difficulty(&*host) == Some("peaceful") || k.num("calls") > 0 || k.num("rest") > 0 || alive(host, level, pos) || !free_above(host, level, pos) { return; }
    if !pay_all(host, level, pos, &[(DUST, CALL[r])]) { return; }
    change(host, pos, |k| { k.set("calls", 60); k.set("calling", r as i64); });
    ring(host, level, pos, "minecraft:block.respawn_anchor.charge", 1.0, 0.6);
}
fn altar(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let k = kept(host, pos);
    let r = (k.num("want") as usize).min(4);
    let m = mid(pos);
    if k.num("calls") > 0 {
        let left = change(host, pos, |k| k.add("calls", -10));
        let r = k.num("calling") as usize;
        sparks(host, level, "minecraft:reverse_portal", [m[0], m[1] + 1.2, m[2]], 0.5, 24);
        ring(host, level, pos, "minecraft:block.beacon.ambient", 0.9, 0.6 + 0.2 * (6 - left / 10) as f32);
        if left < 1 { change(host, pos, |k| k.set("rest", 40)); arrive(host, level, pos, r.min(4)); }
        tell(host, pos, said::WORKS, MATERIAL[r.min(4)], r);
        return;
    }
    if k.num("rest") > 0 { change(host, pos, |k| { k.add("rest", -1); }); }
    let word = if due(pos, 20) { if alive(host, level, pos) { said::ALIVE } else if k.num("rest") > 0 { said::WAIT } else if !free_above(host, level, pos) { said::ROOM } else if has(host, level, pos, DUST) < CALL[r] { said::NEEDS } else { said::READY } } else { k.num("said") };
    tell(host, pos, word, MATERIAL[r], r);
}
fn arrive(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, r: usize) {
    let m = mid(pos);
    let at = [m[0], m[1] + 0.6, m[2]];
    let kind = format!("minecraft:{}", MOBS[below(MOBS.len() as u64) as usize]);
    // `Command` instead of `Natural`: it is made here, so Apotheosis must not turn it into one of its own.
    let Some(e) = level.spawn_mob(host, &kind, at, SpawnReason::Command) else { change(host, pos, |k| { k.put(STOCK, &Thing::new(DUST, CALL[r]), 64); }); return };
    for old in e.tags(host).unwrap_or_default() { if old.starts_with("apotheosis:boss") { let _ = e.remove_tag(host, &old); } }
    e.add_tag(host, &format!("apotheosis:boss_{}", RARITY[r]));
    e.add_tag(host, FOE);
    let name = format!("[{}{}] {} {}", RARITY[r][..1].to_uppercase(), &RARITY[r][1..], NAMES[below(12) as usize], WHO[below(10) as usize]);
    let mut text = Text::literal(name);
    text.style.color = Some(format!("#{:06x}", COLOR[r] & 0xFF_FFFF).into());
    let _ = e.set_custom_name(host, Some(text));
    e.set_custom_name_visible(host, true);
    if let Some(living) = host.living(e) {
        let life = [40.0, 60.0, 90.0, 135.0, 190.0][r];
        for (key, v) in [("max_health", life), ("attack_damage", [4.0, 6.0, 9.0, 12.0, 16.0][r]), ("armor", [4.0, 8.0, 12.0, 16.0, 20.0][r]), ("knockback_resistance", [0.2, 0.35, 0.5, 0.65, 0.8][r]), ("follow_range", 40.0)] { living.set_attribute_base(host, &format!("minecraft:{key}"), v); }
        living.set_health(host, life as f32);
        let metal = ["iron", "iron", "diamond", "diamond", "netherite"][r];
        let hand = if matches!(kind.as_str(), "minecraft:skeleton" | "minecraft:stray") { "minecraft:bow".to_owned() } else { format!("minecraft:{metal}_sword") };
        for (slot, id) in [(EquipmentSlot::MainHand, hand), (EquipmentSlot::Head, format!("minecraft:{metal}_helmet")), (EquipmentSlot::Chest, format!("minecraft:{metal}_chestplate")), (EquipmentSlot::Legs, format!("minecraft:{metal}_leggings")), (EquipmentSlot::Feet, format!("minecraft:{metal}_boots"))] {
            let mut t = Thing::new(id, 1);
            if let Some(kind) = kind_of(&t.id) { let g = roll(kind, r, vec![]); set_gear(&mut t, &g); }
            let stack = t.stack(&*host, 1);
            let _ = living.set_equipment(host, slot, stack);
        }
    }
    ring(host, level, pos, "minecraft:entity.wither.spawn", 0.5, 1.3);
    ring(host, level, pos, "minecraft:entity.lightning_bolt.impact", 0.8, 0.8);
    sparks(host, level, "minecraft:flash{color:[0.8,0.5,1.0,1.0]}", [m[0], m[1] + 1.4, m[2]], 0.0, 1);
    sparks(host, level, "minecraft:witch", [m[0], m[1] + 1.4, m[2]], 0.6, 50);
}
