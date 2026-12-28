//! Wild bees: real creatures that live around their nest, bump into blocks, and sting when it breaks.
use crate::base::*;
use crate::bees::BEES;
use crate::hive::{kind_of, resting, Kind};
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// A bee that belongs to a nest carries where that is.
const HOME: &str = "metabees.nest.";
/// So far from its nest a bee turns round, and so close a player has to be for bees to be out.
const LEASH: f64 = 5.0;
const NEAR: f64 = 24.0;
/// How long a bee stays angry, and how fast it flies then, in ticks and blocks.
const TEMPER: i64 = 500;
const CHASE: f64 = 0.34;

struct Angry { at: u128, until: i64 }
static ANGRY: Mutex<Option<HashMap<u32, Angry>>> = Mutex::new(None);
fn angry<T>(run: impl FnOnce(&mut HashMap<u32, Angry>) -> T) -> T { run(ANGRY.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default()) }
pub fn forget() { angry(HashMap::clear); }

pub fn id(bee: usize) -> String { format!("metabees:wild_{}_bee", BEES[bee].id) }
fn tag(pos: Pos) -> String { format!("{HOME}{}.{}.{}", pos[0], pos[1], pos[2]) }
fn nest_in(tags: &[String]) -> Option<Pos> {
    let mut n = tags.iter().find_map(|t| t.strip_prefix(HOME))?.split('.').map(str::parse::<i32>);
    Some([n.next()?.ok()?, n.next()?.ok()?, n.next()?.ok()?])
}
pub fn nest_of(host: &dyn ServerHost, bee: EntityRef) -> Option<Pos> { nest_in(&bee.tags(host)?) }
fn far(a: [f64; 3], b: [f64; 3]) -> f64 { (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt() }
fn around(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], r: f64) -> Vec<EntityRef> {
    let mut all = level.entities_in(host, at.map(|v| v - r), at.map(|v| v + r)).unwrap_or_default();
    all.retain(|e| e.is_alive(host) == Some(true) && e.kind(host).is_some_and(|k| k.id(host).to_string().starts_with("metabees:wild_")));
    all
}
fn family(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> Vec<EntityRef> {
    let mut all = around(host, level, mid(pos), 34.0);     // an angry one may be far out
    all.retain(|e| nest_of(host, *e) == Some(pos));
    all
}
fn closest(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], r: f64, prey: bool) -> Option<(PlayerRef, f64)> {
    host.players().server_players().into_iter()
        .filter(|p| p.is_spectator(host) != Some(true) && !(prey && (p.is_creative(host) == Some(true) || friend(host, *p))) && p.level(host).is_some_and(|l| l.dimension_id() == level.dimension_id()))
        .filter_map(|p| Some((p, far(p.entity().position(host)?, at)))).filter(|(_, d)| *d <= r).min_by(|a, b| a.1.total_cmp(&b.1))
}
fn free(host: &dyn ServerHost, level: LevelRef, p: [f64; 3]) -> bool { level.has_collisions(host, [p[0] - 0.3, p[1], p[2] - 0.3, p[0] + 0.3, p[1] + 0.5, p[2] + 0.3]) == Some(false) }

/// Whether a player holds or wears MetaGear with the Bee Friend module: such a player no bee stings.
fn friend(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let Some(living) = host.living(player.entity()) else { return false };
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand, EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet].into_iter().any(|slot| living.equipment(host, slot).is_some_and(|s| {
        let t = Thing::of(host, &s);
        t.id.starts_with("metagear:") && matches!(t.data.get(&DATA.into()), Some(Tag::Compound(c)) if matches!(c.get(&"metagear_modules".into()), Some(Tag::String(m)) if m.to_string_lossy().split(',').any(|m| m == "bee")))
    }))
}

