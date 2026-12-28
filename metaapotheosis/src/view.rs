//! The five screens.
use crate::base::*;
use crate::gear::*;
use crate::kit::GOLD;
use crate::screen::*;
use crate::work::*;
use mod_api::*;

pub mod act {
    pub const TAKE: u8 = 1;
    pub const CARD: u8 = 2;
    pub const SORT: u8 = 3;
    pub const ONLY: u8 = 4;
    pub const PAGE: u8 = 5;
    pub const STORE: u8 = 6;
    pub const WANT: u8 = 7;
    pub const AFFIX: u8 = 8;
    pub const RUN: u8 = 9;
    pub const AUTO: u8 = 10;
    pub const CALL: u8 = 11;
}
const VIOLET: u32 = 0xFFA8_62F6;
const PAGE: usize = 52;

fn thing(t: &Thing, i: usize) -> Part {
    let mut p = slot(t, "").act(act::TAKE, i as i64);
    if relic(t) { p = p.on(true).color(COLOR[rank(t)]); }
    for l in lines(t) { p = p.tip(l); }
    p
}
fn group(t: &Thing) -> i64 { match gear(t) { Some(g) => match g.kind.as_str() { "weapon" | "ranged" => 1, "armor" | "shield" => 2, _ => 3 }, None => 4 } }
/// Which slots a Relic Vault shows, in order.
fn order(k: &Kept) -> Vec<usize> {
    let mut all: Vec<usize> = (0..k.slots.len().min(ROOM)).filter(|i| !k.slot(*i).empty() && (k.num("only") == 0 || group(k.slot(*i)) == k.num("only"))).collect();
    let g = |i: &usize| gear(k.slot(*i));
    let best = |i: &usize| -(rank(k.slot(*i)) as i64);
    match k.num("sort") {
        1 => all.sort_by_key(|i| (group(k.slot(*i)), k.slot(*i).id.clone(), best(i))),
        2 => all.sort_by_key(|i| (-g(i).map_or(-1, |g| g.affixes.len() as i64), best(i), k.slot(*i).id.clone())),
        3 => all.sort_by_key(|i| (-g(i).map_or(-1, |g| g.sockets), best(i), k.slot(*i).id.clone())),
        _ => all.sort_by_key(|i| (best(i), group(k.slot(*i)), k.slot(*i).id.clone())),
    }
    all
}
fn cards(v: &mut View, k: &Kept) {
    for i in 0..CARDS { let on = i < k.num("cards"); v.add(slot(&if on { Thing::new(SPEED, 1) } else { Thing::default() }, SPEED).act(act::CARD, i64::from(on)).on(on).color(GOLD).tip(if on { "card.out".to_owned() } else { format!("card.in|{SPEED}") }).tip("card.cards")); }
}
fn stock(v: &mut View, k: &Kept, ghosts: &[&str]) {
    v.head("stock");
    for i in STOCK { let ghost = ghosts.get(i - STOCK.start).copied().unwrap_or(""); let p = slot(k.slot(i), ghost).act(act::TAKE, i as i64); v.add(if k.slot(i).empty() && !ghost.is_empty() { p.tip(format!("stock.in|{ghost}")) } else { p }); }
}
fn rarities(v: &mut View, now: usize) { for r in 0..5 { v.add(button(&format!("rarity.{r}"), act::WANT, r as i64).on(r == now).color(COLOR[r])); } }

