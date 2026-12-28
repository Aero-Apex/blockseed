//! MetaAE2: vaults that hold many kinds of items in one block, and machines that work for them.
//! AE2 reads a vault through a storage bus, like any other storage.
mod kit;
mod machines;
mod net;
mod recipes;
mod store;
mod ui;

use machines::*;
use mod_api::*;
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::Ordering;
use store::*;

const ID: &str = "metaae2";
static ASK: OnceLock<ToServer<net::Ask>> = OnceLock::new();
/// The open screen, and what the server said since the last tick.
static SCREEN: Mutex<Option<ui::Screen>> = Mutex::new(None);
static NEWS: Mutex<Option<net::View>> = Mutex::new(None);
fn with(host: &dyn ClientHost, run: impl FnOnce(&mut ui::Screen)) -> Flow {
    if host.mod_screen() != Some(ID) { return Flow::Continue; }
    let mut screen = SCREEN.lock().unwrap();
    let Some(screen) = screen.as_mut() else { return Flow::Continue };
    run(screen);
    Flow::Cancel
}
/// Opens a block's screen for the player who clicked it.
fn click(host: &mut dyn ServerHost, event: &UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
    net::open(event.click.player, host.dimension(), event.click.pos, false);
    Some(InteractionResult::Success)
}
/// Puts a card into a machine, or a bigger vault in a smaller one's place.
fn use_held(host: &mut dyn ServerHost, event: &UseItemOnEvent<'_>, machine: bool, tier: usize) -> Option<InteractionResult> {
    let (pos, stack) = (event.click.pos, event.click.stack?);
    let id = stack.item().id(&*host).to_string();
    let id = id.strip_prefix("metaae2:")?;
    let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.click.player)?;
    let level = host.level(host.dimension())?;
    let at = pos.map(|v| f64::from(v) + 0.5);
    if !machine && id == "remote" {
        // The remote remembers this vault.
        let mut linked = stack.clone();
        let place: Compound = [("dim".into(), Tag::String(host.dimension().into())), ("x".into(), Tag::Int(pos[0])), ("y".into(), Tag::Int(pos[1])), ("z".into(), Tag::Int(pos[2]))].into();
        let data: Compound = [("metaae2".into(), Tag::Compound(place))].into();
        linked.apply_components(&[(DATA.into(), Tag::Compound(data)), ("minecraft:enchantment_glint_override".into(), Tag::Byte(1))].into()).ok()?;
        let (slot, _) = player.inventory_slots(host)?.into_iter().find(|(_, s)| s == stack)?;
        player.set_inventory_slot(host, slot, Some(linked)).ok()?;
        let _ = player.action_bar(host, Text::translate("metaae2.linked.remote", vec![]));
        level.play_sound(host, "minecraft:block.amethyst_block.chime", at, SoundSource::Blocks, 1.0, 1.6);
        return Some(InteractionResult::Success);
    }
    if machine && id == "speed_card" {
        let mut set = (*setup(host, pos)).clone();
        if set.cards >= CARDS || !net::pay(host, player, stack.item()) { return None; }
        set.cards += 1;
        set_up(host, pos, set);
        level.play_sound(host, "minecraft:block.amethyst_block.chime", at, SoundSource::Blocks, 1.0, 1.4);
        return Some(InteractionResult::Success);
    }
    let bigger = TIERS.iter().position(|t| t.id == id).filter(|t| !machine && *t > tier)?;
    // A filled vault is put down beside it instead: its things mustn't be lost.
    if stack.components().is_some_and(|c| c.as_nbt().get(&DATA.into()).is_some()) { return None; }
    let block = host.block_key(&format!("metaae2:{id}"))?;
    let facing = level.block_property(host, pos, "facing")?;
    let state = BlockState::of(&host.block_states(), block, &[]).ok()?.with(&host.block_states(), "facing", &facing).ok()?;
    if !net::pay(host, player, stack.item()) { return None; }
    let held = stock(host, pos);
    // Emptied first, so that the old block drops itself and nothing else.
    keep(host, pos, Arc::default());
    let done = level.set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).unwrap_or(false);
    keep(host, pos, held);
    if done { seen(host.dimension(), pos, bigger); level.play_sound(host, "minecraft:block.beacon.power_select", at, SoundSource::Blocks, 0.8, 1.2); }
    Some(InteractionResult::Success)
}

