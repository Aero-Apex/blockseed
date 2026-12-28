//! What happens in hives, nests, on the Honey Bench and in the Comb Press.
use crate::base::*;
use crate::bees::*;
use crate::model::index;
use mod_api::*;

pub const DROP: &str = "metabees:honey_drop";
pub const JAR: &str = "metabees:bee_jar";
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind { Nest(usize), Hive { bees: usize, nectar: usize, meta: bool }, Bench, Press }
pub fn kind_of(block: &str) -> Option<Kind> {
    let id = block.strip_prefix("metabees:")?;
    Some(match id {
        "apiary" => Kind::Hive { bees: 3, nectar: 1, meta: false },
        "meta_apiary" => Kind::Hive { bees: 6, nectar: 3, meta: true },
        "honey_bench" => Kind::Bench,
        "comb_press" => Kind::Press,
        _ => Kind::Nest(index(id.strip_suffix("_nest")?)?),
    })
}
pub fn bee_of(item: &str) -> Option<usize> { index(item.strip_prefix("metabees:")?.strip_suffix("_bee")?) }
pub fn comb_of(item: &str) -> Option<usize> { index(item.strip_prefix("metabees:")?.strip_suffix("_comb")?) }
/// Who collects an item, the Prism Bee left out.
pub fn expert(item: &str) -> Option<usize> { BEES.iter().position(|b| b.nectar.contains(&item)) }
pub fn likes(bee: usize, item: &str) -> bool { if BEES[bee].makes == "any" { expert(item).is_some() } else { BEES[bee].nectar.contains(&item) } }
/// How long one trip takes, in seconds.
pub fn trip(bee: usize, item: &str) -> i64 { if BEES[bee].makes == "any" { expert(item).map_or(60, |e| BEES[e].secs) } else { BEES[bee].secs } }
pub fn combs_per_trip(bee: usize) -> i64 { [1, 2, 3][usize::from(BEES[bee].group.min(2))] }

/// The comb a bee brings home. Bees that know many things write into it what it holds.
pub fn comb(bee: usize, item: &str, n: i64) -> Thing {
    let mut t = Thing::new(format!("metabees:{}_comb", BEES[bee].id), n);
    let (what, many) = match BEES[bee].makes {
        "same" => (item, BEES[bee].n),
        "any" => { let Some(e) = expert(item) else { return Thing::default() }; (if BEES[e].makes == "same" { item } else { BEES[e].makes }, BEES[e].n) }
        _ => return t,
    };
    let data: Compound = [("metabees".into(), Tag::String(what.into())), ("many".into(), Tag::Int(many as i32))].into();
    t.data.insert(DATA.into(), Tag::Compound(data));
    t
}
/// What four combs become.
pub fn made(t: &Thing) -> Option<Thing> {
    let bee = comb_of(&t.id)?;
    if let Some(Tag::Compound(c)) = t.data.get(&DATA.into()) {
        let (Some(Tag::String(what)), Some(Tag::Int(many))) = (c.get(&"metabees".into()), c.get(&"many".into())) else { return None };
        return Some(Thing::new(what.to_string_lossy(), i64::from(*many)));
    }
    match BEES[bee].makes { "any" => None, "same" => Some(Thing::new(BEES[bee].nectar[0], BEES[bee].n)), what => Some(Thing::new(what, BEES[bee].n)) }
}

pub mod said {
    pub const WORKS: i64 = 1;
    pub const EMPTY: i64 = 2;
    pub const NECTAR: i64 = 3;
    pub const FULL: i64 = 4;
    pub const NIGHT: i64 = 5;
    pub const NONE: i64 = 6;
    pub const HONEY: i64 = 7;
    pub const OFF: i64 = 8;
 pub const EARLY: i64 = 9; }
pub const COMBS: std::ops::Range<usize> = 9..18;
pub const NECTAR: usize = 6;

pub fn resting(host: &dyn ServerHost, level: LevelRef) -> bool { level.is_raining(host) == Some(true) || (12_800..23_200).contains(&level.day_time(host).unwrap_or(0).rem_euclid(24_000)) }
/// The nectar slot a bee flies to.
pub fn goal(k: &Kept, bee: usize, nectar: usize) -> Option<usize> { (NECTAR..NECTAR + nectar).find(|i| !k.slot(*i).empty() && likes(bee, &k.slot(*i).id)) }