pub fn tell(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef) -> Option<View> {
    let kind = kind_at(block)?;
    let short = block.trim_start_matches("metaapotheosis:");
    let mut v = View::new(block, VIOLET);
    v.bag = true;
    v.wide = 300;
    if !known(&*host, DUST) { v.status(BAD, "missing", ""); return Some(v); }
    let k = kept(host, pos);
    let what = k.num("said");
    let word = |w: i64| match w { said::WORKS => "works", said::FULL => "full", said::NEEDS => "needs", said::KEEPS => "keeps", said::DONE => "done", said::ALIVE => "alive", said::WAIT => "wait", said::ROOM => "room", said::READY => "ready", _ => "empty" };
    let mood = match what { said::WORKS | said::DONE => GOOD, said::FULL | said::NEEDS | said::KEEPS | said::ROOM => BAD, _ => WAITS };
    match kind {
        Kind::Relics => {
            let all = order(&k);
            let n = k.slots.iter().filter(|s| !s.empty()).count();
            v.status(if n < ROOM { GOOD } else { BAD }, if n < ROOM { "said.works.relic_vault" } else { "said.full.relic_vault" }, &format!("{n}/{ROOM}"));
            for i in 0..4 { v.add(button(&format!("sort.{i}"), act::SORT, i).on(k.num("sort") == i)); }
            v.next();
            for i in 0..5 { v.add(button(&format!("only.{i}"), act::ONLY, i).on(k.num("only") == i)); }
            v.next();
            let pages = all.len().div_ceil(PAGE).max(1);
            let page = (k.num("page").max(0) as usize).min(pages - 1);
            for i in all.iter().skip(page * PAGE).take(PAGE) { v.add(thing(k.slot(*i), *i)); }
            for _ in all.len().saturating_sub(page * PAGE).min(PAGE)..PAGE { v.add(slot(&Thing::default(), "")); }
            v.next();
            v.add(button("store", act::STORE, 0).tip("store.text"));
            if pages > 1 { for p in 0..pages.min(7) { v.add(button(&format!("{}", p + 1), act::PAGE, p as i64).on(p == page)); } }
        }
        Kind::Salvager => {
            v.status(mood, &format!("said.{}.{short}", word(what)), "");
            v.head("upto");
            rarities(&mut v, k.num("upto") as usize);
            v.head("in");
            for i in IN { v.add(thing(k.slot(i), i)); }
            v.head("out");
            for i in OUT { v.add(thing(k.slot(i), i)); }
            v.next();
            v.add(button("auto", act::AUTO, 0).on(k.num("auto") > 0).tip("auto.salvager"));
            cards(&mut v, &k);
        }
        Kind::Reforger => {
            let t = k.slot(0).clone();
            let r = (k.num("want") as usize).min(4);
            v.status(mood, &format!("said.{}.{short}", word(what)), &k.num("tries").to_string());
            v.head("piece");
            v.add(thing(&t, 0).tip(if t.empty() { "put" } else { "take" }));
            for (id, n) in reforge_cost(r) { let have = has(host, level, pos, id); v.add(slot(&Thing::new(id, n), "").on(have >= n).color(if have >= n { crate::kit::GREEN } else { crate::kit::RED }).tip("cost").tip(format!("{have}/{n}"))); }
            v.add(button(if k.num("run") > 0 { "stop" } else { "start" }, act::RUN, 0).on(k.num("run") > 0).color(GOLD));
            for l in lines(&t) { let (a, b) = l.split_once('|').unwrap_or((&l, "")); v.text(a, b); }
            v.head("want");
            rarities(&mut v, r);
            if let Some(kind) = kind_of(&t.id) {
                v.head("affix");
                v.add(button("affix.any", act::AFFIX, -1).on(k.word("affix").is_empty()));
                for (i, a) in pool(kind).iter().enumerate() { v.add(button(&format!("affix.{a}"), act::AFFIX, i as i64).on(k.word("affix") == *a)); }
            }
            stock(&mut v, &k, &[MATERIAL[r], DUST]);
            cards(&mut v, &k);
        }
        Kind::Loom => {
            v.status(mood, &format!("said.{}.{short}", word(what)), "");
            v.head("loom.upto");
            for r in 1..5 { v.add(button(&format!("rarity.{r}"), act::WANT, r as i64).on(r as i64 == if k.num("upto") > 0 { k.num("upto") } else { 4 }).color(COLOR[r])); }
            v.head("in");
            for i in IN { v.add(thing(k.slot(i), i)); }
            v.head("out");
            for i in OUT { v.add(thing(k.slot(i), i)); }
            v.next();
            let r = (k.num("lacks") - 1).clamp(0, 3) as usize;
            if what == said::NEEDS { v.head("cost"); for (id, n) in loom_cost(r) { let have = has(host, level, pos, id); v.add(slot(&Thing::new(id, n), "").on(true).color(if have >= n { crate::kit::GREEN } else { crate::kit::RED }).tip(format!("{have}/{n}"))); } }
            stock(&mut v, &k, &[DUST, MATERIAL[1], MATERIAL[2], MATERIAL[3], MATERIAL[4]]);
            v.next();
            v.add(button("auto", act::AUTO, 0).on(k.num("auto") > 0).tip("auto.loom"));
            cards(&mut v, &k);
        }
        Kind::Altar => {
            let r = (k.num("want") as usize).min(4);
            v.status(if what == said::READY { GOOD } else { mood }, &format!("said.{}.{short}", word(what)), &match what { said::NEEDS => CALL[r], _ => k.num("rest") / 2 }.to_string());
            v.head("want");
            rarities(&mut v, r);
            v.head("reward");
            v.add(slot(&Thing::new(MATERIAL[r], 2), "").on(true).color(COLOR[r]).tip("reward.text"));
            v.add(slot(&Thing::new("apotheosis:gem_combatant", 1), "").on(true).color(COLOR[r]).tip(format!("rarity.{r}")).tip("reward.text"));
            let have = has(host, level, pos, DUST);
            v.bar("dust", have.min(CALL[r]), CALL[r], format!("{have} / {}", CALL[r]), COLOR[r]);
            for i in STOCK { v.add(slot(k.slot(i), DUST).act(act::TAKE, i as i64)); }
            v.next();
            v.add(button("call", act::CALL, 0).on(what == said::READY).color(GOLD));
        }
    }
    if kind != Kind::Relics { v.next(); let near = vault(host, level, pos).is_some() || relics(host, level, pos).is_some(); v.text(if near { "vault.near" } else { "vault.none" }, ""); }
    let _ = player;
    Some(v)
}

