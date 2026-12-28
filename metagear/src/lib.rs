//! MetaGear: a drill, a hammer, a blade, a bow, a magnet, armour that lets its wearer fly, and modules for all of it.
use mod_api::*;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

const ITEMS: [&str; 10] = ["crown_of_creation", "meta_drill", "meta_hammer", "meta_blade", "meta_bow", "meta_magnet", "meta_helmet", "meta_chestplate", "meta_leggings", "meta_boots"];
const DATA: &str = "minecraft:custom_data";
const PULL: f64 = 10.0;
/// What can be put into gear, three in each piece.
const MODULES: [&str; 6] = ["speed", "reach", "magnet", "sight", "smelt", "bee"];
const ROOM: usize = 3;
const KEPT: &str = "metagear_modules";
struct Known { drill: ItemKey, hammer: ItemKey, bow: ItemKey, crown: ItemKey, arrow: ItemKey, magnet: ItemKey, worn: [(EquipmentSlot, ItemKey); 4], sight: EffectKey, breath: EffectKey, speed: EffectKey, cool: EffectKey, jump: EffectKey, tough: EffectKey, fed: EffectKey }
static KNOWN: OnceLock<Known> = OnceLock::new();
/// The drill's own extra breaks come back through the same hook.
static DIGGING: AtomicBool = AtomicBool::new(false);
/// Who flies because of the chestplate, so that only this flight is taken away again.
static FLYING: Mutex<Option<HashSet<u128>>> = Mutex::new(None);

fn data(stack: &ItemStack) -> Compound { match stack.components().and_then(|c| c.as_nbt().get(&DATA.into()).cloned()) { Some(Tag::Compound(c)) => c, _ => Compound::new() } }
/// Changes one value of a stack's own data; what other mods wrote there stays.
fn with(stack: &ItemStack, key: &str, tag: Option<Tag>) -> Option<ItemStack> {
    let mut all = data(stack);
    match tag { Some(t) => { all.insert(key.into(), t); } None => { all.remove(&key.into()); } }
    let mut changed = stack.clone();
    changed.apply_components(&[(DATA.into(), Tag::Compound(all))].into()).ok()?;
    Some(changed)
}
fn off(stack: &ItemStack) -> bool { matches!(data(stack).get(&"metagear".into()), Some(Tag::Byte(1))) }
fn modules(stack: &ItemStack) -> Vec<String> { match data(stack).get(&KEPT.into()) { Some(Tag::String(s)) => s.to_string_lossy().split(',').filter(|m| MODULES.contains(m)).map(String::from).collect(), _ => vec![] } }
fn is_gear(id: &str) -> bool { id.strip_prefix("metagear:").is_some_and(|i| ITEMS.contains(&i) && i != "meta_magnet") }

