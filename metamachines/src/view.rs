//! The machines' screens, as the server describes them.
use crate::base::*;
use crate::frame::*;
use crate::screen::*;
use crate::work::*;
use mod_api::*;

pub mod act {
    pub const BUILD: u8 = 1;
    pub const POWER: u8 = 2;
    /// A slot was clicked: its things go to the player.
    pub const TAKE: u8 = 3;
    /// A card slot: puts one in, or takes one out.
    pub const CARD: u8 = 4;
    pub const AUTO: u8 = 5;
    pub const ORE: u8 = 6;
}
/// The cards a machine takes: what counts them, the item, and how many.
pub fn cards(work: Work) -> &'static [(&'static str, &'static str, i64)] {
    match work { Work::Bloom => &[("cards", SPEED, CARDS), ("range", RANGE, 1), ("harvest", HARVEST, 1)], _ => &[("cards", SPEED, CARDS)] }
}
fn number(n: i64) -> String { crate::kit::short(n.max(0) as u64) }

pub fn tell(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef) -> Option<View> {
    let kind = kind_of(block)?;
    let mut v = View::new(block, kind.color);
    let gone = missing(host, level, pos);
    if !gone.is_empty() {
        v.status(BAD, "said.parts", &gone.len().to_string());
        v.text("help.parts", "");
        v.head("parts");
        let mine = player.inventory_slots(host).unwrap_or_default();
        for id in PARTS {
            let id = format!("metamachines:{id}");
            let need = gone.iter().filter(|(_, g)| *g == id).count() as i64;
            if need < 1 { continue; }
            let have: i64 = mine.iter().filter(|(_, s)| s.item().id(&*host).to_string() == id).map(|(_, s)| i64::from(s.count())).sum();
            v.add(slot(&Thing::new(id, need), "").on(have >= need).color(if have >= need { crate::kit::GREEN } else { crate::kit::RED }).tip(format!("have|{have}")));
        }
        v.add(button("build", act::BUILD, 0).tip("build.text"));
        return Some(v);
    }
    let k = kept(host, pos);
    let said = k.num("said");
    let mood = match said { said::WORKS => GOOD, said::POWER | said::FULL | said::PHASE => BAD, _ => WAITS };
    let word = ["wait", "works", "nothing", "power", "full", "off", "phase"][said.clamp(0, 6) as usize];
    v.status(mood, &format!("said.{word}.{}", kind.id), "");
    match kind.work {
        Work::Bloom => {
            v.bar("bloom.boost", boost(&k), 250, format!("+{}%", boost(&k)), kind.color);
            let side = 2 * reach(&k) + 1;
            v.text("bloom.field", &format!("{side} x {side}"));
        }
        _ => v.bar("energy", k.num("fe"), kind.holds, format!("{} / {} FE", number(k.num("fe")), number(kind.holds)), 0xFFFF_5A4D),
    }
    if kind.work == Work::Star {
        if k.num("burn") > 0 { v.bar("star.burn", k.num("burn"), k.num("burn_most"), format!("{} s", k.num("burn") / 20), kind.color); }
        v.text("star.makes", &format!("{} FE/t", number(makes(k.num("cards")))));
    }
    if kind.work == Work::Quarry {
        v.head("quarry.ore");
        let done = done(host);
        for (i, (phase, id, cost)) in ORES.iter().enumerate() {
            if !known(&*host, id) { continue; }
            let open = done >= *phase;
            let p = if open { slot(&Thing::new(*id, 1), "").act(act::ORE, i as i64).tip(format!("quarry.cost|{}", number(*cost))) } else { slot(&Thing::default(), id).tip(format!("quarry.phase|{phase}")) };
            v.add(p.on(k.num("ore") == i as i64));
        }
    }
    if matches!(kind.work, Work::Forge | Work::Star) {
        v.head(if kind.work == Work::Forge { "forge.in" } else { "star.fuel" });
        for i in IN { v.add(slot(k.slot(i), "").act(act::TAKE, i as i64)); }
    }
    if kind.work != Work::Star && (kind.work != Work::Bloom || k.num("harvest") > 0) {
        v.head("out");
        for i in OUT { v.add(slot(k.slot(i), "").act(act::TAKE, i as i64)); }
    }
    v.head("cards");
    for (n, (key, id, most)) in cards(kind.work).iter().enumerate() {
        for c in 0..*most {
            let on = c < k.num(key);
            v.add(slot(&if on { Thing::new(*id, 1) } else { Thing::default() }, id).act(act::CARD, n as i64 * 2 + i64::from(on)).on(on).color(crate::kit::GOLD).tip(if on { "card.out".to_owned() } else { format!("card.in|{id}") }).tip(format!("card.{key}.{}", kind.id)));
        }
    }
    v.next();
    v.add(button(if k.num("off") > 0 { "off" } else { "on" }, act::POWER, 0).on(k.num("off") == 0));
    if kind.work == Work::Forge { v.add(button("auto", act::AUTO, 0).on(k.num("auto") > 0).tip("auto.text")); }
    if kind.work != Work::Star && (kind.work != Work::Bloom || k.num("harvest") > 0) { let near = vault(host, level, pos).is_some(); v.text(if near { "vault.near" } else { "vault.none" }, ""); }
    v.bag = matches!(kind.work, Work::Forge | Work::Star);
    Some(v)
}

