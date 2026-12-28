//! The screens of the hives, the bench, the press and the album.
use crate::base::*;
use crate::bees::*;
use crate::hive::*;
use crate::screen::*;
use mod_api::*;
use std::sync::Arc;

pub mod act {
    pub const TAKE: u8 = 1;
    pub const CARD: u8 = 2;
    pub const POWER: u8 = 3;
    pub const AUTO: u8 = 4;
    pub const PAGE: u8 = 5;
}
const GOLDEN: u32 = 0xFFF2_A93B;

/// The bees a player has had, for the album and the bench. Kept through death.
static FOUND: AttachmentType<Arc<Kept>> = AttachmentType {
    namespace: crate::ID,
    name: "found",
    default: Arc::default,
    codec: Some(AttachmentCodec { encode: |k| Ok(k.save()), decode: |c| Ok(Arc::new(Kept::load(c))) }),
    copy_on_death: true,
    sync: false,
};
pub fn found(host: &mut dyn ServerHost, player: u128) -> Arc<Kept> { FOUND.get_existing(host, Holder::Player(player)).ok().flatten().unwrap_or_default() }
/// Writes down every bee a player carries.
pub fn notice(host: &mut dyn ServerHost, player: PlayerRef) {
    let mine: Vec<String> = player.inventory_slots(host).unwrap_or_default().iter().map(|(_, s)| s.item().id(&*host).to_string()).filter(|i| bee_of(i).is_some()).collect();
    if mine.is_empty() { return; }
    let old = found(host, player.uuid());
    let mut k = (*old).clone();
    for i in mine { if let Some(b) = bee_of(&i) { k.set(BEES[b].id, 1); } }
    if k != *old { let _ = FOUND.set(host, Holder::Player(player.uuid()), Arc::new(k)); }
}
fn bee_item(b: usize) -> Thing { Thing::new(format!("metabees:{}_bee", BEES[b].id), 1) }
fn about(p: Part, b: usize) -> Part {
    let p = p.tip(if BEES[b].makes == "any" { "album.any".to_owned() } else { format!("bee.likes|{}", BEES[b].nectar[0]) });
    p.tip(format!("bee.brings|{}", combs_per_trip(b))).tip(if BEES[b].group == 0 { "bee.rests" } else { "bee.never" })
}
fn vault_line(v: &mut View, near: bool, yes: &str) { v.text(if near { yes } else { "vault.none" }, ""); }