/// A module: held in one hand, it goes into the piece in the other. With sneaking it comes out again.
struct Module(&'static str);
#[horizon_part]
impl ItemPart for Module {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        for (key, color) in [(format!("metagear.about.module_{}", self.0), 0xFF9A_A6B4u32), ("metagear.use.module".to_owned(), 0xFFA6_8CFF)] { if let Some(text) = host.translate(&key) { event.lines.push((Text::literal(text), color)); } }
    }
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.player)?;
        let living = host.living(player.entity())?;
        let say = |host: &mut dyn ServerHost, key: &str| { let _ = player.action_bar(host, Text::translate(format!("metagear.module.{key}"), vec![])); };
        let me = event.stack.item();
        let both = [Hand::Main, Hand::Off].map(|h| (h, living.hand_item(&*host, h)));
        let Some((hand, piece)) = both.iter().find_map(|(h, s)| s.as_ref().filter(|s| is_gear(&s.item().id(&*host).to_string())).map(|s| (*h, s.clone()))) else { say(host, "none"); return Some(InteractionResult::Success) };
        let Some((mine, card)) = both.into_iter().find_map(|(h, s)| s.filter(|s| s.item() == me && h != hand).map(|s| (h, s))) else { return Some(InteractionResult::Success) };
        let mut all = modules(&piece);
        let write = |all: &[String]| with(&piece, KEPT, (!all.is_empty()).then(|| Tag::String(all.join(",").as_str().into())));
        if player.entity().is_shift_key_down(&*host) == Some(true) {
            let Some(i) = all.iter().position(|m| m == self.0) else { say(host, "not_in"); return Some(InteractionResult::Success) };
            all.remove(i);
            if living.set_hand_item(host, hand, write(&all)) == Ok(true) {
                let mut one = card.clone();
                if one.set_count(1).is_ok() { let _ = player.give_stack(host, one); }
                say(host, "out");
                let _ = player.play_sound(host, "minecraft:item.armor.equip_chain", SoundSource::Players, 0.8, 0.8);
            }
            return Some(InteractionResult::Success);
        }
        let name = piece.item().id(&*host).to_string();
        if self.0 == "smelt" && !matches!(name.as_str(), "metagear:meta_drill" | "metagear:meta_hammer") { say(host, "tools"); return Some(InteractionResult::Success); }
        if all.len() >= ROOM { say(host, "full"); return Some(InteractionResult::Success); }
        if matches!(self.0, "magnet" | "sight" | "smelt" | "bee") && all.iter().any(|m| m == self.0) { say(host, "twice"); return Some(InteractionResult::Success); }
        all.push(self.0.to_owned());
        if living.set_hand_item(host, hand, write(&all)) == Ok(true) {
            if player.is_creative(&*host) != Some(true) {
                let mut rest = card.clone();
                let left = card.count() - 1;
                let _ = living.set_hand_item(host, mine, if left > 0 && rest.set_count(left).is_ok() { Some(rest) } else { None });
            }
            say(host, "in");
            let _ = player.play_sound(host, "minecraft:block.smithing_table.use", SoundSource::Players, 0.6, 1.5);
        }
        Some(InteractionResult::Success)
    }
}

struct Gear(&'static str);
#[horizon_part]
impl ItemPart for Gear {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        for (key, color) in [(format!("metagear.about.{}", self.0), 0xFF9A_A6B4u32), (format!("metagear.use.{}", self.0), 0xFFA6_8CFF)] {
            if let Some(text) = host.translate(&key).filter(|t| !t.is_empty() && *t != key) { event.lines.push((Text::literal(text), color)); }
        }
        if self.0 == "meta_magnet" { return; }
        let all = modules(event.stack);
        for m in &all { if let Some(text) = host.translate(&format!("item.metagear.module_{m}")) { event.lines.push((Text::literal(format!("+ {text}")), 0xFFFF_C94D)); } }
        if all.len() < ROOM { let text = host.translate("metagear.module.free").unwrap_or_default().replace("%s", &(ROOM - all.len()).to_string()); event.lines.push((Text::literal(text), 0xFF6F_7B88)); }
    }
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !matches!(self.0, "meta_drill" | "meta_hammer" | "meta_magnet") { return None; }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.player)?;
        let now_off = !off(event.stack);
        let (slot, _) = player.inventory_slots(host)?.into_iter().find(|(_, s)| s == event.stack)?;
        let changed = with(event.stack, "metagear", now_off.then_some(Tag::Byte(1)))?;
        player.set_inventory_slot(host, slot, Some(changed)).ok()?;
        let _ = player.action_bar(host, Text::translate(format!("metagear.{}.{}", self.0, if now_off { "off" } else { "on" }), vec![]));
        Some(InteractionResult::Success)
    }
}