const DATA: &str = "minecraft:custom_data";

fn turned(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>, all: bool) -> Option<Option<BlockState>> {
    let c = event.context;
    let way = if all && c.pitch > 55.0 { "up" } else if all && c.pitch < -55.0 { "down" } else {
        ["north", "east", "south", "west"][((c.yaw / 90.0).round() as i32).rem_euclid(4) as usize]
    };
    Some(Some(level.state_with_property(event.state, "facing", way)?))
}

/// Vaults another mod built over. Blockseed puts the block back, and it takes in what it dropped.
static BURIED: Mutex<Vec<(LevelDimension, [i32; 3], i64)>> = Mutex::new(Vec::new());
/// At the start of a tick, before a hopper beside the vault can swallow what it dropped.
fn dig_out(host: &mut dyn ServerHost) {
    let buried = std::mem::take(&mut *BURIED.lock().unwrap());
    if buried.is_empty() { return; }
    let mut left = vec![];
    for (dim, pos, at) in buried {
        let name = match &dim { LevelDimension::Overworld => "minecraft:overworld".to_owned(), LevelDimension::Nether => "minecraft:the_nether".to_owned(), LevelDimension::End => "minecraft:the_end".to_owned(), LevelDimension::Custom(key) => key.to_string() };
        let Some(level) = host.level(&name) else { continue };
        if !net::is_vault(host, level, pos) { if now() - at < 100 { left.push((dim, pos, at)); } continue; }
        let mid = pos.map(|v| f64::from(v) + 0.5);
        for entity in level.entities_in(host, mid.map(|v| v - 3.0), mid.map(|v| v + 3.0)).unwrap_or_default() {
            let Some(stack) = host.item_entity(entity).and_then(|i| i.stack(&*host)) else { continue };
            let Some(Tag::List(_)) = kept(&stack).as_ref().and_then(|d| d.get(&"items".into())) else { continue };
            if stock(host, pos).is_empty() && keep(host, pos, Arc::new(Stock::load(&kept(&stack).unwrap_or_default()))) { entity.discard(host); break; }
        }
    }
    BURIED.lock().unwrap().append(&mut left);
}

struct Vault(usize, ItemKey);
#[horizon_part]
impl BlockEntityPart for Vault {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        if (now() + i64::from(event.pos[0])).rem_euclid(10) == 0 { seen(host.dimension(), event.pos, self.0); tidy(host, event.pos); }
    }
    fn pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let held = STOCK.get_existing(level, Holder::BlockEntity(pos)).ok().flatten().unwrap_or_default();
        let mut stack = ItemStack::of(self.1);
        if !held.is_empty() {
            if let Ok(saved) = held.save() {
                let data: Compound = [("metaae2".into(), Tag::Compound(saved))].into();
                let _ = stack.apply_components(&[(DATA.into(), Tag::Compound(data))].into());
            }
        }
        event.drops.push(stack);
    }
}
#[horizon_part]
impl BlockPart for Vault {
    fn state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> { turned(level, event, false) }
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> { click(host, event) }
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> { use_held(host, event, false, self.0) }
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(data) = event.stack.and_then(|s| s.components()).and_then(|c| c.as_nbt().get(&DATA.into()).cloned()) else { return };
        if let Tag::Compound(data) = data {
            if let Some(Tag::Compound(stock)) = data.get(&"metaae2".into()) { keep(host, event.pos, Arc::new(Stock::load(stock))); }
        }
    }
}