pub fn obey(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef, ask: Ask) {
    let Some(kind) = kind_of(block) else { return };
    match ask.act {
        act::BUILD => build(host, level, pos, player),
        act::POWER => change(host, pos, |k| { let v = 1 - k.num("off"); k.set("off", v); }),
        act::AUTO if kind.work == Work::Forge => change(host, pos, |k| { let v = 1 - k.num("auto"); k.set("auto", v); }),
        act::ORE if kind.work == Work::Quarry => {
            let Some((phase, id, _)) = ORES.get(ask.arg.max(0) as usize) else { return };
            if done(host) < *phase { return; }
            change(host, pos, |k| { k.set("ore", ask.arg); k.say("shows", *id); });
            tell_all(host, pos, kind);
        }
        act::TAKE => {
            let i = ask.arg.max(0) as usize;
            if !(IN.contains(&i) || OUT.contains(&i)) { return; }
            let most = if ask.more { 2304 } else { 64 };
            let t = change(host, pos, |k| k.take(i, most));
            if !t.empty() { give(host, player, &t); }
        }
        act::CARD => {
            let Some((key, id, most)) = cards(kind.work).get((ask.arg.max(0) / 2) as usize) else { return };
            let have = kept(host, pos).num(key);
            if ask.arg % 2 == 0 { if have < *most && pay(host, player, id, 1) { change(host, pos, |k| { k.add(key, 1); }); ring(host, level, pos, "minecraft:block.amethyst_block.chime", 1.0, 1.4); } }
            else if have > 0 { change(host, pos, |k| { k.add(key, -1); }); give(host, player, &Thing::new(*id, 1)); }
        }
        BAG => {
            let Some((at, stack)) = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(s, _)| i64::from(*s) == ask.arg) else { return };
            let t = Thing::of(&*host, &stack);
            if kind.work == Work::Star && burns(&t.id) < 1 { return; }
            let left = change(host, pos, |k| k.put(IN, &t, EACH));
            if left < t.n { let rest = if left > 0 { t.stack(&*host, left) } else { None }; let _ = player.set_inventory_slot(host, at, rest); }
        }
        _ => {}
    }
}
/// Puts the missing parts there out of the player's inventory.
fn build(host: &mut dyn ServerHost, level: LevelRef, core: Pos, player: PlayerRef) {
    let mut placed = 0;
    for (at, id) in missing(host, level, core) {
        let there = plus(core, at);
        // Only where nothing stands: other blocks are the player's to move.
        if id.is_empty() || !block_at(host, level, there).ends_with("air") { continue; }
        if !pay(host, player, id, 1) { continue; }
        let Some(block) = host.block_key(id) else { continue };
        let Ok(state) = BlockState::of(&host.block_states(), block, &[]) else { continue };
        if level.set_block(host, there, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS) == Ok(true) { placed += 1; } else { give(host, player, &Thing::new(id, 1)); }
    }
    if placed > 0 { ring(host, level, core, "minecraft:block.copper.place", 1.0, 1.2); hint(host, player, "built"); } else { hint(host, player, "none"); }
}