pub fn turn(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, kind: Kind) {
    match kind {
        Kind::Nest(bee) => nest(host, level, pos, bee),
        Kind::Hive { bees, nectar, meta } => hive(host, level, pos, bees, nectar, meta),
        Kind::Bench => bench(host, level, pos),
        Kind::Press => press(host, level, pos),
    }
}
fn nest(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, bee: usize) {
    if !due(pos, 20) { return; }
    let k = kept(host, pos);
    if k.num("made") == 0 { change(host, pos, |k| { k.set("made", 1); k.set("bees", 2 + below(2) as i64); }); }
    else if k.num("bees") < 3 { change(host, pos, |k| if k.add("wait", 1) >= 600 { k.set("wait", 0); k.add("bees", 1); }); }
    let n = kept(host, pos).num("bees");
    crate::wild::live(host, level, pos, bee, n);
}
fn hive(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, bees: usize, nectar: usize, meta: bool) {
    if !due(pos, 20) { return; }
    let old = kept(host, pos);
    let mut k = (*old).clone();
    let rest = resting(host, level);
    if due(pos, 100) { look_around(host, level, pos, &mut k, bees, nectar); }
    let pace = 20 * (2 + if meta { k.num("cards") } else { 0 }) / 2 * if k.num("near") > 0 { 2 } else { 1 };
    let (mut on, mut why, mut any) = (0i32, said::EMPTY, false);
    let rank = |w: i64| [0, 9, 1, 3, 4, 2, 0, 0, 0][w as usize];
    for i in 0..bees {
        let Some(bee) = bee_of(&k.slot(i).id) else { continue };
        any = true;
        let what = if BEES[bee].group == 0 && rest { said::NIGHT } else if let Some(at) = goal(&k, bee, nectar) {
            let item = k.slot(at).id.clone();
            let need = trip(bee, &item) * 20;
            let key = format!("p{i}");
            if k.num(&key) + pace >= need {
                let home = comb(bee, &item, combs_per_trip(bee));
                if k.room(COMBS, &home, 64) { k.put(COMBS, &home, 64); let left = k.num(&key) + pace - need; k.set(&key, left); said::WORKS } else { said::FULL }
            } else { k.add(&key, pace); said::WORKS }
        } else { said::NECTAR };
        if what == said::WORKS { on |= 1 << i; }
        if rank(what) > rank(why) { why = what; }
    }
    if !any { why = said::EMPTY; }
    k.set("said", why);
    if k != *old { keep(host, pos, k.clone()); }
    if meta { hand_on(host, level, pos, COMBS, 0); }
    let k = kept(host, pos);
    let full = COMBS.map(|i| k.slot(i)).filter(|s| !s.empty()).count();
    mark(host, level, pos, "honey", if full == 0 { "none" } else if full < 5 { "some" } else { "full" });
    if on != 0 && below(5) == 0 { ring(host, level, pos, "minecraft:block.beehive.work", 0.18 + 0.05 * on.count_ones() as f32, 0.95 + 0.1 * part() as f32); }
    if full > 0 && below(3) == 0 { let m = mid(pos); sparks(host, level, "minecraft:falling_honey", [m[0], m[1] - 0.2, m[2]], 0.33, 1); }
    let names: Vec<&str> = (0..bees).map(|i| bee_of(&k.slot(i).id).map_or("", |b| BEES[b].id)).collect();
    let items: Vec<&str> = (NECTAR..NECTAR + nectar).map(|i| k.slot(i).id.as_str()).filter(|i| !i.is_empty()).collect();
    let mut tag: Compound = [("bees".into(), Tag::String(names.join(",").as_str().into())), ("on".into(), Tag::Int(on)), ("items".into(), Tag::String(items.join(",").as_str().into()))].into();
    if k.num("near") > 0 { tag.insert("to".into(), Tag::Int(k.num("near") as i32)); }
    show(host, pos, tag);
}
/// Looks for a block of what the bees collect: they fly to it, and are twice as fast.
fn look_around(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, k: &mut Kept, bees: usize, nectar: usize) {
    let busy: Vec<usize> = (0..bees).filter_map(|i| bee_of(&k.slot(i).id)).filter(|b| goal(k, *b, nectar).is_some()).collect();
    let mut wants: Vec<&str> = busy.iter().flat_map(|b| BEES[*b].nectar.iter().copied()).collect();
    if busy.iter().any(|b| BEES[*b].makes == "any") { for i in NECTAR..NECTAR + nectar { if let Some(e) = expert(&k.slot(i).id) { wants.extend(BEES[e].nectar); } } }
    let good = |host: &dyn ServerHost, code: i64| { let at = place(pos, code as i32); wants.contains(&block_at(host, level, at).as_str()) };
    if k.num("near") > 0 && good(host, k.num("near")) { return; }
    k.set("near", 0);
    if wants.is_empty() { return; }
    let mut best: Option<(i32, i32)> = None;
    for y in -2..=3 { for x in -5i32..=5 { for z in -5i32..=5 {
        let far = x * x + y * y + z * z;
        if best.is_some_and(|(f, _)| f <= far) { continue; }
        let code = code([x, y, z]);
        if good(host, i64::from(code)) { best = Some((far, code)); }
    } } }
    if let Some((_, c)) = best { k.set("near", i64::from(c)); }
}
/// A place near a hive as one number, never 0.
pub fn code(d: Pos) -> i32 { (d[0] + 8) << 8 | (d[1] + 8) << 4 | (d[2] + 8) }
pub fn place(pos: Pos, c: i32) -> Pos { [pos[0] + (c >> 8 & 15) - 8, pos[1] + (c >> 4 & 15) - 8, pos[2] + (c & 15) - 8] }

