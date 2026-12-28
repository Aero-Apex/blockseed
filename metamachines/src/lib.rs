//! MetaMachines: four machines in one 3 by 3 by 3 frame. The Bloom Engine makes plants grow, the
//! Ember Forge smelts, the Sky Quarry makes ores out of power and the Star Reactor makes the power.
mod base;
mod draw;
mod frame;
mod kit;
mod screen;
mod view;
mod work;

use base::*;
use mod_api::*;
use work::*;

pub const ID: &str = "metamachines";
const DROPS: [(&str, &str); 3] = [("cards", SPEED), ("range", RANGE), ("harvest", HARVEST)];

struct Core(&'static Kind);
#[horizon_part]
impl BlockEntityPart for Core {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        here(host.dimension(), event.pos);
        turn(host, level, event.pos, self.0);
    }
    fn pre_remove_side_effects(&self, level: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        fall(level, event);
        if !level.is_client_side() { frame::GONE.lock().unwrap().push([event.pos.x, event.pos.y, event.pos.z]); }
    }
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> { shown(event.level, event.pos) }
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let formed = host.level(host.dimension()).and_then(|l| l.block_property(host, event.pos, "formed")).as_deref() == Some("yes");
        if !formed { draw::ghosts(host, event.pos, event.draw); return; }
        let data = event.entity.data_view();
        let tag = data.nbt();
        let on = matches!(tag.get(&"on".into()), Some(Tag::Byte(1)));
        let full = match tag.get(&"full".into()) { Some(Tag::Int(n)) => *n as f32 / 100.0, _ => 0.0 };
        let item = match tag.get(&"shows".into()) { Some(Tag::String(s)) => Thing::new(s.to_string_lossy(), 1).stack(host, 1), _ => None };
        draw::heart(self.0.work, on, full, item.as_ref(), event.draw);
    }
    fn block_entity_render_bounding_box(&self, _: &dyn ClientHost, event: &mut BlockEntityRenderBoundingBoxEvent<'_>) { *event.bounds = [-1.0, 0.0, -1.0, 2.0, 3.0, 2.0]; }
}
#[horizon_part]
impl BlockPart for Core {
    fn state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> { turned(level, event) }
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        screen::open(event.click.player, host.dimension(), event.click.pos);
        Some(InteractionResult::Success)
    }
}
/// A part of the frame: a click on it opens the machine it belongs to.
struct Shell;
#[horizon_part]
impl BlockPart for Shell {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let level = host.level(host.dimension())?;
        let core = frame::core_of(host, level, event.click.pos)?;
        screen::open(event.click.player, host.dimension(), core);
        Some(InteractionResult::Success)
    }
}
struct About(&'static str);
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(text) = host.translate(&format!("metamachines.about.{}", self.0)) { event.lines.push((Text::literal(text), 0xFF9A_A6B4)); }
    }
}
fn items(kind: &'static Kind, pos: Pos) -> Slots {
    let ins = if matches!(kind.work, Work::Forge | Work::Star) { IN } else { 0..0 };
    let takes: fn(&Thing) -> bool = if kind.work == Work::Star { |t| burns(&t.id) > 0 } else { |_| true };
    Slots { pos, ins, outs: OUT, each: EACH, takes }
}

#[derive(Default)]
struct Machines;
#[horizon_mod]
impl Hooks for Machines {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        screen::join(r);
        for kind in &KINDS {
            let entity = r.block_entity_type(kind.id).blocks(&[kind.id]).build();
            let _ = r.block_entity_part(&entity, Core(kind));
            let block = r.block_key(&format!("metamachines:{}", kind.id));
            r.block_capability(&ITEMS, &block, move |_, at, _, _| Some(Box::new(items(kind, at.pos)) as Box<dyn ResourceHandler<ItemResource>>));
            if kind.holds > 0 { r.block_capability(&ENERGY, &block, move |_, at, _, _| Some(Box::new(Cell { pos: at.pos, most: kind.holds, gives: kind.work == Work::Star }) as Box<dyn EnergyHandler>)); }
        }
        // Cables and pipes reach a machine through every part of its frame.
        for part in frame::PARTS {
            let block = r.block_key(&format!("metamachines:{part}"));
            r.block_part(block, Shell);
            let of = |host: &mut dyn ServerHost, at: &BlockSide| -> Option<(Pos, &'static Kind)> {
                let level = host.level(host.dimension())?;
                let core = frame::core_of(host, level, at.pos)?;
                Some((core, kind_of(&block_at(host, level, core))?))
            };
            r.block_capability(&ENERGY, &block, move |host, at, _, _| { let (core, kind) = of(host, &at)?; if kind.holds < 1 { return None; } Some(Box::new(Cell { pos: core, most: kind.holds, gives: kind.work == Work::Star }) as Box<dyn EnergyHandler>) });
            r.block_capability(&ITEMS, &block, move |host, at, _, _| { let (core, kind) = of(host, &at)?; Some(Box::new(items(kind, core)) as Box<dyn ResourceHandler<ItemResource>>) });
        }
        for id in ["bloom_engine", "ember_forge", "sky_quarry", "star_reactor", "meta_frame", "meta_glass", "meta_lens", "range_card", "harvest_card"] {
            let item = r.item_key(&format!("metamachines:{id}"));
            r.item_part(item, About(id));
        }
    }
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { forget(); }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) { return; }
        step();
        frame::darken(host);
        settle(host, &DROPS, false);
        screen::tick(host, view::tell, view::obey);
    }
    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) { settle(host, &DROPS, true); }
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) { screen::leave(event.player); }
    /// The clicking player's game can't know that these blocks answer a click.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let HostSide::Client(host) = host else { return Flow::Continue };
        if event.phase != UsePhase::Block || event.click.hand != Hand::Main { return Flow::Continue; }
        let id = host.level(host.dimension()).and_then(|l| l.block(host, event.click.pos)).map(|b| b.id(host).to_string());
        if !id.is_some_and(|id| kind_of(&id).is_some()) { return Flow::Continue; }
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