/// What ores smelt into: looked up when one is broken, needed a moment later when it drops.
static HOT: Mutex<Vec<(ItemKey, (ItemKey, u32))>> = Mutex::new(Vec::new());
fn learn(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], tool: &ItemStack) {
    let Some(name) = level.block_state(&*host, pos).map(|s| s.block().id(&*host).to_string()) else { return };
    if !["ore", "raw_", "debris"].iter().any(|k| name.contains(k)) { return; }
    let Ok(smelting) = Identifier::parse("minecraft:smelting") else { return };
    for s in level.block_drops(host, pos, Some(tool), None).ok().flatten().unwrap_or_default() {
        let from = s.item();
        if HOT.lock().unwrap().iter().any(|(f, _)| *f == from) { continue; }
        let Some(one) = ItemStack::new(from, 1) else { continue };
        if let Ok(Some(hit)) = level.recipe_for(&*host, &smelting, &RecipeInput::Single(one)) { HOT.lock().unwrap().push((from, (hit.output.item(), hit.output.count()))); }
    }
}

fn worn(host: &mut dyn ServerHost, player: PlayerRef, known: &Known, often: bool) {
    let entity = player.entity();
    let Some(living) = host.living(entity) else { return };
    let has = known.worn.each_ref().map(|(slot, item)| living.equipment(&*host, *slot).is_some_and(|s| s.item() == *item));
    let crowned = living.equipment(&*host, EquipmentSlot::Head).is_some_and(|s| s.item() == known.crown);
    let [head, chest, legs, feet] = has;
    let (head, flies) = (head || crowned, chest || crowned);
    if feet { entity.reset_fall_distance(host); }
    if !often { return; }
    let mut n = [0usize; 6];
    for slot in [EquipmentSlot::MainHand, EquipmentSlot::OffHand, EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet] {
        let Some(s) = living.equipment(&*host, slot) else { continue };
        if !is_gear(&s.item().id(&*host).to_string()) { continue; }
        for m in modules(&s) { if let Some(i) = MODULES.iter().position(|k| *k == m) { n[i] += 1; } }
    }
    let (fast, far) = (n[0].min(6) as f64, n[1].min(4) as f64);
    for (attribute, amount, how) in [("block_break_speed", 0.4 * fast, AttributeOperation::AddMultipliedBase), ("movement_speed", 0.08 * fast, AttributeOperation::AddMultipliedBase), ("attack_speed", 0.12 * fast, AttributeOperation::AddMultipliedBase), ("block_interaction_range", 1.5 * far, AttributeOperation::AddValue), ("entity_interaction_range", 0.75 * far, AttributeOperation::AddValue)] {
        let (attribute, Ok(id)) = (format!("minecraft:{attribute}"), Identifier::parse("metagear:modules")) else { continue };
        let now = living.attribute_modifiers(&*host, &attribute).unwrap_or_default().iter().find(|m| m.id == id).map_or(0.0, |m| m.amount);
        if (now - amount).abs() < 1e-6 { continue; }
        if now != 0.0 { living.remove_attribute_modifier(host, &attribute, &id); }
        if amount > 0.0 { living.add_attribute_modifier(host, &attribute, AttributeModifier::new(id, amount, how), ModifierLifetime::Transient); }
    }
    let mut give = |on: bool, effect: EffectKey, time: i32, power: i32| if on { living.add_effect(host, &ActiveEffect::new(effect, time, power, true, false, false)); };
    give(head || n[3] > 0, known.sight, 420, 0);
    give(head, known.breath, 60, 0);
    give(legs, known.speed, 60, 1);
    give(legs, known.cool, 60, 0);
    give(feet, known.jump, 60, 1);
    let all = head && chest && legs && feet;
    give(all, known.tough, 60, 1);
    give(all, known.fed, 1, 0);
    let mut flying = FLYING.lock().unwrap();
    let flying = flying.get_or_insert_default();
    let Some(mut can) = player.abilities(&*host) else { return };
    if flies && !can.may_fly {
        can.may_fly = true;
        if player.set_abilities(host, can) { flying.insert(player.uuid()); }
    } else if !flies && flying.remove(&player.uuid()) && can.may_fly && !can.instabuild {
        can.may_fly = false;
        can.flying = false;
        player.set_abilities(host, can);
    } else if flies && can.may_fly && !can.instabuild { flying.insert(player.uuid()); }
}