pub fn obey(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef, ask: Ask) {
    let Some(kind) = kind_at(block) else { return };
    let n = ask.arg;
    let i = n.max(0) as usize;
    let set = |host: &mut dyn ServerHost, key: &str, v: i64| change(host, pos, |k| k.set(key, v));
    match (ask.act, kind) {
        (act::TAKE, _) => {
            if i >= if kind == Kind::Relics { ROOM } else { STOCK.end } { return; }
            let t = change(host, pos, |k| { if kind == Kind::Reforger && i == 0 { k.set("run", 0); k.set("done", 0); k.set("tries", 0); } k.take(i, if ask.more { 2304 } else { 64 }) });
            if !t.empty() { give(host, player, &t); }
        }
        (act::SORT, Kind::Relics) if i < 4 => set(host, "sort", n),
        (act::ONLY, Kind::Relics) if i < 5 => change(host, pos, |k| { k.set("only", n); k.set("page", 0); }),
        (act::PAGE, Kind::Relics) => set(host, "page", n.clamp(0, 99)),
        (act::STORE, Kind::Relics) => {
            let mut any = false;
            for (at, stack) in player.inventory_slots(host).unwrap_or_default() {
                if !(9..36).contains(&at) { continue; }
                let t = Thing::of(&*host, &stack);
                if !relic(&t) || !kept(host, pos).room(0..ROOM, &t, 64) { continue; }
                if player.set_inventory_slot(host, at, None).is_ok() { change(host, pos, |k| { k.put(0..ROOM, &t, 64); }); any = true; }
            }
            if any { ring(host, level, pos, "minecraft:block.chiseled_bookshelf.insert.enchanted", 0.9, 0.9); }
        }
        (act::WANT, Kind::Salvager) if i < 5 => set(host, "upto", n),
        (act::WANT, Kind::Loom) if (1..5).contains(&n) => set(host, "upto", n),
        (act::WANT, Kind::Reforger | Kind::Altar) if i < 5 => change(host, pos, |k| { k.set("want", n); k.set("done", 0); k.set("run", 0); }),
        (act::AFFIX, Kind::Reforger) => change(host, pos, |k| { let a = if n < 0 { "" } else { kind_of(&k.slot(0).id).and_then(|kind| pool(kind).get(i)).copied().unwrap_or("") }; k.say("affix", a); k.set("done", 0); }),
        (act::RUN, Kind::Reforger) => change(host, pos, |k| { let on = 1 - k.num("run"); k.set("run", on); if on > 0 { k.set("tries", 0); k.set("done", 0); } }),
        (act::AUTO, Kind::Salvager | Kind::Loom) => change(host, pos, |k| { let on = 1 - k.num("auto"); k.set("auto", on); }),
        (act::CALL, Kind::Altar) => { if level.difficulty(&*host) == Some("peaceful") { hint(host, player, "peaceful"); } else { call(host, level, pos); } }
        (act::CARD, Kind::Salvager | Kind::Reforger | Kind::Loom) => {
            let have = kept(host, pos).num("cards");
            if n == 0 { if have < CARDS && pay(host, player, SPEED, 1) { change(host, pos, |k| { k.add("cards", 1); }); ring(host, level, pos, "minecraft:block.amethyst_block.chime", 1.0, 1.4); } }
            else if have > 0 { change(host, pos, |k| { k.add("cards", -1); }); give(host, player, &Thing::new(SPEED, 1)); }
        }
        (BAG, _) => {
            let Some((at, stack)) = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(s, _)| i64::from(*s) == n) else { return };
            let t = Thing::of(&*host, &stack);
            if t.id == SPEED && matches!(kind, Kind::Salvager | Kind::Reforger | Kind::Loom) { obey(host, level, pos, block, player, Ask { act: act::CARD, arg: 0, more: false }); return; }
            if t.id == CREATIVE && kind == Kind::Reforger {
                match change(host, pos, |k| crown(k.slot_mut(0))) { Ok(()) => ring(host, level, pos, "minecraft:block.beacon.power_select", 1.0, 1.4), Err(why) => hint(host, player, why) }
                return;
            }
            let goods = t.id == DUST || MATERIAL.contains(&t.id.as_str());
            let one = Thing { n: 1, ..t.clone() };
            let left = match kind {
                Kind::Relics if relic(&t) => change(host, pos, |k| k.put(0..ROOM, &t, 64)),
                Kind::Salvager if relic(&t) => change(host, pos, |k| k.put(IN, &t, 64)),
                Kind::Loom if gem(&t).is_some() => change(host, pos, |k| k.put(IN, &t, 64)),
                Kind::Reforger if kind_of(&t.id).is_some() => t.n - 1 + change(host, pos, |k| { let left = k.put(0..1, &one, 1); if left == 0 { k.set("done", 0); k.set("tries", 0); } left }),
                Kind::Reforger | Kind::Loom if goods => change(host, pos, |k| k.put(STOCK, &t, 64)),
                Kind::Altar if t.id == DUST => change(host, pos, |k| k.put(STOCK, &t, 64)),
                _ => return,
            };
            if left < t.n { let rest = if left > 0 { t.stack(&*host, left) } else { None }; let _ = player.set_inventory_slot(host, at, rest); }
        }
        _ => {}
    }
}