/// Once a second: as many bees are out as live in the nest. At night, and with nobody near, they are in it.
pub fn live(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, bee: usize, n: i64) {
    let out = family(host, level, pos);
    let sleep = BEES[bee].group == 0 && resting(host, level);
    let watched = closest(host, level, mid(pos), NEAR, false).is_some();
    if sleep || !watched {
        for e in out { if !watched || e.position(host).is_some_and(|p| far(p, mid(pos)) < 1.7) { e.discard(host); } }
        return;
    }
    if out.len() as i64 > n { for e in &out[n.max(0) as usize..] { e.discard(host); } return; }
    if out.len() as i64 == n { return; }
    // The door first, then any other side with room.
    let door = match level.block_property(&*host, pos, "facing").as_deref() { Some("south") => [0, 0, 1], Some("west") => [-1, 0, 0], Some("east") => [1, 0, 0], _ => [0, 0, -1] };
    for side in [door, [0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]] {
        let m = mid(pos); let p = [m[0] + f64::from(side[0]), m[1] + f64::from(side[1]) - 0.25, m[2] + f64::from(side[2])];
        if !free(host, level, p) { continue; }
        if let Some(e) = level.spawn_mob(host, &id(bee), p, SpawnReason::Triggered) {
            e.add_tag(host, &tag(pos));
            e.set_no_gravity(host, true);
            ring(host, level, pos, "minecraft:block.beehive.exit", 0.4, 1.1);
        }
        return;
    }
}
/// One bee fewer in the nest this one came from: it was caught, or it died.
pub fn lost(host: &mut dyn ServerHost, bee: EntityRef) {
    let (Some(pos), Some(level)) = (nest_of(&*host, bee), bee.level(&*host)) else { return };
    if matches!(kind_of(&block_at(host, level, pos)), Some(Kind::Nest(_))) { change(host, pos, |k| if k.num("bees") > 0 { k.add("bees", -1); }); }
}
/// The nest is gone: everybody out, and angry with whoever is close. Smoke from a campfire keeps them calm.
pub fn homeless(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, bee: usize, n: i64) {
    let mut all = family(host, level, pos);
    let m = mid(pos);
    while (all.len() as i64) < n {
        let Some(e) = level.spawn_mob(host, &id(bee), [m[0], m[1] - 0.25, m[2]], SpawnReason::Triggered) else { break };
        e.set_no_gravity(host, true);
        all.push(e);
    }
    for e in &all { e.remove_tag(host, &tag(pos)); }
    let smoke = (1..6).any(|d| block_at(host, level, [pos[0], pos[1] - d, pos[2]]).ends_with("campfire"));
    if !smoke { enrage(host, level, m, &all); }
}
/// Somebody hit a wild bee: its friends come too.
pub fn hit(host: &mut dyn ServerHost, bee: EntityRef) {
    let (Some(level), Some(at)) = (bee.level(&*host), bee.position(&*host)) else { return };
    let friends = around(host, level, at, 8.0);
    enrage(host, level, at, &friends);
}
fn enrage(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], bees: &[EntityRef]) {
    if level.difficulty(&*host) == Some("peaceful") { return; }
    let Some((who, _)) = closest(host, level, at, 16.0, true) else { return };
    for e in bees {
        angry(|a| a.insert(e.id(), Angry { at: who.uuid(), until: now() + TEMPER }));
        if let Some(p) = e.position(&*host) { sparks(host, level, "minecraft:angry_villager", [p[0], p[1] + 0.6, p[2]], 0.15, 2); }
    }
    if !bees.is_empty() { let _ = level.play_sound(host, "minecraft:entity.bee.loop_aggressive", at, SoundSource::Hostile, 0.9, 1.0); }
}
/// Every other tick: angry bees go for their player, and calm down after one sting.
pub fn hunt(host: &mut dyn ServerHost) {
    if now() % 2 != 0 { return; }
    let list: Vec<(u32, u128, i64)> = angry(|a| a.iter().map(|(e, x)| (*e, x.at, x.until)).collect());
    for (n, who, until) in list {
        if !chase(host, n, who, until) { angry(|a| a.remove(&n)); }
    }
}
fn chase(host: &mut dyn ServerHost, n: u32, who: u128, until: i64) -> bool {
    if now() > until { return false; }
    let (Some(e), Some(p)) = (host.entity(n), player(host, who)) else { return false };
    if e.is_alive(&*host) != Some(true) || p.entity().is_alive(&*host) != Some(true) || p.is_creative(&*host) == Some(true) || p.is_spectator(&*host) == Some(true) || now() % 10 == 0 && friend(&*host, p) { return false; }
    let (Some(level), Some(there)) = (e.level(&*host), p.level(&*host)) else { return false };
    let (Some(a), Some(b)) = (e.position(&*host), p.entity().position(&*host)) else { return false };
    let to = [b[0] - a[0], b[1] + 1.1 - a[1], b[2] - a[2]];
    let d = to.iter().map(|v| v * v).sum::<f64>().sqrt();
    if level.dimension_id() != there.dimension_id() || d > 28.0 { return false; }
    let sees = host.living(e).and_then(|l| l.has_line_of_sight(&*host, p.entity())) == Some(true);
    if d < 1.35 && sees {
        if p.entity().hurt(host, "minecraft:sting", 2.0, Some(e), Some(e)) != Some(true) { return true; }
        let secs = match level.difficulty(&*host) { Some("hard") => 14, Some("normal") => 8, _ => 0 };
        if secs > 0 { let u = uuid(who); host.commands().run_command(&format!("effect give {u} minecraft:poison {secs} 0")); }
        let _ = level.play_sound(host, "minecraft:entity.bee.sting", a, SoundSource::Hostile, 1.0, 1.0);
        e.set_velocity(host, [-to[0] / d * 0.3, 0.25, -to[2] / d * 0.3]);
        return false;
    }
    // Straight on when it sees the player. Behind a wall it climbs and feels its way along.
    let mut v = to.map(|x| x / d.max(0.01) * CHASE);
    if !sees || e.horizontal_collision(&*host) == Some(true) {
        let side = if (now() / 30 + i64::from(n)) % 2 == 0 { 1.0 } else { -1.0 };
        v = [v[0] * 0.5 - v[2] * side, if (now() / 40 + i64::from(n)) % 3 == 0 { -0.12 } else { 0.22 }, v[2] * 0.5 + v[0] * side];
    }
    let _ = e.set_velocity(host, v);
    e.set_rotation(host, (-to[0]).atan2(to[2]).to_degrees() as f32, 0.0);
    true
}
fn uuid(id: u128) -> String { let h = format!("{id:032x}"); format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]) }

