//! MetaBees: bees that collect resources. One diamond in a hive's Nectar Slot, and Diamond Bees fly
//! to it again and again. Bees at work are drawn by their hive; wild ones are creatures.
mod base;
mod bees;
mod hive;
mod kit;
mod label;
mod model;
mod route;
mod screen;
mod view;
mod wild;

use base::*;
use bees::BEES;
use hive::*;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const ID: &str = "metabees";
const DROPS: [(&str, &str); 1] = [("cards", SPEED)];
/// Nests that were broken: where, which bee, how many fly away.
static FREED: Mutex<Vec<(Pos, usize, i64)>> = Mutex::new(Vec::new());

fn word(tag: &Compound, key: &str) -> String { match tag.get(&key.into()) { Some(Tag::String(s)) => s.to_string_lossy(), _ => String::new() } }
fn int(tag: &Compound, key: &str) -> i32 { match tag.get(&key.into()) { Some(Tag::Int(n)) => *n, _ => 0 } }
fn ahead(host: &dyn ClientHost, pos: Pos) -> [f32; 3] {
    match host.level(host.dimension()).and_then(|l| l.block_property(host, pos, "facing")).as_deref() { Some("south") => [0.0, 0.0, 1.0], Some("west") => [-1.0, 0.0, 0.0], Some("east") => [1.0, 0.0, 0.0], _ => [0.0, 0.0, -1.0] }
}
struct Home;
#[horizon_part]
impl BlockEntityPart for Home {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        // Every turn is a multiple of ten ticks: most ticks end here.
        if !due(event.pos, 10) { return; }
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(kind) = kind_of(&block_at(host, level, event.pos)) else { return };
        here(host.dimension(), event.pos);
        turn(host, level, event.pos, kind);
    }
    fn pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if let Some(Kind::Nest(bee)) = kind_of(event.entity.id()) {
            if level.is_client_side() { return; }
            let k = KEPT.get_existing(level, Holder::BlockEntity(pos)).ok().flatten().unwrap_or_default();
            FREED.lock().unwrap().push((pos, bee, if k.num("made") == 0 { 2 } else { k.num("bees") }));
            return;
        }
        fall(level, event);
    }
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> { shown(event.level, event.pos) }
    fn block_entity_view_distance(&self, _: &dyn ClientHost, event: &mut BlockEntityViewDistanceEvent<'_>) { event.distance = 32.0; }
    fn block_entity_render_bounding_box(&self, _: &dyn ClientHost, event: &mut BlockEntityRenderBoundingBoxEvent<'_>) { *event.bounds = [-8.0, -5.0, -8.0, 9.0, 8.0, 9.0]; }
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let data = event.entity.data_view();
        let tag = data.nbt();
        let Some(kind) = kind_of(event.block) else { return };
        let d = &mut *event.draw;
        let t = d.animation_time() as f32;
        let names = word(tag, "bees");
        let on = int(tag, "on");
        let pos = event.pos;
        let seed = (pos[0].wrapping_mul(7919) ^ pos[1].wrapping_mul(104_729) ^ pos[2].wrapping_mul(1_299_709)) as u32;
        let out = ahead(host, pos);
        match kind {
            Kind::Bench => {
                // The two parents sit face to face; when they get along they dance.
                for (i, id) in names.split(',').enumerate() {
                    let Some(bee) = model::index(id) else { continue };
                    let turn = if on > 0 { t * 3.0 } else { 0.0 } + i as f32 * 180.0;
                    d.push();
                    d.translate([0.5, 1.28 + 0.05 * (t * 0.12 + i as f32 * 2.0).sin(), 0.5]);
                    d.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
                    d.translate([0.0, 0.0, -0.30]);
                    model::draw(d, bee, t + i as f32 * 5.0, false, 0.5);
                    d.pop();
                }
                float(host, d, &word(tag, "items"), [0.5, 1.25, 0.72], t, 0.3);
            }
            Kind::Hive { .. } => {
                let items = word(tag, "items");
                let goods: Vec<&str> = items.split(',').filter(|s| !s.is_empty()).collect();
                let near = int(tag, "to");
                // The nectar floats over the hive.
                let spot = |i: usize| -> [f32; 3] { let a = t * 0.02 + i as f32 * 2.09; let r = if goods.len() > 1 { 0.34 } else { 0.0 }; [0.5 + r * a.cos(), 1.5 + 0.04 * (t * 0.08 + i as f32).sin(), 0.5 + r * a.sin()] };
                for (i, item) in goods.iter().enumerate() { float(host, d, item, spot(i), t, 0.42); }
                // To a block of what they collect, or to the nectar over the hive.
                let goal = (near > 0).then(|| { let p = place(pos, near); std::array::from_fn(|i| p[i] - pos[i]) });
                let door = [0.5 + out[0] * 0.42, 0.42, 0.5 + out[2] * 0.42];
                for (i, id) in names.split(',').enumerate() {
                    let Some(bee) = model::index(id) else { continue };
                    if on & 1 << i.min(30) == 0 { continue; }
                    let Some((trip, u)) = model::trip(t, i as u32, seed) else { continue };
                    let Some(way) = way(host, pos, i, trip, t, out.map(|v| v as i32), goal) else { continue };
                    let end = way[way.len() - 1];
                    let lean = goal.map_or([0.0; 3], |g| std::array::from_fn(|k| (g[k] - end[k]) as f32 * 0.15));
                    let f = model::fly(u, door, out, &way, lean);
                    model::show(d, bee, t + i as f32 * 7.0, &f, if BEES[bee].group == 0 { 0.42 } else { 0.48 });
                    label::saw((pos, i), t, std::array::from_fn(|k| f64::from(pos[k]) + f64::from(f.at[k])), bee, goods.iter().find(|g| likes(bee, g)).unwrap_or(&""));
                }
            }
            Kind::Nest(_) => {}
            Kind::Press => {}
        }
    }
}
/// The way a bee takes on this trip. It looks again once a second, in case somebody builds there.
struct Way { trip: u32, goal: Option<Pos>, seen: f32, cells: Option<Arc<Vec<Pos>>> }
static WAYS: Mutex<Option<HashMap<(Pos, usize), Way>>> = Mutex::new(None);
fn way(host: &dyn ClientHost, pos: Pos, bee: usize, trip: u32, t: f32, out: Pos, goal: Option<Pos>) -> Option<Arc<Vec<Pos>>> {
    let level = host.level(host.dimension())?;
    let free = |c: Pos| { let p = route::plus(pos, c).map(f64::from); level.has_collisions(host, [p[0] + 0.05, p[1] + 0.05, p[2] + 0.05, p[0] + 0.95, p[1] + 0.95, p[2] + 0.95]) == Some(false) };
    let mut ways = WAYS.lock().unwrap();
    let ways = ways.get_or_insert_default();
    if ways.len() > 2000 { ways.clear(); }
    let w = ways.entry((pos, bee)).or_insert(Way { trip: trip.wrapping_add(1), goal, seen: t, cells: None });
    let old = (t - w.seen).abs() > 20.0;
    if w.trip == trip && w.goal == goal && !(old && w.cells.as_ref().is_none_or(|c| c.iter().any(|c| !free(*c)))) { if old { w.seen = t; } return w.cells.clone(); }
    let ends: Vec<Pos> = match goal { Some(g) => route::SIDES.iter().map(|s| route::plus(g, *s)).collect(), None => vec![[0, 1, 0]] };
    let seed = trip.wrapping_mul(97) ^ (bee as u32) << 8 ^ (pos[0] * 31 + pos[2]) as u32;
    // Without a way there it dances at the door, and with a block right before the door it stays in.
    let cells = route::find(out, &ends, seed, free).or_else(|| free(out).then(|| vec![out])).map(Arc::new);
    *w = Way { trip, goal, seen: t, cells };
    w.cells.clone()
}
/// One item that hovers and turns.
fn float(host: &dyn ClientHost, d: &mut dyn BlockEntityDrawContext, item: &str, at: [f32; 3], t: f32, size: f32) {
    if item.is_empty() { return; }
    let Some(stack) = Thing::new(item, 1).stack(host, 1) else { return };
    d.push();
    d.translate(at);
    d.rotate_about([0.0, 1.0, 0.0], t * 2.0, [0.0; 3]);
    d.scale([size; 3]);
    let _ = d.item(&stack, ItemDisplayContext::Fixed, None, 0);
    d.pop();
}

