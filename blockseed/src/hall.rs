//! The trial hall stays as it was built: nobody places or breaks a block there, nothing blows a hole into it,
//! and every trial starts in a whole and empty hall. The plan of the hall comes from tools/book.py.
use crate::data::{HALL, HALL_BLOCKS};
use crate::isles::get;
use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard};

type Pos = [i32; 3];
/// The middle of the hall, its lowest layer, how far it goes each way and how many layers it has.
const MID: [i32; 2] = [0, 20_000];
const LOW: i32 = 98;
const R: i32 = 21;
const TALL: i32 = 14;
const SIDE: usize = (2 * R + 1) as usize;
const WORLD: &str = "minecraft:overworld";

/// The plan as one number for each place: 0 is air, the others are one more than their place in `HALL_BLOCKS`.
static PLAN: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let mut plan = vec![0; SIDE * SIDE * TALL as usize];
    for ([x1, y1, z1, x2, y2, z2], block) in HALL {
        for y in y1..=y2 { for z in z1..=z2 { for x in x1..=x2 {
            if let Some(i) = index([MID[0] + i32::from(x), LOW + i32::from(y), MID[1] + i32::from(z)]) { plan[i] = block + 1; }
        } } }
    }
    plan
});
fn index([x, y, z]: Pos) -> Option<usize> {
    let (x, y, z) = (x - MID[0] + R, y - LOW, z - MID[1] + R);
    let side = 0..SIDE as i32;
    (side.contains(&x) && side.contains(&z) && (0..TALL).contains(&y)).then(|| (y as usize * SIDE + z as usize) * SIDE + x as usize)
}
/// Which block of the plan belongs at `pos`: none where the hall is empty, and outside of it.
fn plan(pos: Pos) -> Option<usize> { PLAN[index(pos)?].checked_sub(1).map(usize::from) }
/// Whether a place is in the hall, or up to `more` blocks beside it.
pub fn inside(pos: Pos, more: i32) -> bool {
    (pos[0] - MID[0]).abs() <= R + more && (pos[2] - MID[1]).abs() <= R + more && (LOW - more..LOW + TALL + more).contains(&pos[1])
}
fn cell(p: [f64; 3]) -> Pos { p.map(|v| v.floor() as i32) }
/// Whether this is a block of the hall itself. What somebody left there may be taken away.
fn ours(pos: Pos, id: &str) -> bool { plan(pos).is_some_and(|b| HALL_BLOCKS[b] == id) }

/// Things that put something into the world when a block is clicked, besides blocks.
fn puts(id: &str) -> bool {
    let name = id.split(':').next_back().unwrap_or(id);
    ["_spawn_egg", "_bee", "item_frame", "minecart", "_axe", "_hoe", "_shovel"].iter().any(|e| name.ends_with(e))
        || matches!(name, "flint_and_steel" | "fire_charge" | "armor_stand" | "painting" | "end_crystal" | "bone_meal" | "full_net")
}
/// Things that do so with a click into the air as well.
fn pours(id: &str) -> bool { id.ends_with("_bucket") && !id.ends_with(":milk_bucket") || ["_boat", "_raft"].iter().any(|e| id.ends_with(e)) }