pub fn tell(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef) -> Option<View> {
    if pos == HAND { return Some(album(host, player)); }
    let mut v = View::new(block, GOLDEN);
    v.bag = true;
    let k = kept(host, pos);
    let what = k.num("said");
    match kind_of(block)? {
        Kind::Nest(_) => return None,
        Kind::Hive { bees, nectar, meta } => {
            let word = match what { said::WORKS => "works", said::NECTAR => "nectar", said::FULL => "full", said::NIGHT => "night", _ => "empty" };
            v.status(match what { said::WORKS => GOOD, said::FULL => BAD, _ => WAITS }, &format!("said.{word}.apiary"), "");
            v.head("bees");
            for i in 0..bees {
                let s = k.slot(i);
                let mut p = slot(s, "metabees:bee_jar").act(act::TAKE, i as i64).color(GOLDEN);
                if let Some(b) = bee_of(&s.id) {
                    let at = goal(&k, b, nectar);
                    p = about(p, b);
                    if let Some(at) = at { let need = trip(b, &k.slot(at).id) * 20; p.n = k.num(&format!("p{i}")); p.most = need; p = p.tip(format!("bee.trip|{}", need / 20)); } else { p = p.tip("bee.missing"); }
                    p = p.on(at.is_some()).tip("bee.out");
                } else { p = p.tip("bee.slot"); }
                v.add(p);
            }
            v.head("nectar");
            for i in NECTAR..NECTAR + nectar {
                let s = k.slot(i);
                let p = slot(s, "minecraft:diamond").act(act::TAKE, i as i64);
                v.add(if s.empty() { p.tip("nectar.slot").tip("nectar.keeps") } else { p.tip("nectar.keeps").tip("bee.out") });
            }
            if k.num("near") > 0 { v.text("near", ""); }
            v.head("combs");
            for i in COMBS { let s = k.slot(i); let mut p = slot(s, "").act(act::TAKE, i as i64); if let Some(m) = made(s) { p = p.tip(format!("comb.of|{}", m.id)); } v.add(p); }
            if meta {
                v.head("cards");
                for c in 0..CARDS { let on = c < k.num("cards"); v.add(slot(&if on { Thing::new(SPEED, 1) } else { Thing::default() }, SPEED).act(act::CARD, i64::from(on)).on(on).color(crate::kit::GOLD).tip(if on { "card.out".to_owned() } else { format!("card.in|{SPEED}") }).tip("card.cards")); }
                v.next();
                let near = vault(host, level, pos).is_some();
                vault_line(&mut v, near, "vault.near");
            }
        }
        Kind::Bench => {
            let (a, b) = (k.slot(0).id.clone(), k.slot(1).id.clone());
            let m = matching(&a, &b);
            let word = match what { said::WORKS => "works", said::NONE => "none", said::HONEY => "honey", said::FULL => "full", said::EARLY => "early", _ => "idle" };
            let more = m.as_ref().map_or(String::new(), |m| match crate::hive::waits_for(host, m.child) { Some(p) if what == said::EARLY => p.to_owned(), _ => m.drops.to_string() });
            v.status(match what { said::WORKS => GOOD, said::EMPTY | said::EARLY => WAITS, _ => BAD }, &format!("said.{word}.honey_bench"), &more);
            v.head("parents");
            for i in 0..2 { let s = k.slot(i); let mut p = slot(s, "metabees:bee_jar").act(act::TAKE, i as i64).color(GOLDEN).on(!s.empty()).tip(if s.empty() { if i == 0 { "bee.slot" } else { "bench.second" } } else { "bee.out" }); if let Some(b) = bee_of(&s.id) { p = about(p, b); } v.add(p); }
            v.add(slot(k.slot(HONEY), DROP).act(act::TAKE, HONEY as i64));
            v.add(slot(k.slot(YOUNG), "metabees:prism_bee").act(act::TAKE, YOUNG as i64).color(crate::kit::GREEN).on(!k.slot(YOUNG).empty()).tip("young"));
            if let Some(m) = &m {
                let percent = (m.percent + 10 * k.num("tries")).min(100);
                v.bar("chance", k.num("time"), m.secs * 20, format!("{percent}%"), 0xFFF0_6CA8);
            } else { v.text("bench.help", ""); }
            v.head("bench.seen");
            let known = found(host, player.uuid());
            let has = |id: &str| known.num(id) > 0;
            for (a, b, c, percent) in PAIRS {
                let (Some(x), Some(y), Some(z)) = (crate::model::index(a), crate::model::index(b), crate::model::index(c)) else { continue };
                let (p, q) = (format!("metabees:{a}_bee"), format!("metabees:{b}_bee"));
                if has(c) { v.add(slot(&bee_item(z), "").tip(format!("album.bred|{p}+{q}")).tip(format!("pair.chance|{percent}"))); }
                else if has(a) || has(b) { let hint = if has(a) && has(b) { format!("album.bred|{p}+{q}") } else { format!("bench.half|{}", if has(a) { p } else { q }) }; v.add(slot(&Thing::default(), &bee_item(z).id).tip("bench.unknown").tip(hint)); }
                let _ = (x, y);
            }
        }
        Kind::Press => {
            let word = match what { said::WORKS => "works", said::FULL => "full", _ => "idle" };
            v.status(match what { said::WORKS => GOOD, said::FULL => BAD, _ => WAITS }, &format!("said.{word}.comb_press"), "");
            v.head("in");
            for i in IN { let s = k.slot(i); let mut p = slot(s, "").act(act::TAKE, i as i64); if let Some(m) = made(s) { p = p.tip(format!("comb.of|{}", m.id)); } v.add(p); }
            v.head("out");
            for i in OUT { v.add(slot(k.slot(i), "").act(act::TAKE, i as i64)); }
            v.next();
            v.add(button("auto", act::AUTO, 0).on(k.num("auto") > 0).tip("auto.text"));
            let near = vault(host, level, pos).is_some();
            vault_line(&mut v, near, "press.vault");
        }
    }
    Some(v)
}
fn album(host: &mut dyn ServerHost, player: PlayerRef) -> View {
    let known = found(host, player.uuid());
    let mut v = View::new("metabees:bee_album", GOLDEN);
    v.wide = 294;
    v.bar("album.found", known.nums.len() as i64, BEES.len() as i64, format!("{} / {}", known.nums.len(), BEES.len()), GOLDEN);
    for (group, head) in [(0, "album.basic"), (1, "album.meta"), (2, "album.legend")] {
        v.head(head);
        for (b, look) in BEES.iter().enumerate().filter(|(_, l)| l.group == group) {
            let has = known.num(look.id) > 0;
            let mut p = if has { about(slot(&bee_item(b), ""), b) } else { slot(&Thing::default(), &bee_item(b).id).tip(format!("album.name|{}", bee_item(b).id)).tip("album.not") };
            if look.group < 2 { p = p.tip(format!("album.lives|{}", look.lives)); }
            if let Some(q) = PAIRS.iter().find(|q| q.2 == look.id) { p = p.tip(format!("album.bred|metabees:{}_bee+metabees:{}_bee", q.0, q.1)); }
            if let Some(t) = TEACH.iter().find(|t| t.0 == look.id) { p = p.tip(format!("album.taught|{}", t.1)); }
            v.add(p.on(has).color(0xFF00_0000 | look.body));
        }
    }
    v
}