// --- breeding ---
pub struct Match { pub child: usize, pub percent: i64, pub drops: i64, pub secs: i64, pub teaches: bool }
pub fn matching(a: &str, b: &str) -> Option<Match> {
    let (one, two) = (bee_of(a), bee_of(b));
    match (one, two) {
        (Some(x), Some(y)) if x == y => Some(Match { child: x, percent: 100, drops: 2 + 2 * i64::from(BEES[x].group), secs: 15 + 15 * i64::from(BEES[x].group), teaches: false }),
        (Some(x), Some(y)) => PAIRS.iter().find(|p| (p.0 == BEES[x].id && p.1 == BEES[y].id) || (p.1 == BEES[x].id && p.0 == BEES[y].id)).and_then(|p| Some(Match { child: index(p.2)?, percent: p.3, drops: 6, secs: 30, teaches: false })),
        (Some(x), None) | (None, Some(x)) if BEES[x].id == "meadow" => { let item = if one.is_some() { b } else { a }; TEACH.iter().find(|t| t.1 == item).and_then(|t| Some(Match { child: index(t.0)?, percent: 60, drops: 4, secs: 20, teaches: true })) }
        _ => None,
    }
}
/// The phases of the block, by name: a young bee waits until the block knows what it collects.
static PHASES: [&str; 18] = ["Meadow", "Grove", "Quarry", "Foundry", "Tides", "Dunes", "Frostline", "Lushlight", "Geode", "Ember", "Starfall", "Hush", "Hollow", "Chamber", "Starforge", "Abyss", "Prism", "Wildseed"];
/// The phase this bee still waits for; in worlds without the block there is none.
pub fn waits_for(host: &dyn ServerHost, bee: usize) -> Option<&'static str> {
    if host.scoreboard_score("#world", "bs") != Some(1) { return None; }
    let home = PHASES.iter().position(|p| *p == BEES[bee].lives).unwrap_or(16);
    (host.scoreboard_score("#phase", "bs").unwrap_or(0) < home as i32).then(|| PHASES[home])
}
/// Slots of the bench: two parents, their young, honey.
pub const YOUNG: usize = 2;
pub const HONEY: usize = 3;
fn bench(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    if !due(pos, 10) { return; }
    let old = kept(host, pos);
    let mut k = (*old).clone();
    let (a, b) = (k.slot(0).id.clone(), k.slot(1).id.clone());
    let word = if a.is_empty() || b.is_empty() { k.set("time", 0); said::EMPTY } else if let Some(m) = matching(&a, &b) {
        let young = Thing::new(format!("metabees:{}_bee", BEES[m.child].id), 1);
        if waits_for(host, m.child).is_some() { k.set("time", 0); said::EARLY } else if !k.room(YOUNG..YOUNG + 1, &young, 16) { said::FULL } else if k.slot(HONEY).n < m.drops { said::HONEY } else if k.add("time", 10) >= m.secs * 20 {
            k.set("time", 0);
            k.take(HONEY, m.drops);
            // Every failure makes the next try a little luckier.
            if (below(100) as i64) < m.percent + 10 * k.num("tries") {
                k.set("tries", 0);
                k.put(YOUNG..YOUNG + 1, &young, 16);
                if m.teaches { let i = usize::from(bee_of(&a).is_some()); k.take(i, 1); }
                let c = mid(pos);
                sparks(host, level, "minecraft:heart", [c[0], c[1] + 0.8, c[2]], 0.3, 6);
                ring(host, level, pos, "minecraft:entity.bee.pollinate", 1.0, 1.2);
                ring(host, level, pos, "minecraft:block.amethyst_block.chime", 0.8, 1.5);
            } else {
                k.add("tries", 1);
                let c = mid(pos);
                sparks(host, level, "minecraft:smoke", [c[0], c[1] + 0.8, c[2]], 0.2, 8);
                ring(host, level, pos, "minecraft:entity.bee.hurt", 0.4, 0.8);
            }
            said::WORKS
        } else { said::WORKS }
    } else { k.set("time", 0); said::NONE };
    k.set("said", word);
    if k != *old { keep(host, pos, k); }
    if word == said::WORKS && below(8) == 0 { let c = mid(pos); sparks(host, level, "minecraft:heart", [c[0], c[1] + 0.9, c[2]], 0.25, 1); }
    mark(host, level, pos, "working", if word == said::WORKS { "yes" } else { "no" });
    let name = |i: &str| bee_of(i).map_or("", |b| BEES[b].id);
    show(host, pos, [("bees".into(), Tag::String(format!("{},{}", name(&a), name(&b)).as_str().into())), ("on".into(), Tag::Int(i32::from(word == said::WORKS))), ("items".into(), Tag::String((if bee_of(&b).is_none() { b.as_str() } else { "" }).into()))].into());
}