struct Machine(Work, ItemKey);
#[horizon_part]
impl BlockEntityPart for Machine {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        if self.0 == Work::Crafter { WANTED.store(now(), Ordering::Relaxed); }
        turn(host, self.0, event.pos);
    }
    /// Its speed cards come out with it.
    fn pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        let cards = SETUP.get_existing(level, Holder::BlockEntity([event.pos.x, event.pos.y, event.pos.z])).ok().flatten().map_or(0, |s| s.cards);
        if let Some(stack) = ItemStack::new(self.1, u32::from(cards)).filter(|_| cards > 0) { event.drops.push(stack); }
    }
}
#[horizon_part]
impl BlockPart for Machine {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> { click(host, event) }
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> { use_held(host, event, true, 0) }
    fn state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> { turned(level, event, matches!(self.0, Work::Miner | Work::Port)) }
}
/// What an item says about itself.
struct About(&'static str);
fn kept(stack: &ItemStack) -> Option<Compound> {
    let Some(Tag::Compound(data)) = stack.components()?.as_nbt().get(&DATA.into()).cloned() else { return None };
    match data.get(&"metaae2".into()) { Some(Tag::Compound(c)) => Some(c.clone()), _ => None }
}
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let say = |key: &str| host.translate(key).unwrap_or_default();
        let mut lines = vec![(say(&format!("metaae2.about.{}", self.0)), 0xFF9A_A6B4u32)];
        if let Some(data) = kept(event.stack) {
            if let Some(Tag::List(items)) = data.get(&"items".into()) { lines.push((say("metaae2.holds").replace("%s", &items.len().to_string()), 0xFFFF_E08A)); }
            if let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) = (data.get(&"x".into()), data.get(&"y".into()), data.get(&"z".into())) { lines.push((say("metaae2.at").replace("%s", &format!("{x} {y} {z}")), 0xFFA6_8CFF)); }
        }
        for (text, color) in lines { if !text.is_empty() { event.lines.push((Text::literal(text), color)); } }
    }
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if self.0 != "remote" { return None; }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.player)?;
        let place = kept(event.stack).and_then(|d| match (d.get(&"dim".into()), d.get(&"x".into()), d.get(&"y".into()), d.get(&"z".into())) {
            (Some(Tag::String(dim)), Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) => Some((dim.to_string_lossy(), [*x, *y, *z])),
            _ => None,
        });
        let Some((dim, pos)) = place else { let _ = player.action_bar(host, Text::translate("metaae2.unlinked.remote", vec![])); return Some(InteractionResult::Success) };
        let there = host.level(&dim).filter(|l| l.is_loaded(host, pos) && net::is_vault(host, *l, pos));
        match there {
            Some(level) => net::open(event.player, level.dimension_id(), pos, true),
            None => { let _ = player.action_bar(host, Text::translate("metaae2.far.remote", vec![])); }
        }
        Some(InteractionResult::Success)
    }
}
/// When a crafter last ticked: recipes are only read while one is there.
static WANTED: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(i64::MIN / 2);