pub fn obey(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, block: &str, player: PlayerRef, ask: Ask) {
    let Some(kind) = kind_of(block) else { return };
    let i = ask.arg.max(0) as usize;
    match ask.act {
        act::TAKE => {
            if i >= 18 { return; }
            let t = change(host, pos, |k| { k.set(&format!("p{i}"), 0); k.take(i, if ask.more { 2304 } else { 64 }) });
            if !t.empty() { give(host, player, &t); }
        }
        act::AUTO if kind == Kind::Press => change(host, pos, |k| { let v = 1 - k.num("auto"); k.set("auto", v); }),
        act::CARD if matches!(kind, Kind::Hive { meta: true, .. }) => {
            let have = kept(host, pos).num("cards");
            if ask.arg == 0 { if have < CARDS && pay(host, player, SPEED, 1) { change(host, pos, |k| { k.add("cards", 1); }); ring(host, level, pos, "minecraft:block.amethyst_block.chime", 1.0, 1.4); } }
            else if have > 0 { change(host, pos, |k| { k.add("cards", -1); }); give(host, player, &Thing::new(SPEED, 1)); }
        }
        BAG => {
            let Some((at, stack)) = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(s, _)| i64::from(*s) == ask.arg) else { return };
            let t = Thing::of(&*host, &stack);
            let one = Thing { n: 1, ..t.clone() };
            let left = match kind {
                Kind::Hive { meta: true, .. } if t.id == SPEED => { obey(host, level, pos, block, player, Ask { act: act::CARD, arg: 0, more: false }); return; }
                Kind::Hive { bees, .. } if bee_of(&t.id).is_some() => t.n - 1 + change(host, pos, |k| k.put(0..bees, &one, 1)),
                Kind::Hive { nectar, .. } if expert(&t.id).is_some() => t.n - 1 + change(host, pos, |k| k.put(NECTAR..NECTAR + nectar, &one, 1)),
                Kind::Bench if t.id == DROP => change(host, pos, |k| k.put(HONEY..HONEY + 1, &t, 64)),
                Kind::Bench if bee_of(&t.id).is_some() || TEACH.iter().any(|x| x.1 == t.id) => t.n - 1 + change(host, pos, |k| k.put(0..2, &one, 1)),
                Kind::Press if comb_of(&t.id).is_some() => change(host, pos, |k| k.put(IN, &t, 64)),
                _ => return,
            };
            if left < t.n {
                let rest = if left > 0 { t.stack(&*host, left) } else { None };
                let _ = player.set_inventory_slot(host, at, rest);
                if bee_of(&t.id).is_some() { ring(host, level, pos, "minecraft:block.beehive.enter", 0.8, 1.0); }
            }
        }
        _ => {}
    }
}
