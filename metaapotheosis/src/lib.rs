//! MetaApotheosis: machines for the gear and gems of Apotheosis, whose data it reads and writes in
//! that mod's own format. Without Apotheosis the blocks stand still.
mod base;
mod gear;
mod kit;
mod screen;
mod view;
mod work;

use base::*;
use mod_api::*;
use work::*;

pub const ID: &str = "metaapotheosis";
const DROPS: [(&str, &str); 1] = [("cards", SPEED)];
const BLOCKS: [&str; 5] = ["relic_vault", "meta_salvager", "meta_reforger", "gem_loom", "boss_altar"];

struct Home;
#[horizon_part]
impl BlockEntityPart for Home {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        if !due(event.pos, 10) { return; }
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(kind) = kind_at(&block_at(host, level, event.pos)) else { return };
        here(host.dimension(), event.pos);
        if known(&*host, gear::DUST) { turn(host, level, event.pos, kind); }
    }
    fn pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) { fall(level, event); }
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> { shown(event.level, event.pos) }
    fn block_entity_view_distance(&self, _: &dyn ClientHost, event: &mut BlockEntityViewDistanceEvent<'_>) { event.distance = 32.0; }
    fn block_entity_render_bounding_box(&self, _: &dyn ClientHost, event: &mut BlockEntityRenderBoundingBoxEvent<'_>) { *event.bounds = [-0.5, 0.0, -0.5, 1.5, 2.5, 1.5]; }
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let data = event.entity.data_view();
        let tag = data.nbt();
        let Some(kind) = kind_at(event.block) else { return };
        let items = match tag.get(&"items".into()) { Some(Tag::String(s)) => s.to_string_lossy(), _ => return };
        let on = matches!(tag.get(&"on".into()), Some(Tag::Int(1)));
        let d = &mut *event.draw;
        let t = d.animation_time() as f32 + event.pos[0].wrapping_mul(17).rem_euclid(200) as f32;
        let mut hover = |item: &str, at: [f32; 3], turn: f32, size: f32| {
            let Some(stack) = Thing::new(item, 1).stack(host, 1) else { return };
            d.push();
            d.translate(at);
            d.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
            d.scale([size; 3]);
            let _ = d.item(&stack, ItemDisplayContext::Fixed, None, 0);
            d.pop();
        };
        let all: Vec<&str> = items.split(',').filter(|s| !s.is_empty()).collect();
        let bob = 0.04 * (t * 0.08).sin();
        match kind {
            Kind::Relics => for (i, item) in all.iter().enumerate() {
                let a = t * 0.03 + i as f32 * std::f32::consts::TAU / all.len() as f32;
                let r = if all.len() > 1 { 0.3 } else { 0.0 };
                hover(item, [0.5 + r * a.cos(), 1.27 + 0.05 * (t * 0.07 + i as f32 * 2.0).sin(), 0.5 + r * a.sin()], -a.to_degrees() + 90.0, 0.4);
            },
            // Two equal gems circle ever closer, then they are one.
            Kind::Loom => if let Some(item) = all.first() {
                let near = if on { 1.0 - (t % 60.0) / 60.0 } else { 1.0 };
                let a = t * if on { 0.16 } else { 0.03 };
                for s in [0.0, std::f32::consts::PI] { hover(item, [0.5 + 0.28 * near * (a + s).cos(), 1.28 + bob, 0.5 + 0.28 * near * (a + s).sin()], t * 3.0, 0.4); }
            },
            Kind::Reforger | Kind::Salvager => if let Some(item) = all.first() {
                let shake = if on { 0.02 * (t * 2.3).sin() } else { 0.0 };
                let low = if on && kind == Kind::Salvager { -0.12 * ((t * 0.16).sin() * 0.5 + 0.5) } else { bob };
                hover(item, [0.5 + shake, 1.32 + low, 0.5 - shake], t * if on { 6.0 } else { 1.5 }, 0.55);
            },
            Kind::Altar => if let Some(item) = all.first() { hover(item, [0.5, 1.12 + bob + if on { 0.25 + 0.1 * (t * 0.5).sin() } else { 0.0 }, 0.5], t * if on { 22.0 } else { 2.0 }, if on { 0.65 } else { 0.5 }); },
        }
    }
}
#[horizon_part]
impl BlockPart for Home {
    fn state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> { turned(level, event) }
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        screen::open(event.click.player, host.dimension(), event.click.pos);
        Some(InteractionResult::Success)
    }
}
struct About(&'static str);
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(text) = host.translate(&format!("metaapotheosis.about.{}", self.0)) { event.lines.push((Text::literal(text), 0xFF9A_A6B4)); }
    }
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if self.0 != "creative_gem" { return None; }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = player(host, event.player)?;
        let living = host.living(player.entity())?;
        let hands = [Hand::Off, Hand::Main];
        for hand in hands {
            let Some(stack) = living.hand_item(&*host, hand) else { continue };
            let mut t = Thing::of(&*host, &stack);
            if t.id == gear::CREATIVE { continue; }
            match gear::crown(&mut t) {
                Ok(()) => {
                    let stack = t.stack(&*host, t.n);
                    if living.set_hand_item(host, hand, stack) == Ok(true) { hint(host, player, "gem.done"); let _ = player.play_sound(host, "minecraft:block.beacon.power_select", SoundSource::Players, 1.0, 1.4); }
                }
                Err(why) => hint(host, player, why),
            }
            return Some(InteractionResult::Success);
        }
        hint(host, player, "gem.none");
        Some(InteractionResult::Success)
    }
}
/// The Relic Vault as other mods see it: everything goes in where there is room, everything comes out.
struct Shelf(Pos);
impl ResourceHandler<ItemResource> for Shelf {
    fn size(&self, _: &mut dyn ServerHost) -> usize { ROOM }
    fn resource(&self, host: &mut dyn ServerHost, i: usize) -> Option<ItemResource> { let t = kept(host, self.0).slot(i).clone(); if t.empty() { None } else { t.stack(&*host, 1).map(|s| ItemResource::of(&s)) } }
    fn amount(&self, host: &mut dyn ServerHost, i: usize) -> u32 { told(kept(host, self.0).slot(i).n) }
    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &ItemResource) -> u32 { 64 }
    fn is_valid(&self, host: &mut dyn ServerHost, _: usize, r: &ItemResource) -> bool { gear::relic(&Thing::of(&*host, r.as_stack())) }
    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, i: usize, r: &ItemResource, n: u32) -> u32 {
        let t = Thing { n: i64::from(n), ..Thing::of(&*host, r.as_stack()) };
        if i >= ROOM || !gear::relic(&t) { return 0; }
        let most = i64::from(host.max_stack_size(r.item()).unwrap_or(1));
        change(host, self.0, |k| told(t.n - k.put(i..i + 1, &t, most)))
    }
    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, i: usize, r: &ItemResource, n: u32) -> u32 {
        let t = Thing::of(&*host, r.as_stack());
        change(host, self.0, |k| if k.slot(i).same(&t) { told(k.take(i, i64::from(n)).n) } else { 0 })
    }
}

