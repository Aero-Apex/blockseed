//! How Apotheosis writes gear and gems onto items. Anything written in another way is left alone.
use crate::base::*;
use mod_api::*;

pub const RARITY: [&str; 5] = ["common", "uncommon", "rare", "epic", "mythic"];
pub const COLOR: [u32; 5] = [0xFF9A_9AA6, 0xFF4A_DE5C, 0xFF6E_80FF, 0xFFD0_4CE0, 0xFFF0_842C];
pub const MATERIAL: [&str; 5] = ["apotheosis:mysterious_scrap_metal", "apotheosis:timeworn_fabric", "apotheosis:luminous_crystal_shard", "apotheosis:arcane_sands", "apotheosis:godforged_pearl"];
pub const DUST: &str = "apotheosis:gem_dust";
pub const GEMS: [&str; 7] = ["combatant", "guardian", "earth", "brawler", "tyrannical", "vampiric", "marksman"];
pub const CREATIVE: &str = "metaapotheosis:creative_gem";
const TIMES: [f64; 5] = [1.0, 1.4, 1.9, 2.6, 3.5];

#[derive(Clone, Debug, PartialEq)]
pub struct Gear { pub kind: String, pub rarity: usize, pub base: i64, pub sockets: i64, pub gems: Vec<(String, usize)>, pub affixes: Vec<(String, i64)>, pub title: String }
fn rarity(name: &str) -> Option<usize> { RARITY.iter().position(|r| *r == name) }
pub fn read(text: &str) -> Option<Gear> {
    let p: Vec<&str> = text.split('|').collect();
    if p.len() < 6 || !matches!(p[0], "v1" | "v2") || (p[0] == "v2" && p.len() < 8) { return None; }
    let list = |s: &str| -> Option<Vec<(String, String)>> { s.split(',').filter(|s| !s.is_empty()).map(|e| e.split_once(':').map(|(a, b)| (a.to_owned(), b.to_owned()))).collect() };
    let gems = list(p[5])?.into_iter().map(|(k, r)| Some((k, rarity(&r)?))).collect::<Option<Vec<_>>>()?;
    let affixes = if p[0] == "v2" { list(p[6])?.into_iter().map(|(k, v)| Some((k, v.parse().ok()?))).collect::<Option<Vec<_>>>()? } else { vec![] };
    Some(Gear { kind: p[1].into(), rarity: rarity(p[2])?, base: p[3].parse().ok()?, sockets: p[4].parse().ok()?, gems, affixes, title: if p[0] == "v2" { p[7].into() } else { String::new() } })
}
pub fn write(g: &Gear) -> String {
    let gems: Vec<String> = g.gems.iter().map(|(k, r)| format!("{k}:{}", RARITY[*r])).collect();
    let affixes: Vec<String> = g.affixes.iter().map(|(k, v)| format!("{k}:{v}")).collect();
    format!("v2|{}|{}|{}|{}|{}|{}|{}", g.kind, RARITY[g.rarity], g.base, g.sockets, gems.join(","), affixes.join(","), g.title.replace('|', " "))
}
fn data<'a>(t: &'a Thing, key: &str) -> Option<&'a Tag> { match t.data.get(&DATA.into()) { Some(Tag::Compound(c)) => c.get(&key.into()), _ => None } }
fn put(t: &mut Thing, key: &str, tag: Tag) {
    let mut c = match t.data.get(&DATA.into()) { Some(Tag::Compound(c)) => c.clone(), _ => Compound::new() };
    c.insert(key.into(), tag);
    t.data.insert(DATA.into(), Tag::Compound(c));
}
pub fn gear(t: &Thing) -> Option<Gear> { match data(t, "apotheosis") { Some(Tag::String(s)) => read(&s.to_string_lossy()), _ => None } }
pub fn set_gear(t: &mut Thing, g: &Gear) { put(t, "apotheosis", Tag::String(write(g).as_str().into())); }
/// The kind and rarity of a gem.
pub fn gem(t: &Thing) -> Option<(String, usize)> {
    let kind = t.id.strip_prefix("apotheosis:gem_")?;
    if !GEMS.contains(&kind) { return None; }
    Some((kind.into(), match data(t, "apotheosis_gem") { Some(Tag::String(s)) => rarity(&s.to_string_lossy())?, _ => 2 }))
}
pub fn new_gem(kind: &str, r: usize) -> Thing { let mut t = Thing::new(format!("apotheosis:gem_{kind}"), 1); put(&mut t, "apotheosis_gem", Tag::String(RARITY[r].into())); t }
pub fn relic(t: &Thing) -> bool { gear(t).is_some() || gem(t).is_some() }
pub fn rank(t: &Thing) -> usize { gear(t).map(|g| g.rarity).or(gem(t).map(|g| g.1)).unwrap_or(0) }

