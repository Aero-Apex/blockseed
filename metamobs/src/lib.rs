//! MetaMobs: a Mob Net catches a creature, a Mob Cage shows it turning and gives what it drops. There
//! is no creature behind it, so a hall full of cages costs next to nothing.
mod base;
mod cage;
mod kit;
mod mobs;
mod model;
mod screen;
mod view;

use base::*;
use cage::*;
use mod_api::*;

pub const ID: &str = "metamobs";
const DROPS: [(&str, &str); 1] = [("cards", SPEED)];
const NEVER: [&str; 8] = ["minecraft:ender_dragon", "minecraft:wither", "minecraft:warden", "minecraft:elder_guardian", "minecraft:villager", "minecraft:wandering_trader", "minecraft:player", "minecraft:armor_stand"];

struct Home;
#[horizon_part]
impl BlockEntityPart for Home {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        if !due(event.pos, 20) { return; }
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(c) = cage(&block_at(host, level, event.pos)) else { return };
        here(host.dimension(), event.pos);
        turn(host, level, event.pos, c);
    }
    fn pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) { fall(level, event); }
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> { shown(event.level, event.pos) }
    fn block_entity_view_distance(&self, _: &dyn ClientHost, event: &mut BlockEntityViewDistanceEvent<'_>) { event.distance = 32.0; }
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let data = event.entity.data_view();
        let tag = data.nbt();
        let kinds = match tag.get(&"kinds".into()) { Some(Tag::String(s)) => s.to_string_lossy(), _ => return };
        let times: Vec<i32> = match tag.get(&"times".into()) { Some(Tag::List(l)) => l.iter().map(|t| if let Tag::Int(n) = t { *n } else { 0 }).collect(), _ => vec![] };
        let d = &mut *event.draw;
        let t = d.animation_time() as f32 + (event.pos[0].wrapping_mul(37) ^ event.pos[2].wrapping_mul(91)).rem_euclid(400) as f32;
        let all: Vec<&str> = kinds.split(',').collect();
        for (i, kind) in all.iter().enumerate() {
            let Some(mob) = model::index(kind) else { continue };
            // At the end of its round it starts, and is red for a moment.
            let time = times.get(i).copied().unwrap_or(0) as f32;
            let hurt = if time > 0.0 { let left = time - (t + i as f32 * 53.0) % time.max(24.0); if left < 9.0 { (left / 9.0 * std::f32::consts::PI).sin() } else { 0.0 } } else { 0.0 };
            let wool = match tag.get(&format!("wool{i}").as_str().into()) { Some(Tag::Int(n)) => *n as u32, _ => 0xFF_FFFF };
            let hop = 0.03 * hurt;
            if all.len() > 1 { let a = t * 0.35 + i as f32 * 90.0; let r = a.to_radians(); model::draw(d, mob, [0.5 + 0.24 * r.cos(), 0.14 + hop, 0.5 + 0.24 * r.sin()], [0.42, 0.64], -a, hurt, wool); }
            else { model::draw(d, mob, [0.5, 0.13 + hop, 0.5], [0.80, 0.72], t * 1.2, hurt, wool); }
        }
    }
}
#[horizon_part]
impl BlockPart for Home {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        screen::open(event.click.player, host.dimension(), event.click.pos);
        Some(InteractionResult::Success)
    }
}
struct About(&'static str);
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(h) = held(&Thing::of(host, event.stack)) {
            let name = host.translate(&format!("entity.{}", h.kind.replace(':', "."))).unwrap_or_else(|| h.kind.clone());
            let line = host.translate("metamobs.holds").unwrap_or_default().replace("%s", &name);
            event.lines.push((Text::literal(line), 0xFFFF_9AA5));
        }
        if let Some(text) = host.translate(&format!("metamobs.about.{}", self.0)) { event.lines.push((Text::literal(text), 0xFF9A_A6B4)); }
    }
    fn item_interact_mob(&self, host: HostSide, event: &mut ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
        if self.0 != "mob_net" { return None; }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().acting_player()?;
        let entity = host.entity(event.entity as u32)?;
        match catch(host, player, entity, event.kind) { Ok(()) => {} Err(why) => hint(host, player, why) }
        Some(InteractionResult::Success)
    }
}
fn catch(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, kind: &str) -> Result<(), &'static str> {
    if kind.starts_with("metabees:") { return Err("no.jar"); }
    if NEVER.contains(&kind) || entity.is_alive(host) != Some(true) { return Err("no.boss"); }
    if entity.tags(host).unwrap_or_default().iter().any(|t| t.starts_with("apotheosis:boss") || t.starts_with("blockseed.")) { return Err("no.boss"); }
    let nbt = entity.nbt(host).ok_or("no.boss")?;
    if nbt.get(&"Passengers".into()).is_some() { return Err("no.rider"); }
    let living = host.living(entity).ok_or("no.boss")?;
    if living.owner(host).is_some_and(|o| o != player.uuid()) { return Err("no.yours"); }
    let (hp, most) = (living.health(host).unwrap_or(1.0), living.max_health(host).unwrap_or(20.0));
    let wild = model::index(kind).is_none_or(|i| mobs::MOBS[i].wild);
    if wild && hp > most * 0.5 && player.is_creative(host) != Some(true) { return Err("no.strong"); }
    if !pay(host, player, NET, 1) { return Err("nothing"); }
    let at = entity.position(host).unwrap_or_default();
    let net = filled(kind, most, nbt, Text::literal(""));
    entity.discard(host);
    give(host, player, &net);
    let name = Text::translate(&format!("entity.{}", kind.replace(':', ".")), vec![]);
    let _ = player.action_bar(host, Text::translate("metamobs.caught", vec![name]));
    let _ = player.play_sound(host, "minecraft:item.lead.tied", SoundSource::Players, 1.0, 0.8);
    let _ = player.play_sound(host, "minecraft:item.armor.equip_leather", SoundSource::Players, 0.9, 1.2);
    if let Some(level) = player.level(host) { sparks(host, level, "minecraft:poof", [at[0], at[1] + 0.6, at[2]], 0.25, 12); }
    Ok(())
}