/// The pieces a player holds or wears that have this module.
fn has(host: &dyn ServerHost, player: PlayerRef, module: &str) -> bool {
    let Some(living) = host.living(player.entity()) else { return false };
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand, EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet].iter().any(|s| living.equipment(host, *s).is_some_and(|s| is_gear(&s.item().id(host).to_string()) && modules(&s).iter().any(|m| m == module)))
}
/// Bees leave a Bee Friend alone, and wild metabees come to see who it is.
fn friend(host: &mut dyn ServerHost, player: PlayerRef) {
    let (Some(level), Some(at)) = (player.level(&*host), player.entity().position_at(&*host, 1.0)) else { return };
    for e in level.entities_in(host, at.map(|v| v - 18.0), at.map(|v| v + 18.0)).unwrap_or_default() {
        let Some(kind) = e.kind(&*host).map(|k| k.id(&*host).to_string()) else { continue };
        if kind == "minecraft:bee" { if let Some(mob) = host.mob(e) { if mob.target(&*host).is_some() { mob.set_target(host, None); } } }
        if !kind.starts_with("metabees:wild_") { continue; }
        let Some(p) = e.position(&*host) else { continue };
        let d = [at[0] - p[0], at[1] + 1.2 - p[1], at[2] - p[2]];
        let l = d.iter().map(|v| v * v).sum::<f64>().sqrt();
        if l > 2.2 { let _ = e.set_velocity(host, d.map(|v| v / l * 0.22)); }
    }
}
fn pull(host: &mut dyn ServerHost, player: PlayerRef, known: &Known) {
    if !has(&*host, player, "magnet") && !player.inventory_slots(&*host).is_some_and(|all| all.iter().any(|(_, s)| s.item() == known.magnet && !off(s))) { return; }
    let entity = player.entity();
    if entity.is_shift_key_down(&*host) == Some(true) || entity.is_alive(&*host) != Some(true) || player.is_spectator(&*host) == Some(true) { return; }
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
        for id in MODULES { let item = r.item_key(&format!("metagear:module_{id}")); r.item_part(item, Module(id)); }
        let known = Known {
            drill: r.item_key("metagear:meta_drill"), hammer: r.item_key("metagear:meta_hammer"), bow: r.item_key("metagear:meta_bow"), crown: r.item_key("metagear:crown_of_creation"), arrow: r.item_key("minecraft:arrow"), magnet: r.item_key("metagear:meta_magnet"),
            worn: [(EquipmentSlot::Head, r.item_key("metagear:meta_helmet")), (EquipmentSlot::Chest, r.item_key("metagear:meta_chestplate")), (EquipmentSlot::Legs, r.item_key("metagear:meta_leggings")), (EquipmentSlot::Feet, r.item_key("metagear:meta_boots"))],
            sight: r.effect_key("minecraft:night_vision"), breath: r.effect_key("minecraft:water_breathing"), speed: r.effect_key("minecraft:speed"),
            cool: r.effect_key("minecraft:fire_resistance"), jump: r.effect_key("minecraft:jump_boost"), tough: r.effect_key("minecraft:resistance"), fed: r.effect_key("minecraft:saturation"),
        };
        let _ = KNOWN.set(known);
    }
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { *FLYING.lock().unwrap() = None; HOT.lock().unwrap().clear(); }
    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        let (HostSide::Server(host), Some(known)) = (host, KNOWN.get()) else { return };
        let time = host.level(host.dimension()).map_or(0, |l| l.game_time(&*host).unwrap_or(0));
        worn(host, event.player, known, time % 20 == 0);
        if time % 5 == 0 { pull(host, event.player, known); }
        if time % 4 == 1 && has(&*host, event.player, "bee") { friend(host, event.player); }
    }
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let Some(known) = KNOWN.get() else { return Flow::Continue };
        if event.cancelled { return Flow::Continue; }
        let Some(player) = host.players().acting_player() else { return Flow::Continue };
        let entity = player.entity();
        let held = host.living(entity).and_then(|l| l.hand_item(&*host, Hand::Main));
        if let (Some(s), Some(level)) = (&held, player.level(&*host)) { if modules(s).iter().any(|m| m == "smelt") { learn(host, level, event.pos, s); } }
        if DIGGING.load(Relaxed) { return Flow::Continue; }
        let Some(held) = held.filter(|s| (s.item() == known.drill || s.item() == known.hammer) && !off(s)) else { return Flow::Continue };
        let wide = if held.item() == known.hammer { 5 } else { 3 };
        if entity.is_shift_key_down(&*host) == Some(true) { return Flow::Continue; }
        let (Some(level), Some(look)) = (player.level(&*host), entity.view_vector(&*host)) else { return Flow::Continue };
        let hard = |host: &dyn ServerHost, state| f64::from(host.block_states().destroy_speed(state).unwrap_or(-1.0));
        let first = hard(host, event.state);
        // The square lies across the way the player looks.
        let size = look.map(|v| f64::from(v).abs());
        let through = if size[1] > size[0].max(size[2]) { 1 } else if size[0] > size[2] { 0 } else { 2 };
        let (a, b) = match through { 0 => (1, 2), 1 => (0, 2), _ => (0, 1) };
        DIGGING.store(true, Relaxed);
        for i in 0..wide * wide {
            if i == wide * wide / 2 { continue; }
            let mut at = event.pos;
            at[a] += i / wide - wide / 2;
            at[b] += i % wide - wide / 2;
            let Some(state) = level.block_state(&*host, at) else { continue };
            let h = hard(host, state);
            // Machines, chests and much harder blocks stay.
            if h < 0.0 || h > (first * 4.0).max(2.0) || state.block().id(&*host).to_string() == "minecraft:air" || host.block_entity(level, at).is_some() { continue; }
            player.destroy_block(host, at, true);
        }
        DIGGING.store(false, Relaxed);
        Flow::Continue
    }
    /// The Meta Bow needs no arrows, is drawn twice as fast and shoots harder.
    fn living_get_projectile(&self, _: HostSide, event: &mut LivingGetProjectileEvent<'_>) {
        if event.projectile.is_some() || KNOWN.get().is_none_or(|k| event.weapon.item() != k.bow) { return; }
        *event.projectile = KNOWN.get().and_then(|k| ItemStack::new(k.arrow, 1));
    }
    fn arrow_loose(&self, _: &mut dyn ServerHost, event: &mut ArrowLooseEvent<'_>) -> Flow {
        if KNOWN.get().is_some_and(|k| event.stack.item() == k.bow) { event.charge = event.charge.saturating_mul(2 + modules(event.stack).iter().filter(|m| *m == "speed").count() as i32); }
        Flow::Continue
    }
    fn entity_shoot_bow(&self, host: &mut dyn ServerHost, event: &mut EntityShootBowEvent<'_>) {
        let (Some(known), Some(player)) = (KNOWN.get(), host.players().server_players().into_iter().find(|p| p.uuid() == event.player)) else { return };
        let Some(living) = host.living(player.entity()) else { return };
        if ![Hand::Main, Hand::Off].iter().any(|h| living.hand_item(&*host, *h).is_some_and(|s| s.item() == known.bow)) { return; }
        let Some(arrow) = host.entity(event.projectile).and_then(|e| host.projectile(e)) else { return };
        arrow.set_base_damage(host, 5.0);
        let _ = arrow.set_pierce_level(host, 2);
        arrow.set_pickup(host, ArrowPickup::CreativeOnly);
    }
    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        if !event.tool.is_some_and(|t| modules(t).iter().any(|m| m == "smelt")) { return Flow::Continue; }
        let hot = HOT.lock().unwrap();
        for drop in event.drops.iter_mut() {
            let Some((_, (out, each))) = hot.iter().find(|(from, _)| *from == drop.stack.item()) else { continue };
            if let Some(s) = ItemStack::new(*out, (drop.stack.count() * each).min(64)) { drop.stack = s; }
        }
        Flow::Continue
    }
}