#[horizon_part]
impl BlockPart for Home {
    fn state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> { turned(level, event) }
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let level = host.level(host.dimension())?;
        let kind = kind_of(&block_at(host, level, event.click.pos))?;
        if !matches!(kind, Kind::Nest(_)) { screen::open(event.click.player, host.dimension(), event.click.pos); return Some(InteractionResult::Success); }
        None
    }
}
/// Fills a jar with a bee.
fn catch(host: &mut dyn ServerHost, player: PlayerRef, bee: usize) -> bool {
    if !pay(host, player, JAR, 1) { return false; }
    give(host, player, &Thing::new(format!("metabees:{}_bee", BEES[bee].id), 1));
    let _ = player.action_bar(host, Text::translate("metabees.caught", vec![Text::translate(&format!("item.metabees.{}_bee", BEES[bee].id), vec![])]));
    let _ = player.play_sound(host, "minecraft:item.bottle.fill", SoundSource::Players, 0.8, 1.2);
    let _ = player.play_sound(host, "minecraft:entity.bee.pollinate", SoundSource::Players, 0.8, 1.3);
    true
}
fn wild(kind: &str) -> Option<usize> { if kind == "minecraft:bee" { return model::index("meadow"); } model::index(kind.strip_prefix("metabees:wild_")?.strip_suffix("_bee")?) }
struct About(String);
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let mut line = |text: String, color: u32| event.lines.push((Text::literal(text), color));
        let say = |key: &str, word: &str| host.translate(&format!("metabees.{key}")).unwrap_or_default().replace("%s", word);
        let name = |id: &str| Thing::new(id, 1).stack(host, 1).map(|s| host.hover_name(&s)).unwrap_or_default();
        if let Some(b) = bee_of(&self.0) {
            let look = &BEES[b];
            line(if look.makes == "any" { say("album.any", "") } else { say("bee.likes", &name(look.nectar[0])) }, 0xFF9A_A6B4);
            line(say(if look.group == 0 { "bee.rests" } else { "bee.never" }, ""), 0xFF9A_A6B4);
        } else if comb_of(&self.0).is_some() {
            if let Some(m) = made(&Thing::of(host, event.stack)) { line(say("comb.of", &format!("{} {}", m.n, name(&m.id))), 0xFF9A_A6B4); }
        } else if let Some(text) = host.translate(&format!("metabees.about.{}", self.0.trim_start_matches("metabees:"))) { line(text, 0xFF9A_A6B4); }
    }
    fn item_interact_mob(&self, host: HostSide, event: &mut ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
        if self.0 != JAR { return None; }
        let bee = wild(event.kind)?;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().acting_player()?;
        let entity = host.entity(event.entity as u32)?;
        if entity.is_alive(host) != Some(true) { return None; }
        // The bees of a trial or an island, and the Hive Queen, have to be fought.
        if entity.tags(host).unwrap_or_default().iter().any(|t| t.starts_with("blockseed.") || t.starts_with("apotheosis:boss")) { hint(host, player, "jar.fight"); return Some(InteractionResult::Success); }
        if !catch(host, player, bee) { return None; }
        wild::lost(host, entity);
        entity.discard(host);
        Some(InteractionResult::Success)
    }
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if self.0 != "metabees:bee_album" { return None; }
        if let HostSide::Server(host) = host { screen::open(event.player, host.dimension(), screen::HAND); }
        Some(InteractionResult::Success)
    }
}
struct Wild(usize);
impl EntityRenderer for Wild {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let turn = entity.living.as_ref().map_or(entity.yaw, |l| l.body_rot);
        let t = entity.age + (entity.id % 97) as f32 * 3.0;
        draw.push();
        draw.translate([0.0, 0.28 + 0.05 * (t * 0.15).sin(), 0.0]);
        draw.rotate_about([0.0, 1.0, 0.0], -turn, [0.0; 3]);
        model::draw(draw, self.0, t, false, 0.62);
        draw.pop();
        Ok(())
    }
}