#[derive(Default)]
struct Mobs;
#[horizon_mod]
impl Hooks for Mobs {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        screen::join(r);
        for id in ["mob_cage", "creative_cage"] {
            let entity = r.block_entity_type(id).blocks(&[id]).build();
            let _ = r.block_entity_part(&entity, Home);
            let block = r.block_key(&format!("metamobs:{id}"));
            r.block_capability(&ITEMS, &block, move |_, at, _, _| Some(Box::new(Slots { pos: at.pos, ins: 0..0, outs: OUT, each: 64, takes: |_| false }) as Box<dyn ResourceHandler<ItemResource>>));
        }
        for id in ["mob_net", "full_net", "mob_cage", "creative_cage"] { let item = r.item_key(&format!("metamobs:{id}")); r.item_part(item, About(id)); }
    }
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { forget(); }
    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) { settle(host, &DROPS, true); }
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) { screen::leave(event.player); }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) { return; }
        step();
        settle(host, &DROPS, false);
        screen::tick(host, view::tell, view::obey);
    }
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let pos = event.click.pos;
        match host {
            HostSide::Client(host) => {
                let id = host.level(host.dimension()).and_then(|l| l.block(host, pos)).map(|b| b.id(host).to_string()).unwrap_or_default();
                if event.phase != UsePhase::Block || cage(&id).is_none() { return Flow::Continue; }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            HostSide::Server(host) => {
                let Some(stack) = event.click.stack else { return Flow::Continue };
                let net = Thing { n: 1, ..Thing::of(&*host, stack) };
                let Some(level) = host.level(host.dimension()) else { return Flow::Continue };
                if event.phase != UsePhase::ItemAfterBlock || net.id != FULL || cage(&block_at(host, level, pos)).is_some() { return Flow::Continue; }
                let Some(player) = player(host, event.click.player) else { return Flow::Continue };
                // Beside or on the block, never inside a wall.
                let (wide, high) = held(&net).and_then(|h| model::index(&h.kind)).map_or((0.9, 1.9), |i| (f64::from(mobs::MOBS[i].wide) / 16.0, f64::from(mobs::MOBS[i].high) / 16.0));
                let Some(at) = room(host, level, pos, event.click.hit.face, wide.clamp(0.3, 3.0), high.clamp(0.3, 3.0)) else { hint(host, player, "no.room"); *event.cancellation_result = InteractionResult::Success; return Flow::Cancel };
                // The net is emptied only when the creature really stands there.
                let slot = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(_, s)| { let t = Thing::of(&*host, s); t.same(&net) }).map(|(i, _)| i);
                if let Some(slot) = slot && free(host, player, level, &net, at) {
                    let empty = Thing::new(NET, 1).stack(&*host, 1);
                    let _ = player.set_inventory_slot(host, slot, empty);
                    let _ = player.play_sound(host, "minecraft:item.lead.untied", SoundSource::Players, 1.0, 1.0);
                }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
        }
    }
    fn toast_add(&self, host: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        if matches!(event.kind, ToastKind::Advancement | ToastKind::Recipe) && host.mod_screen() == Some(ID) { Flow::Cancel } else { Flow::Continue }
    }
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) { model::prepare(host); screen::client_tick(host); }
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let mouse = event.screen.mouse;
        screen::with(host, |s| s.draw(&mut *event.draw, host, mouse));
    }
    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        let (at, more) = (event.screen.mouse, event.modifiers & 1 != 0);
        screen::with(host, |s| s.pressed(host, at, more))
    }
    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        let by = event.scroll[1] as f32;
        screen::with(host, |s| s.scrolled(by))
    }
    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if event.key != "key.keyboard.e" { return Flow::Continue; }
        screen::with(host, |s| s.shut())
    }
}