#[derive(Default)]
struct Meta;
#[horizon_mod]
impl Hooks for Meta {
    /// Pop-ups would cover the corner of an open vault.
    fn toast_add(&self, _: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        if matches!(event.kind, ToastKind::Advancement | ToastKind::Recipe) && SCREEN.lock().unwrap().is_some() { Flow::Cancel } else { Flow::Continue }
    }
    /// The clicking player's game can't know that these blocks answer a click. Without this it shows the held block as placed.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let HostSide::Client(host) = host else { return Flow::Continue };
        if event.phase != UsePhase::Block || event.click.hand != Hand::Main { return Flow::Continue; }
        let id = host.level(host.dimension()).and_then(|l| l.block(host, event.click.pos)).map(|b| b.id(host).to_string());
        if !id.is_some_and(|id| id.strip_prefix("metaae2:").is_some_and(|id| TIERS.iter().any(|t| t.id == id) || WORKS.iter().any(|w| w.1 == id))) { return Flow::Continue; }
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let mut payloads = r.payload_handlers();
        let mut p = payloads.registrar("1");
        let _ = net::VIEW.set(p.play_to_client_typed::<net::View>(PayloadId("metaae2:view".into()), |view, _| {
            let mut news = NEWS.lock().unwrap();
            // The mark that opens the screen isn't overtaken by the next news.
            let open = view.open || news.as_ref().is_some_and(|n| n.open);
            *news = Some(net::View { open, ..view });
            Ok(())
        }));
        let _ = ASK.set(p.play_to_server_typed::<net::Ask>(PayloadId("metaae2:ask".into()), |ask, cx| {
            net::asked(cx.player().map_err(|e| format!("{e:?}"))?.uuid(), ask);
            Ok(())
        }));
        for (tier, t) in TIERS.iter().enumerate() {
            let kind = r.block_entity_type(t.id).blocks(&[t.id]).build();
            let item = r.item_key(&format!("metaae2:{}", t.id));
            let _ = r.block_entity_part(&kind, Vault(tier, item));
            let block = r.block_key(&format!("metaae2:{}", t.id));
            r.block_capability(&ITEMS, &block, move |_, at, _, _| Some(Box::new(Shelf { pos: at.pos, tier }) as Box<dyn ResourceHandler<ItemResource>>));
        }
        for id in ["vault_1", "vault_2", "vault_3", "vault_4", "creative_items", "miner", "crafter", "grower", "collector", "port", "speed_card", "remote", "meta_crystal"] {
            let item = r.item_key(&format!("metaae2:{id}"));
            r.item_part(item, About(id));
        }
        for (work, id) in WORKS {
            let kind = r.block_entity_type(id).blocks(&[id]).build();
            let _ = { let card = r.item_key("metaae2:speed_card"); r.block_entity_part(&kind, Machine(work, card)) };
        }
    }
    fn block_changed_by(&self, _: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) {
        if matches!(event.cause, BlockChangeCause::Mod { id } if id == "apotheosis") && event.old_block_entity.is_some() { BURIED.lock().unwrap().push((event.dimension.clone(), [event.pos.x, event.pos.y, event.pos.z], now())); }
    }
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { forget(); recipes::reset(); }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) { dig_out(host); }
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) { return; }
        let t = NOW.fetch_add(1, Ordering::Relaxed);
        if t - WANTED.load(Ordering::Relaxed) < 40 && recipes::ready() < 1.0 { recipes::read_on(host); }
        net::tick(host);
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) { net::leave(event.player); }

    // --- the player's side ---
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let news = NEWS.lock().unwrap().take();
        let mut screen = SCREEN.lock().unwrap();
        if host.local_player().is_none() { *screen = None; return; }
        let mut open = false;
        if let Some(view) = news {
            if view.kind == net::CLOSED { if let Some(s) = screen.as_mut() { s.close = true; } }
            else if view.open { *screen = Some(ui::Screen::new(view)); open = true; }
            else if let Some(s) = screen.as_mut() { s.view = view; }
        }
        let (mut asks, mut close) = (vec![], false);
        if let Some(s) = screen.as_mut() { asks = std::mem::take(&mut s.asks); close = s.close; }
        let shown = host.mod_screen() == Some(ID);
        // Closed by Escape or by the game: the server needn't go on telling.
        if screen.is_some() && !open && (close || !shown) { asks.push(net::Ask { what: net::ask::CLOSE, ..Default::default() }); *screen = None; }
        drop(screen);
        if open { host.mod_screen_open(ID); } else if close && shown { host.mod_screen_close(ID); }
        if let Some(to) = ASK.get() { for ask in asks { let _ = to.send(host, &ask); } }
    }
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let mouse = event.screen.mouse;
        with(host, |s| s.draw(&mut *event.draw, host, mouse));
    }
    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        let (at, button, modifiers) = (event.screen.mouse, event.button, event.modifiers);
        with(host, |s| s.pressed(host, at, button, modifiers))
    }
    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        let by = event.scroll[1] as f32;
        with(host, |s| s.scrolled(by))
    }
    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        let mut used = false;
        let flow = with(host, |s| used = s.key(event.key));
        if used { flow } else { Flow::Continue }
    }
    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        let c = event.c;
        with(host, |s| s.typed(c))
    }
}