fn no(host: &mut dyn ServerHost, player: Option<PlayerRef>) {
    if let Some(p) = player { let _ = p.action_bar(host, Text::translate("blockseed.hall.keep", vec![])); }
}
/// A click on a block with something that would change the hall: the block may still answer, the item does nothing.
/// Food, bows and shields work as ever.
pub fn click(mut host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) {
    if event.click.dimension != LevelDimension::Overworld || !inside(event.click.pos, 1) { return; }
    let Some(item) = event.click.stack.map(ItemStack::item) else { return };
    let id = match &host { HostSide::Server(h) => item.id(&**h).to_string(), HostSide::Client(h) => item.id(&**h).to_string() };
    let block = match &host { HostSide::Server(h) => h.block_key(&id).is_some(), HostSide::Client(h) => h.block_key(&id).is_some() };
    if id == "minecraft:air" || !(block || puts(&id) || pours(&id)) { return; }
    *event.use_item = TriState::False;
    if let HostSide::Server(host) = &mut host {
        let who = host.players().server_players().into_iter().find(|p| p.uuid() == event.click.player);
        no(*host, who);
    }
}
pub fn click_air(host: HostSide<'_>, event: &mut RightClickItemEvent<'_>) -> Flow {
    if event.click.dimension != LevelDimension::Overworld || !inside(event.click.pos, 6) { return Flow::Continue; }
    let item = event.click.stack.item();
    let id = match &host { HostSide::Server(h) => item.id(&**h).to_string(), HostSide::Client(h) => item.id(&**h).to_string() };
    if !pours(&id) { return Flow::Continue; }
    *event.cancellation_result = InteractionResult::Fail;
    Flow::Cancel
}
pub fn place(host: &mut dyn ServerHost, event: &EntityPlaceEvent) -> Flow {
    if host.dimension() != WORLD || !inside([event.pos.x, event.pos.y, event.pos.z], 1) { return Flow::Continue; }
    let who = host.players().acting_player();
    no(host, who);
    Flow::Cancel
}
pub fn dig(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) -> Flow {
    if host.dimension() != WORLD || !inside(event.pos, 0) || !ours(event.pos, &event.state.block().id(&*host).to_string()) { return Flow::Continue; }
    let who = host.players().acting_player();
    no(host, who);
    Flow::Cancel
}
/// A block of the hall doesn't even crack. Both sides have to know, or it would vanish for a moment.
pub fn speed(host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) {
    if !inside(event.pos, 0) { return; }
    let there = match &host {
        HostSide::Server(h) => (h.dimension() == WORLD).then(|| h.level(WORLD)).flatten().and_then(|l| l.block(&**h, event.pos)).map(|b| b.id(&**h).to_string()),
        HostSide::Client(h) => (h.dimension() == WORLD).then(|| h.level(WORLD)).flatten().and_then(|l| l.block(&**h, event.pos)).map(|b| b.id(&**h).to_string()),
    };
    if there.is_some_and(|id| ours(event.pos, &id)) { event.new_speed = 0.0; }
}
pub fn blast(event: &mut ExplosionDetonateEvent<'_>) { if event.dimension == WORLD { event.blocks.retain(|p| !inside(*p, 1)); } }
pub fn grief(host: &dyn Host, event: &mut EntityMobGriefingEvent) {
    if event.entity.position(host).is_some_and(|p| inside(cell(p), 4)) && event.entity.level(host).is_some_and(|l| l.dimension_id() == WORLD) { event.can_grief = false; }
}
pub fn ignite(event: &BlockIgniteEvent<'_>) -> Flow {
    if event.dimension == LevelDimension::Overworld && inside([event.pos.x, event.pos.y, event.pos.z], 1) { Flow::Cancel } else { Flow::Continue }
}

/// What changed in spite of all that, by another mod's machine for example: it goes back a tick later.
static TOUCHED: Mutex<Vec<(Pos, BlockState)>> = Mutex::new(Vec::new());
#[derive(Default)]
struct Now { trial: i32, clock: u32 }
static NOW: Mutex<Now> = Mutex::new(Now { trial: 0, clock: 0 });
fn lock<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
pub fn forget() { lock(&TOUCHED).clear(); *lock(&NOW) = Now::default(); }
pub fn changed(event: &BlockChangedByEvent<'_>) {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    if event.dimension != LevelDimension::Overworld || !inside(pos, 0) { return; }
    // Commands build the hall, and the towers of Apotheosis have a guard of their own.
    if matches!(event.cause, BlockChangeCause::Command) || matches!(event.cause, BlockChangeCause::Mod { id } if id == "blockseed" || id == "apotheosis") { return; }
    let mut all = lock(&TOUCHED);
    if all.len() < 4096 { all.push((pos, event.old)); }
}
fn name(host: &dyn ServerHost, state: BlockState) -> String { state.block().id(host).to_string() }
fn airy(id: &str) -> bool { id == "minecraft:air" || id.ends_with("_air") }
/// Puts one place in order. What stood there falls down as an item, with all that is in it.
fn mend(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let Some(there) = level.block_state(&*host, pos).map(|s| name(host, s)) else { return };
    let plan = plan(pos).map(|b| HALL_BLOCKS[b]);
    if plan.map_or_else(|| airy(&there), |p| p == there) { return; }
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    let thin = matches!(there.as_str(), "minecraft:water" | "minecraft:lava" | "minecraft:fire" | "minecraft:soul_fire");
    if !airy(&there) && !thin { let _ = level.destroy_block(host, pos, true, None, false); }
    let Some(block) = host.block_key(plan.unwrap_or("minecraft:air")) else { return };
    let Ok(state) = BlockState::of(&host.block_states(), block, &[]) else { return };
    let _ = level.set_block(host, pos, state, flags);
}
/// The whole hall, at the start of a trial.
fn mend_all(host: &mut dyn ServerHost, level: LevelRef) {
    let states: Vec<Option<BlockState>> = ["minecraft:air"].iter().chain(HALL_BLOCKS.iter()).map(|id| BlockState::of(&host.block_states(), host.block_key(id)?, &[]).ok()).collect();
    for y in LOW..LOW + TALL { for z in MID[1] - R..=MID[1] + R { for x in MID[0] - R..=MID[0] + R {
        let pos = [x, y, z];
        let want = states[plan(pos).map_or(0, |b| b + 1)];
        if want.is_none() || level.block_state(&*host, pos) != want { mend(host, level, pos); }
    } } }
}

pub fn tick(host: &mut dyn ServerHost) {
    let touched = std::mem::take(&mut *lock(&TOUCHED));
    for (pos, old) in touched {
        let Some(level) = host.level(WORLD) else { break };
        // Somebody's old block that only changes, a door or a furnace, may stay until the next trial.
        if plan(pos).is_some() || airy(&name(host, old)) { mend(host, level, pos); }
    }
    let clock = { let mut n = lock(&NOW); n.clock = n.clock.wrapping_add(1); n.clock };
    if clock % 10 != 0 || get(host, "#hall") != 1 { return; }
    let trial = get(host, "#trial");
    let Some(level) = host.level(WORLD) else { return };
    let corners = [[-R, -R], [R, -R], [-R, R], [R, R]];
    if corners.iter().any(|[x, z]| !level.is_loaded(&*host, [MID[0] + x, LOW, MID[1] + z])) { return; }
    let begins = { let mut n = lock(&NOW); let begins = trial > 0 && n.trial == 0; n.trial = trial; begins };
    // A trial that goes on after a pause of the world isn't a new one.
    if begins && get(host, "#wave") == 0 { mend_all(host, level); }
    // Who is left from a trial that ended with nobody there would wait for the next visitor.
    if trial == 0 || get(host, "#wave") == 0 { away(host, level, "blockseed.foe", [MID[0], LOW + 6, MID[1]], 45.0); }
}
/// Takes creatures away without a death, so that they leave nothing behind.
pub fn away(host: &mut dyn ServerHost, level: LevelRef, tag: &str, at: Pos, r: f64) {
    let mid = at.map(|v| f64::from(v) + 0.5);
    for e in level.entities_in(host, mid.map(|v| v - r), mid.map(|v| v + r)).unwrap_or_default() {
        if e.tags(host).unwrap_or_default().iter().any(|t| t == tag) { e.discard(host); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_plan_is_a_closed_hall() {
        let id = |p: Pos| plan(p).map(|b| HALL_BLOCKS[b]);
        for a in -R..=R {
            for b in -R..=R { assert!(id([a, 99, 20_000 + b]).is_some(), "a hole in the floor at {a} {b}"); assert_eq!(id([a, 111, 20_000 + b]), Some("minecraft:barrier")); }
            for y in LOW..LOW + TALL { for p in [[a, y, 20_000 - R], [a, y, 20_000 + R], [-R, y, 20_000 + a], [R, y, 20_000 + a]] { assert!(id(p).is_some(), "a hole in the wall at {p:?}"); } }
        }
        // Where players arrive, fighters appear and the boss comes there is room.
        for p in [[0, 100, 20_015], [0, 101, 20_015], [0, 100, 19_994], [0, 101, 20_000], [12, 100, 20_005]] { assert_eq!(id(p), None); }
        assert_eq!(id([0, 99, 20_000]), Some("minecraft:chiseled_tuff_bricks"));
    }
    #[test]
    fn only_the_hall_is_kept() {
        assert!(inside([0, 100, 20_000], 0) && inside([21, 98, 19_979], 0) && !inside([22, 100, 20_000], 0) && inside([22, 100, 20_000], 1));
        assert!(!inside([0, 64, 0], 6) && !inside([0, 97, 20_000], 0) && !inside([0, 112, 20_000], 0));
        assert!(ours([0, 99, 20_000], "minecraft:chiseled_tuff_bricks") && !ours([0, 100, 20_000], "minecraft:dirt") && !ours([0, 99, 20_000], "minecraft:dirt"));
    }
    #[test]
    fn food_and_weapons_still_work() {
        for id in ["minecraft:bow", "minecraft:golden_apple", "minecraft:shield", "minecraft:ender_pearl", "minecraft:netherite_sword", "metagear:meta_bow", "minecraft:milk_bucket", "metabees:ember_honey", "minecraft:diamond_pickaxe"] { assert!(!puts(id) && !pours(id), "{id}"); }
        for id in ["minecraft:zombie_spawn_egg", "metabees:iron_bee", "metamobs:full_net", "minecraft:flint_and_steel"] { assert!(puts(id), "{id}"); }
        for id in ["minecraft:water_bucket", "minecraft:lava_bucket", "minecraft:oak_boat", "minecraft:bamboo_raft"] { assert!(pours(id), "{id}"); }
    }
}