/// Keeps wild bees in the air, near where they live, and never still.
pub fn buzz(host: &mut dyn ServerHost) {
    if now() % 12 != 0 { return; }
    let mut seen = vec![];
    for player in host.players().server_players() {
        let (Some(level), Some(at)) = (player.level(&*host), player.entity().position(&*host)) else { continue };
        let night = resting(host, level);
        for e in around(host, level, at, 40.0) {
            if seen.contains(&e) || angry(|a| a.contains_key(&e.id())) { continue; }
            seen.push(e);
            let Some(p) = e.position(&*host) else { continue };
            let _ = e.set_no_gravity(host, true);
            // How high it is over the ground, looked for five blocks down.
            let cell = p.map(|v| v.floor() as i32);
            let up = (1..6).find(|d| !block_at(host, level, [cell[0], cell[1] - d, cell[2]]).ends_with("air")).unwrap_or(6);
            let lift = if up < 2 { 0.10 } else if up > 3 { -0.07 } else { 0.05 * (part() - 0.5) };
            let turn = part() * std::f64::consts::TAU;
            let mut v = [turn.cos() * 0.13, lift, turn.sin() * 0.13];
            if let Some(home) = nest_of(&*host, e) {
                let m = mid(home);
                let sleepy = night && e.kind(&*host).and_then(|k| crate::wild(&k.id(&*host).to_string())).is_some_and(|b| BEES[b].group == 0);
                let d = far(p, m);
                let back = [m[0] - p[0], m[1] + 0.2 - p[1], m[2] - p[2]].map(|x| x / d.max(0.5));
                // Over an edge there is no ground: it stays at the height of its nest.
                v[1] = ((m[1] + 0.6 - p[1]) * 0.05).clamp(-0.09, 0.09) + 0.05 * (part() - 0.5);
                if d > LEASH || sleepy { v = [back[0] * 0.17 + v[0] * 0.3, back[1] * 0.17, back[2] * 0.17 + v[2] * 0.3]; }
            }
            let _ = e.set_velocity(host, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_bee_knows_its_nest() {
        for pos in [[0, 64, 0], [-43, 65, -36], [30_000, -12, 7]] { assert_eq!(nest_in(&["other".into(), tag(pos)]), Some(pos)); }
        assert_eq!(nest_in(&["other".into()]), None);
    }
}
