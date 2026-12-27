//! MetaGear: a drill, a blade, a magnet, and armour that lets its wearer fly.
use mod_api::*;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

const ITEMS: [&str; 7] = ["meta_drill", "meta_blade", "meta_magnet", "meta_helmet", "meta_chestplate", "meta_leggings", "meta_boots"];
const DATA: &str = "minecraft:custom_data";
const PULL: f64 = 10.0;
struct Known { drill: ItemKey, magnet: ItemKey, worn: [(EquipmentSlot, ItemKey); 4], sight: EffectKey, breath: EffectKey, speed: EffectKey, cool: EffectKey, jump: EffectKey, tough: EffectKey, fed: EffectKey }
static KNOWN: OnceLock<Known> = OnceLock::new();
/// The drill's own extra breaks come back through the same hook.
static DIGGING: AtomicBool = AtomicBool::new(false);
/// Who flies because of the chestplate, so that only this flight is taken away again.
static FLYING: Mutex<Option<HashSet<u128>>> = Mutex::new(None);

fn off(stack: &ItemStack) -> bool {
    let Some(Tag::Compound(data)) = stack.components().and_then(|c| c.as_nbt().get(&DATA.into()).cloned()) else { return false };
    matches!(data.get(&"metagear".into()), Some(Tag::Byte(1)))
}

struct Gear(&'static str);
#[horizon_part]
impl ItemPart for Gear {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        for (key, color) in [(format!("metagear.about.{}", self.0), 0xFF9A_A6B4u32), (format!("metagear.use.{}", self.0), 0xFFA6_8CFF)] {
            if let Some(text) = host.translate(&key).filter(|t| !t.is_empty() && *t != key) { event.lines.push((Text::literal(text), color)); }
        }
    }
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !matches!(self.0, "meta_drill" | "meta_magnet") { return None; }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.player)?;
        let now_off = !off(event.stack);
        let (slot, _) = player.inventory_slots(host)?.into_iter().find(|(_, s)| s == event.stack)?;
        let mut changed = event.stack.clone();
        let data: Compound = [("metagear".into(), Tag::Byte(i8::from(now_off)))].into();
        changed.apply_components(&[(DATA.into(), Tag::Compound(data))].into()).ok()?;
        player.set_inventory_slot(host, slot, Some(changed)).ok()?;
        let _ = player.action_bar(host, Text::translate(format!("metagear.{}.{}", self.0, if now_off { "off" } else { "on" }), vec![]));
        Some(InteractionResult::Success)
    }
}

fn worn(host: &mut dyn ServerHost, player: PlayerRef, known: &Known, often: bool) {
    let entity = player.entity();
    let Some(living) = host.living(entity) else { return };
    let has = known.worn.each_ref().map(|(slot, item)| living.equipment(&*host, *slot).is_some_and(|s| s.item() == *item));
    let [head, chest, legs, feet] = has;
    if feet { entity.reset_fall_distance(host); }
    if !often { return; }
    let mut give = |on: bool, effect: EffectKey, time: i32, power: i32| if on { living.add_effect(host, &ActiveEffect::new(effect, time, power, true, false, false)); };
    give(head, known.sight, 420, 0);
    give(head, known.breath, 60, 0);
    give(legs, known.speed, 60, 1);
    give(legs, known.cool, 60, 0);
    give(feet, known.jump, 60, 1);
    let all = has.iter().all(|w| *w);
    give(all, known.tough, 60, 1);
    give(all, known.fed, 1, 0);
    let mut flying = FLYING.lock().unwrap();
    let flying = flying.get_or_insert_default();
    let Some(mut can) = player.abilities(&*host) else { return };
    if chest && !can.may_fly {
        can.may_fly = true;
        if player.set_abilities(host, can) { flying.insert(player.uuid()); }
    } else if !chest && flying.remove(&player.uuid()) && can.may_fly && !can.instabuild {
        can.may_fly = false;
        can.flying = false;
        player.set_abilities(host, can);
    } else if chest && can.may_fly && !can.instabuild { flying.insert(player.uuid()); }
}

