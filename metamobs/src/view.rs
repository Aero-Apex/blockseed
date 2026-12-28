//! The screen of a cage: the creature turning, what it gives and how often, drops, experience.
use crate::base::*;
use crate::cage::*;
use crate::kit::{GOLD, GREEN};
use crate::screen::*;
use mod_api::*;

pub mod act { pub const TAKE: u8 = 1; pub const CARD: u8 = 2; pub const XP: u8 = 3; }
const RED: u32 = 0xFFE2_3E4E;

/// How large a creature is drawn, in percent, so that it stays inside its field.
fn fits(kind: &str) -> i64 { crate::model::index(kind).map_or(100, |i| { let m = &crate::mobs::MOBS[i]; (3400.0 / m.high).min(3400.0 / m.wide).min(140.0) as i64 }) }

pub fn tell(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, _: PlayerRef) -> Option<View> {
    let c = cage(block)?;
    let short = block.trim_start_matches("metamobs:");
    let k = kept(host, pos);
    let mut v = View::new(block, RED);
    v.bag = true;
    let word = match k.num("said") { said::WORKS => "works", said::FULL => "full", said::NONE => "none", _ => "empty" };
    v.status(match k.num("said") { said::WORKS => GOOD, said::FULL => BAD, _ => WAITS }, &format!("said.{word}.{short}"), "");
    v.head(if c.nets > 1 { "nets" } else { "net" });
    for i in 0..c.nets {
        let s = k.slot(i);
        match held(s) {
            Some(h) => { let name = format!("entity.{}", h.kind.replace(':', ".")); v.add(Part { kind: kind::CREATURE, id: h.kind.clone(), n: 1, most: fits(&h.kind), act: act::TAKE, arg: i as i64, on: true, tip: vec![name, format!("round|{}", secs(&h) * 2 / if c.creative { 20 } else { 2 + k.num("cards") }), "net.out".into()], ..Part::default() }); }
            None => { v.add(slot(s, FULL).tip("net.in")); }
        }
    }
    if !c.creative {
        for i in 0..CARDS { let on = i < k.num("cards"); v.add(slot(&if on { Thing::new(SPEED, 1) } else { Thing::default() }, SPEED).act(act::CARD, i64::from(on)).on(on).color(GOLD).tip(if on { "card.out".to_owned() } else { format!("card.in|{SPEED}") }).tip("card.cards")); }
    }
    let mut seen: Vec<(String, i64, i64, u64)> = vec![];
    for i in 0..c.nets { if let Some(h) = held(k.slot(i)) { for g in gives(&h) { if !seen.iter().any(|s| s.0 == g.0) { seen.push(g); } } } }
    if !seen.is_empty() {
        v.head("gives");
        for (id, a, b, often) in &seen {
            // How often there is at least one: a drop of 0 to 2 comes in two of three rounds.
            let some = if *a > 0 { *often as f64 } else { *often as f64 * *b as f64 / (*b + 1) as f64 } / 10.0;
            let n = if a == b { format!("{a}") } else { format!("{a}-{b}") };
            v.add(slot(&Thing::new(id.clone(), 1), "").tip(format!("often|{}", if some < 10.0 { format!("{some:.1}") } else { format!("{some:.0}") })).tip(n));
        }
    }
    v.head("out");
    for i in OUT { v.add(slot(k.slot(i), "").act(act::TAKE, i as i64)); }
    let xp = k.num("xp");
    v.add(slot(&Thing::new(if xp > 0 { "minecraft:experience_bottle" } else { "" }, xp), "minecraft:experience_bottle").act(act::XP, 0).on(xp > 0).color(GREEN).tip(format!("xp|{xp}")).tip("xp.take"));
    let near = vault(host, level, pos).is_some();
    v.text(if near { "vault.near" } else { "vault.none" }, "");
    Some(v)
}

pub fn obey(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef, ask: Ask) {
    let Some(c) = cage(block) else { return };
    match ask.act {
        act::TAKE => {
            let i = ask.arg.max(0) as usize;
            if i >= OUT.end || (i < 4 && i >= c.nets) { return; }
            let t = change(host, pos, |k| { if i < 4 { k.set(&format!("p{i}"), 0); } k.take(i, if ask.more { 2304 } else { 64 }) });
            if !t.empty() { give(host, player, &t); if i < 4 { ring(host, level, pos, "minecraft:block.iron_door.open", 0.5, 1.5); } }
        }
        act::XP => {
            let n = change(host, pos, |k| { let n = k.num("xp"); k.set("xp", 0); n });
            if n > 0 { player.give_experience_points(host, n as u32); let _ = player.play_sound(host, "minecraft:entity.experience_orb.pickup", SoundSource::Players, 0.6, 0.8); }
        }
        act::CARD if !c.creative => {
            let have = kept(host, pos).num("cards");
            if ask.arg == 0 { if have < CARDS && pay(host, player, SPEED, 1) { change(host, pos, |k| { k.add("cards", 1); }); ring(host, level, pos, "minecraft:block.amethyst_block.chime", 1.0, 1.4); } }
            else if have > 0 { change(host, pos, |k| { k.add("cards", -1); }); give(host, player, &Thing::new(SPEED, 1)); }
        }
        BAG => {
            let Some((at, stack)) = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(s, _)| i64::from(*s) == ask.arg) else { return };
            let t = Thing::of(&*host, &stack);
            if t.id == SPEED { obey(host, level, pos, block, player, Ask { act: act::CARD, arg: 0, more: false }); return; }
            if held(&t).is_none() { return; }
            if change(host, pos, |k| k.put(0..c.nets, &t, 1)) == 0 { let _ = player.set_inventory_slot(host, at, None); ring(host, level, pos, "minecraft:block.iron_door.close", 0.6, 1.4); }
        }
        _ => {}
    }
}