#[derive(Default)]
struct Relics;
#[horizon_mod]
impl Hooks for Relics {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        screen::join(r);
        for id in BLOCKS {
            let entity = r.block_entity_type(id).blocks(&[id]).build();
            let _ = r.block_entity_part(&entity, Home);
            let block = r.block_key(&format!("metaapotheosis:{id}"));
            let kind = kind_at(&format!("metaapotheosis:{id}")).unwrap_or(Kind::Altar);
            r.block_capability(&ITEMS, &block, move |_, at, _, _| {
                let slots = |ins, outs, takes| Some(Box::new(Slots { pos: at.pos, ins, outs, each: 64, takes }) as Box<dyn ResourceHandler<ItemResource>>);
                match kind {
                    Kind::Relics => Some(Box::new(Shelf(at.pos)) as Box<dyn ResourceHandler<ItemResource>>),
                    Kind::Salvager => slots(IN, OUT, gear::relic),
                    Kind::Loom => slots(IN, OUT, |t| gear::gem(t).is_some()),
                    Kind::Reforger => slots(STOCK, 0..0, |t| t.id == gear::DUST || gear::MATERIAL.contains(&t.id.as_str())),
                    Kind::Altar => slots(STOCK, 0..0, |t| t.id == gear::DUST),
                }
            });
        }
        for id in BLOCKS.into_iter().chain(["creative_gem"]) { let item = r.item_key(&format!("metaapotheosis:{id}")); r.item_part(item, About(id)); }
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
        let HostSide::Client(host) = host else { return Flow::Continue };
        let id = host.level(host.dimension()).and_then(|l| l.block(host, event.click.pos)).map(|b| b.id(host).to_string()).unwrap_or_default();
        if event.phase != UsePhase::Block || kind_at(&id).is_none() { return Flow::Continue; }
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }
    fn toast_add(&self, host: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        if matches!(event.kind, ToastKind::Advancement | ToastKind::Recipe) && host.mod_screen() == Some(ID) { Flow::Cancel } else { Flow::Continue }
    }
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) { screen::client_tick(host); }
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
