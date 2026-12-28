//! MetaSeeds: crops that grow metals and gems. The crops are data files; here are the Creative Seed
//! and the rule that bone meal doesn't work on them.
mod crops;

use crops::CROPS;
use mod_api::*;

const DATA: &str = "minecraft:custom_data";
/// Which crop a Creative Seed plants.
fn chosen(stack: &ItemStack) -> usize {
    let Some(Tag::Compound(data)) = stack.components().and_then(|c| c.as_nbt().get(&DATA.into()).cloned()) else { return 0 };
    match data.get(&"metaseeds".into()) { Some(Tag::Int(n)) => (*n).max(0) as usize % CROPS.len(), _ => 0 }
}
fn ours(id: &str) -> bool { id.starts_with("metaseeds:") && id.ends_with("_crop") }

struct About(String);
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(text) = host.translate(&format!("metaseeds.about.{}", self.0)) { event.lines.push((Text::literal(text), 0xFF9A_A6B4)); }
        if self.0 == "creative_seed" { if let Some(text) = host.translate("metaseeds.chosen") { event.lines.push((Text::literal(text.replace("%s", CROPS[chosen(event.stack)].1)), 0xFFFF_E08A)); } }
    }
    /// Sneaking in the air chooses the next crop.
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if self.0 != "creative_seed" { return None; }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.player)?;
        if player.entity().is_shift_key_down(host) != Some(true) { return None; }
        let next = (chosen(event.stack) + 1) % CROPS.len();
        let mut stack = event.stack.clone();
        let data: Compound = [("metaseeds".into(), Tag::Int(next as i32))].into();
        stack.apply_components(&[(DATA.into(), Tag::Compound(data))].into()).ok()?;
        let (slot, _) = player.inventory_slots(host)?.into_iter().find(|(_, s)| s == event.stack)?;
        player.set_inventory_slot(host, slot, Some(stack)).ok()?;
        let _ = player.action_bar(host, Text::translate("metaseeds.chosen", vec![Text::literal(CROPS[next].1)]));
        let _ = player.play_sound(host, "minecraft:item.book.page_turn", SoundSource::Players, 0.7, 1.4);
        Some(InteractionResult::Success)
    }
}

#[derive(Default)]
struct Seeds;
#[horizon_mod]
impl Hooks for Seeds {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (id, _) in CROPS {
            for kind in ["seeds", "petal"] { let item = r.item_key(&format!("metaseeds:{id}_{kind}")); r.item_part(item, About(format!("{id}_{kind}"))); }
        }
        for id in ["essence_1", "essence_2", "essence_3", "essence_4", "creative_seed"] { let item = r.item_key(&format!("metaseeds:{id}")); r.item_part(item, About(id.to_owned())); }
    }
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        if event.phase != UsePhase::ItemAfterBlock && event.phase != UsePhase::Block { return Flow::Continue; }
        let Some(stack) = event.click.stack else { return Flow::Continue };
        let pos = event.click.pos;
        match host {
            HostSide::Server(host) => {
                let id = stack.item().id(&*host).to_string();
                let Some(level) = host.level(host.dimension()) else { return Flow::Continue };
                let there = level.block(host, pos).map(|b| b.id(&*host).to_string()).unwrap_or_default();
                if id == "minecraft:bone_meal" && ours(&there) {
                    if let Some(p) = host.players().server_players().into_iter().find(|p| p.uuid() == event.click.player) { let _ = p.action_bar(host, Text::translate("metaseeds.no_bone_meal", vec![])); }
                    *event.cancellation_result = InteractionResult::Fail;
                    return Flow::Cancel;
                }
                if id != "metaseeds:creative_seed" || there != "minecraft:farmland" { return Flow::Continue; }
                let up = [pos[0], pos[1] + 1, pos[2]];
                if !level.block(host, up).is_some_and(|b| b.id(&*host).to_string().ends_with("air")) { return Flow::Continue; }
                let Some(block) = host.block_key(&format!("metaseeds:{}_crop", CROPS[chosen(stack)].0)) else { return Flow::Continue };
                let Ok(state) = BlockState::of(&host.block_states(), block, &[]) else { return Flow::Continue };
                if level.set_block(host, up, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS) == Ok(true) {
                    level.play_sound(host, "minecraft:item.crop.plant", up.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0);
                }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            HostSide::Client(host) => {
                let id = stack.item().id(host).to_string();
                let there = host.level(host.dimension()).and_then(|l| l.block(host, pos)).map(|b| b.id(host).to_string()).unwrap_or_default();
                if !(id == "minecraft:bone_meal" && ours(&there) || id == "metaseeds:creative_seed" && there == "minecraft:farmland") { return Flow::Continue; }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
        }
    }
}