fn pull(host: &mut dyn ServerHost, player: PlayerRef, known: &Known) {
    if !player.inventory_slots(&*host).is_some_and(|all| all.iter().any(|(_, s)| s.item() == known.magnet && !off(s))) { return; }
    let entity = player.entity();
    if entity.is_shift_key_down(&*host) == Some(true) { return; }
    let (Some(level), Some(at)) = (player.level(&*host), entity.position_at(&*host, 1.0)) else { return };
    for found in level.entities_in(host, at.map(|v| v - PULL), at.map(|v| v + PULL)).unwrap_or_default() {
        if host.item_entity(found).is_some() { found.teleport_to(host, [at[0], at[1] + 0.25, at[2]], None); }
    }
}

#[derive(Default)]
struct MetaGear;
#[horizon_mod]
impl Hooks for MetaGear {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for id in ITEMS { let item = r.item_key(&format!("metagear:{id}")); r.item_part(item, Gear(id)); }
        let known = Known {
            drill: r.item_key("metagear:meta_drill"), magnet: r.item_key("metagear:meta_magnet"),
            worn: [(EquipmentSlot::Head, r.item_key("metagear:meta_helmet")), (EquipmentSlot::Chest, r.item_key("metagear:meta_chestplate")), (EquipmentSlot::Legs, r.item_key("metagear:meta_leggings")), (EquipmentSlot::Feet, r.item_key("metagear:meta_boots"))],
            sight: r.effect_key("minecraft:night_vision"), breath: r.effect_key("minecraft:water_breathing"), speed: r.effect_key("minecraft:speed"),
            cool: r.effect_key("minecraft:fire_resistance"), jump: r.effect_key("minecraft:jump_boost"), tough: r.effect_key("minecraft:resistance"), fed: r.effect_key("minecraft:saturation"),
        };
        let _ = KNOWN.set(known);
    }
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { *FLYING.lock().unwrap() = None; }
    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        let (HostSide::Server(host), Some(known)) = (host, KNOWN.get()) else { return };
        let time = host.level(host.dimension()).map_or(0, |l| l.game_time(&*host).unwrap_or(0));
        worn(host, event.player, known, time % 20 == 0);
        if time % 5 == 0 { pull(host, event.player, known); }
    }
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let Some(known) = KNOWN.get() else { return Flow::Continue };
        if DIGGING.load(Relaxed) || event.cancelled { return Flow::Continue; }
        let Some(player) = host.players().acting_player() else { return Flow::Continue };
        let entity = player.entity();
        let held = host.living(entity).and_then(|l| l.hand_item(&*host, Hand::Main));
        if !held.is_some_and(|s| s.item() == known.drill && !off(&s)) || entity.is_shift_key_down(&*host) == Some(true) { return Flow::Continue; }
        let (Some(level), Some(look)) = (player.level(&*host), entity.view_vector(&*host)) else { return Flow::Continue };
        let hard = |host: &dyn ServerHost, state| f64::from(host.block_states().destroy_speed(state).unwrap_or(-1.0));
        let first = hard(host, event.state);
        // The square lies across the way the player looks.
        let size = look.map(|v| f64::from(v).abs());
        let through = if size[1] > size[0].max(size[2]) { 1 } else if size[0] > size[2] { 0 } else { 2 };
        let (a, b) = match through { 0 => (1, 2), 1 => (0, 2), _ => (0, 1) };
        DIGGING.store(true, Relaxed);
        for i in 0..9 {
            if i == 4 { continue; }
            let mut at = event.pos;
            at[a] += i / 3 - 1;
            at[b] += i % 3 - 1;
            let Some(state) = level.block_state(&*host, at) else { continue };
            let h = hard(host, state);
            // Machines, chests and much harder blocks stay.
            if h < 0.0 || h > (first * 4.0).max(2.0) || state.block().id(&*host).to_string() == "minecraft:air" || host.block_entity(level, at).is_some() { continue; }
            player.destroy_block(host, at, true);
        }
        DIGGING.store(false, Relaxed);
        Flow::Continue
    }
}