/// What kind of gear an item is, by its name, as Apotheosis judges it.
pub fn kind_of(id: &str) -> Option<&'static str> {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    let ends = |all: &[&str]| all.iter().any(|e| name.ends_with(e));
    if ends(&["_sword"]) || matches!(name, "trident" | "mace") { Some("weapon") }
    else if matches!(name, "bow" | "crossbow") { Some("ranged") }
    else if name == "shield" { Some("shield") }
    else if ends(&["_helmet", "_chestplate", "_leggings", "_boots"]) { Some("armor") }
    else if ends(&["_pickaxe", "_axe", "_shovel", "_hoe"]) { Some("tool") }
    // MetaGear's own things follow the same rules.
    else { match name { "metagear:meta_blade" => Some("weapon"), "metagear:meta_bow" => Some("ranged"), "metagear:meta_drill" | "metagear:meta_hammer" => Some("tool"), _ => None } }
}
/// The affixes a kind can have.
pub fn pool(kind: &str) -> &'static [&'static str] {
    match kind { "weapon" => &["crit_c", "crit_d", "lifesteal"], "ranged" => &["crit_c", "crit_d", "arrow"], "armor" | "shield" => &["dr", "def"], "tool" => &["mine", "crit_c"], _ => &[] }
}
const FIRST: [&str; 12] = ["Moonlit", "Stormborn", "Hollow", "Radiant", "Ashen", "Verdant", "Thorned", "Gleaming", "Restless", "Kingly", "Silent", "Burning"];
const LAST: [&str; 12] = ["of the First Light", "of Deep Stone", "of the Hunt", "of Nine Winds", "of the Long Night", "of Iron Will", "of Swift Rivers", "of the Last Ember", "of the High Road", "of Falling Stars", "of the Old Oak", "of Quiet Rage"];
/// Rolls new values, in the same ranges as Apotheosis' own tables. Gems stay where they are.
pub fn roll(kind: &str, r: usize, gems: Vec<(String, usize)>) -> Gear {
    let m = TIMES[r];
    let base = match kind { "weapon" => 2.0, "ranged" => 1.8, "shield" => 1.6, "tool" => 1.2, _ => 1.5 } * m * (0.85 + 0.35 * part());
    let mut affixes: Vec<(String, i64)> = vec![];
    let all = pool(kind);
    for _ in 0..[0, 1, 1, 2, 3][r] {
        let pick = all[below(all.len() as u64) as usize];
        if affixes.iter().any(|a| a.0 == pick) { continue; }
        let (one, most) = match pick { "crit_c" => (7.0, 50.0), "crit_d" => (12.0, 85.0), "lifesteal" => (2.5, 18.0), "def" => (1.2, 99.0), "dr" => (2.8, 15.0), "mine" => (1.0, 99.0), "arrow" => (1.4, 99.0), _ => (1.5, 99.0) };
        affixes.push((pick.into(), ((one * m * (0.75 + 0.45 * part())).min(most) * 10.0).round() as i64));
    }
    let sockets = if r == 0 { 0 } else { 1 + below(r as u64) as i64 }.max(gems.len() as i64);
    let word = |all: [&str; 12]| all[below(12) as usize].to_owned();
    let name = { let c = RARITY[r]; c[..1].to_uppercase() + &c[1..] };
    let title = if r > 1 { format!("{} {name} {}", word(FIRST), word(LAST)) } else { format!("{} {name}", word(FIRST)) };
    Gear { kind: kind.into(), rarity: r, base: (base * 10.0).round() as i64, sockets, gems, affixes, title }
}
/// Puts all seven Mythic gems into one empty socket.
pub fn crown(t: &mut Thing) -> Result<(), &'static str> {
    let Some(mut g) = gear(t) else { return Err("gem.none") };
    if data(t, "metaapotheosis").is_some() { return Err("gem.twice"); }
    if g.gems.len() as i64 >= g.sockets { return Err("gem.none"); }
    g.sockets += 6;
    for k in GEMS { g.gems.push((k.into(), 4)); }
    set_gear(t, &g);
    put(t, "metaapotheosis", Tag::Byte(1));
    Ok(())
}
pub fn tenths(n: i64) -> String { if n % 10 == 0 { format!("{}", n / 10) } else { format!("{}.{}", n / 10, n % 10) } }
/// The lines of a tooltip: "key|word".
pub fn lines(t: &Thing) -> Vec<String> {
    if let Some((_, r)) = gem(t) { return vec![format!("rarity.{r}")]; }
    let Some(g) = gear(t) else { return vec![] };
    let mut out = vec![if g.title.is_empty() { format!("rarity.{}", g.rarity) } else { g.title.clone() }, format!("stat.{}|{}", g.kind, tenths(g.base))];
    out.extend(g.affixes.iter().map(|(k, v)| format!("line.{k}|{}", tenths(*v))));
    if g.gems.len() >= 7 && data(t, "metaapotheosis").is_some() { out.push("gem.done".into()); out.extend(g.gems[..g.gems.len() - 7].iter().map(|(k, _)| format!("gem.in|apotheosis:gem_{k}"))); }
    else { out.extend(g.gems.iter().map(|(k, _)| format!("gem.in|apotheosis:gem_{k}"))); }
    if g.sockets > g.gems.len() as i64 { out.push(format!("sockets|{}/{}", g.gems.len(), g.sockets)); }
    out
}