// --- the press ---
pub const IN: std::ops::Range<usize> = 0..9;
pub const OUT: std::ops::Range<usize> = 9..18;
fn press(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    if !due(pos, 10) { return; }
    if kept(host, pos).num("auto") > 0 && due(pos, 20) { gather(host, level, pos); }
    let old = kept(host, pos);
    let mut k = (*old).clone();
    let mut word = said::EMPTY;
    for i in IN {
        let t = k.slot(i).clone();
        if t.n < 4 { continue; }
        let Some(out) = made(&t) else { continue };
        // Up to a stack at once, so that a full vault of combs is done in minutes.
        let times = (t.n / 4).min(4);
        let all = [Thing { n: out.n * times, ..out }, Thing::new(DROP, times)];
        let mut n = k.clone();
        if all.iter().any(|t| n.put(OUT, t, 256) > 0) { word = said::FULL; continue; }
        n.take(i, 4 * times);
        k = n;
        word = said::WORKS;
        break;
    }
    k.set("said", word);
    if k != *old { keep(host, pos, k); }
    hand_on(host, level, pos, OUT, 0);
    if word == said::WORKS && below(3) == 0 { ring(host, level, pos, "minecraft:block.honey_block.slide", 0.5, 0.8); }
    mark(host, level, pos, "working", if word == said::WORKS { "yes" } else { "no" });
}
fn gather(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let Some(at) = vault(host, level, pos) else { return };
    for t in list_same(host, level, at) {
        if comb_of(&t.id).is_none() || t.n < 4 { continue; }
        let k = kept(host, pos);
        let have: i64 = IN.map(|i| k.slot(i)).filter(|s| s.same(&t)).map(|s| s.n).sum();
        let want = (32 - have).min(t.n);
        let some = Thing { n: want, ..t.clone() };
        if want < 1 || !k.room(IN, &some, 64) { continue; }
        let came = fetch_same(host, level, at, &t, want);
        change(host, pos, |k| k.put(IN, &Thing { n: came, ..t }, 64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_bee_can_be_had() {
        // Wild ones have nests; the Prism Bee has parents that can be had.
        let mut have: Vec<usize> = (0..BEES.len()).filter(|b| BEES[*b].group < 2).collect();
        for (a, b, c, percent) in PAIRS {
            let m = matching(&format!("metabees:{a}_bee"), &format!("metabees:{b}_bee")).expect(c);
            let back = matching(&format!("metabees:{b}_bee"), &format!("metabees:{a}_bee")).expect(c);
            assert_eq!((BEES[m.child].id, m.percent, back.child), (c, percent, m.child));
            assert!(percent > 0 && percent <= 100);
            have.push(m.child);
        }
        for b in 0..BEES.len() { assert!(have.contains(&b), "{} can't be had", BEES[b].id); }
    }
    #[test]
    fn two_of_a_kind_have_the_same_young() {
        for b in &BEES { let id = format!("metabees:{}_bee", b.id); assert_eq!(BEES[matching(&id, &id).unwrap().child].id, b.id); }
        assert!(matching("metabees:sand_bee", "metabees:ender_bee").is_none());
        assert!(matching("minecraft:stone", "minecraft:stone").is_none());
    }
    #[test]
    fn every_home_is_a_phase() {
        for b in &BEES { assert!(b.lives == "Bred only" || PHASES.contains(&b.lives), "{} lives nowhere", b.id); }
    }
    #[test]
    fn places_near_a_hive_are_remembered() {
        let home = [100, 64, -30];
        for d in [[-8, -8, -8], [0, 0, 0], [7, 7, 7], [3, -2, 5]] { assert_eq!(place(home, code(d)), [home[0] + d[0], home[1] + d[1], home[2] + d[2]]); }
    }
}