#[derive(Default)]
struct Bees;
#[horizon_mod]
impl Hooks for Bees {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        screen::join(r);
        let nests: Vec<String> = BEES.iter().filter(|b| b.group < 2).map(|b| format!("{}_nest", b.id)).collect();
        for id in ["apiary", "meta_apiary", "honey_bench", "comb_press"].into_iter().chain(nests.iter().map(String::as_str)) {
            let entity = r.block_entity_type(id).blocks(&[id]).build();
            let _ = r.block_entity_part(&entity, Home);
            let block = r.block_key(&format!("metabees:{id}"));
            let Some(kind) = kind_of(&format!("metabees:{id}")) else { continue };
            let slots = match kind {
                Kind::Hive { .. } => Some((0..0, COMBS)),
                Kind::Press => Some((IN, OUT)),
                Kind::Bench => Some((HONEY..HONEY + 1, YOUNG..YOUNG + 1)),
                Kind::Nest(_) => None,
            };
            let takes: fn(&Thing) -> bool = if kind == Kind::Bench { |t| t.id == DROP } else { |t| comb_of(&t.id).is_some() };
            if let Some((ins, outs)) = slots { r.block_capability(&ITEMS, &block, move |_, at, _, _| Some(Box::new(Slots { pos: at.pos, ins: ins.clone(), outs: outs.clone(), each: 64, takes }) as Box<dyn ResourceHandler<ItemResource>>)); }
            let item = r.item_key(&format!("metabees:{id}"));
            r.item_part(item, About(format!("metabees:{id}")));
        }
        let mut items: Vec<String> = BEES.iter().flat_map(|b| [format!("{}_bee", b.id), format!("{}_comb", b.id)]).collect();
        items.extend(["bee_jar", "bee_album", "honey_drop", "swift_honey", "stone_honey", "ember_honey", "ender_honey", "tide_honey", "royal_honey"].map(String::from));
        for id in items { let id = format!("metabees:{id}"); let item = r.item_key(&id); r.item_part(item, About(id)); }
    }
    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut RegisterEntityRenderersEvent<'_>) {
        for (i, b) in BEES.iter().enumerate() { event.renderers.register(format!("metabees:wild_{}_bee", b.id), Arc::new(Wild(i))); }
    }
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { forget(); wild::forget(); }
    fn mob_died(&self, host: &mut dyn ServerHost, event: &mut MobDiedEvent<'_>) {
        if event.kind.starts_with("metabees:wild_") { if let Some(bee) = host.entity(event.entity) { wild::lost(host, bee); } }
    }
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if event.kind.starts_with("metabees:wild_") { if let Some(bee) = host.entity(event.entity as u32) { wild::hit(host, bee); } }
        Flow::Continue
    }
    /// A bee at work is no creature, so Jade shows what is behind it. Then its panel is ours.
    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer == label::JADE && label::draw(host, event.draw) { Flow::Cancel } else { Flow::Continue }
    }
    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) { settle(host, &DROPS, true); }
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) { screen::leave(event.player); }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) { return; }
        step();
        settle(host, &DROPS, false);
        let freed = std::mem::take(&mut *FREED.lock().unwrap());
        for (pos, bee, n) in freed {
            for dim in homes(pos).into_iter().chain((homes(pos).is_empty()).then_some("minecraft:overworld")) {
                let Some(level) = host.level(dim) else { continue };
                if kind_of(&block_at(host, level, pos)).is_some() { continue; }
                wild::homeless(host, level, pos, bee, n);
                break;
            }
        }
        wild::buzz(host);
        wild::hunt(host);
        if now() % 40 == 7 { for player in host.players().server_players() { view::notice(host, player); } }
        screen::tick(host, view::tell, view::obey);
    }
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        if event.click.hand != Hand::Main { return Flow::Continue; }
        let pos = event.click.pos;
        match host {
            HostSide::Client(host) => {
                let id = host.level(host.dimension()).and_then(|l| l.block(host, pos)).map(|b| b.id(host).to_string()).unwrap_or_default();
                let held = event.click.stack.map(|s| s.item().id(host).to_string()).unwrap_or_default();
                let ours = match kind_of(&id) { Some(Kind::Nest(_)) => held == JAR, Some(_) => true, None => false };
                if event.phase != UsePhase::Block || !ours { return Flow::Continue; }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            HostSide::Server(host) => {
                let Some(stack) = event.click.stack else { return Flow::Continue };
                let held = stack.item().id(&*host).to_string();
                let Some(level) = host.level(host.dimension()) else { return Flow::Continue };
                let Some(player) = player(host, event.click.player) else { return Flow::Continue };
                let there = kind_of(&block_at(host, level, pos));
                // A jar on a nest catches one of its bees.
                if let (Some(Kind::Nest(bee)), true) = (there, held == JAR) {
                    if event.phase != UsePhase::Block { return Flow::Continue; }
                    if kept(host, pos).num("bees") < 1 { hint(host, player, "nest.empty"); } else if catch(host, player, bee) { change(host, pos, |k| { k.add("bees", -1); }); }
                    *event.cancellation_result = InteractionResult::Success;
                    return Flow::Cancel;
                }
                // A jar with a bee lets it out on any other block.
                if let (None, Some(bee), true) = (there, bee_of(&held), event.phase == UsePhase::ItemAfterBlock) {
                    let Some(at) = room(host, level, pos, event.click.hit.face, 0.6, 0.6) else { hint(host, player, "jar.room"); *event.cancellation_result = InteractionResult::Success; return Flow::Cancel };
                    if level.spawn_mob(host, &format!("metabees:wild_{}_bee", BEES[bee].id), at, SpawnReason::Bucket).is_some() && pay(host, player, &held, 1) {
                        if player.is_creative(host) != Some(true) { give(host, player, &Thing::new(JAR, 1)); }
                        let _ = player.play_sound(host, "minecraft:block.beehive.exit", SoundSource::Players, 0.8, 1.1);
                    }
                    *event.cancellation_result = InteractionResult::Success;
                    return Flow::Cancel;
                }
                Flow::Continue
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
