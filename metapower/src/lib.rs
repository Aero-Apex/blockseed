//! MetaPower: generators that need no fuel, a battery, and a block that never runs dry.
use mod_api::*;

struct Kind { id: &'static str, makes: i64, holds: i64, gives: i64 }
const ENDLESS: i64 = i64::MAX;
static KINDS: [Kind; 6] = [
    Kind { id: "generator_1", makes: 60, holds: 60_000, gives: 1_000 },
    Kind { id: "generator_2", makes: 500, holds: 500_000, gives: 8_000 },
    Kind { id: "generator_3", makes: 4_000, holds: 4_000_000, gives: 64_000 },
    Kind { id: "generator_4", makes: 32_000, holds: 32_000_000, gives: 512_000 },
    Kind { id: "battery", makes: 0, holds: 2_000_000_000, gives: 1_000_000 },
    Kind { id: "creative_power", makes: ENDLESS, holds: ENDLESS, gives: 100_000_000 },
];
static ENERGY_HELD: AttachmentType<i64> = AttachmentType {
    namespace: "metapower",
    name: "energy",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |n| Ok([("fe".into(), Tag::Long(*n))].into()),
        decode: |c| Ok(match c.get(&"fe".into()) { Some(Tag::Long(n)) => (*n).max(0), _ => 0 }),
    }),
    copy_on_death: false,
    sync: false,
};
fn held(host: &mut dyn ServerHost, pos: [i32; 3]) -> i64 { ENERGY_HELD.get_existing(host, Holder::BlockEntity(pos)).ok().flatten().unwrap_or(0) }
fn hold(host: &mut dyn ServerHost, pos: [i32; 3], n: i64) -> bool { ENERGY_HELD.set(host, Holder::BlockEntity(pos), n).is_ok() }

struct Store { pos: [i32; 3], kind: &'static Kind }
fn told(n: i64) -> u32 { n.clamp(0, i64::from(i32::MAX)) as u32 }
impl EnergyHandler for Store {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 { if self.kind.holds == ENDLESS { i32::MAX as u32 } else { told(held(host, self.pos)) } }
    fn capacity(&self, _: &mut dyn ServerHost) -> u32 { told(self.kind.holds) }
    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        // Only the battery takes power in.
        if self.kind.makes != 0 { return 0; }
        let now = held(host, self.pos);
        let went = i64::from(amount).min(self.kind.gives).min(self.kind.holds - now).max(0);
        if went > 0 && hold(host, self.pos, now + went) { went as u32 } else { 0 }
    }
    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, amount: u32) -> u32 {
        let most = i64::from(amount).min(self.kind.gives);
        if self.kind.holds == ENDLESS { return most as u32; }
        let now = held(host, self.pos);
        let came = most.min(now);
        if came > 0 && hold(host, self.pos, now - came) { came as u32 } else { 0 }
    }
}

struct Source(&'static Kind);
#[horizon_part]
impl BlockEntityPart for Source {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) { event.ticks = true; }
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let (pos, kind) = (event.pos, self.0);
        let Some(level) = host.level(host.dimension()) else { return };
        let endless = kind.holds == ENDLESS;
        let before = if endless { kind.gives } else { held(host, pos) };
        let full = if endless { before } else { (before + kind.makes).min(kind.holds) };
        let mut left = full.min(kind.gives);
        let mut out = 0;
        for (way, side) in [([0, -1, 0], Direction::Up), ([0, 1, 0], Direction::Down), ([0, 0, -1], Direction::South), ([0, 0, 1], Direction::North), ([-1, 0, 0], Direction::East), ([1, 0, 0], Direction::West)] {
            if left < 1 && !endless { break; }
            let at = [pos[0] + way[0], pos[1] + way[1], pos[2] + way[2]];
            // Power goes on from batteries as well, but never back between two of these blocks.
            let own = level.block_state(host, at).is_some_and(|s| s.block().id(&*host).to_string().starts_with("metapower:"));
            if own && kind.makes == 0 { continue; }
            let Some(there) = level.capability(host, &ENERGY, at, Some(side)) else { continue };
            let most = told(if endless { kind.gives } else { left });
            let went = i64::from(host.transaction(|host, tx| Ok::<_, ()>(there.insert(host, tx, most))).unwrap_or(0).min(most));
            left -= went;
            out += went;
        }
        if !endless && full - out != before { hold(host, pos, full - out); }
    }
}
fn number(n: i64) -> String {
    let (div, unit) = match n { 0..=9_999 => return n.to_string(), 10_000..=9_999_999 => (1e3, "k"), 10_000_000..=9_999_999_999 => (1e6, "M"), _ => (1e9, "G") };
    format!("{:.1}{unit}", n as f64 / div)
}
#[horizon_part]
impl BlockPart for Source {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = host.players().server_players().into_iter().find(|p| p.uuid() == event.click.player)?;
        let now = held(host, event.click.pos);
        let line = if self.0.holds == ENDLESS { Text::translate("metapower.endless", vec![]) } else {
            let (key, last) = if self.0.makes > 0 { ("metapower.holds", number(self.0.makes)) } else { ("metapower.stored", format!("{:.1}%", now as f64 / self.0.holds as f64 * 100.0)) };
            Text::translate(key, vec![Text::literal(number(now)), Text::literal(number(self.0.holds)), Text::literal(last)])
        };
        let _ = player.action_bar(host, line);
        Some(InteractionResult::Success)
    }
}
struct About(&'static str);
#[horizon_part]
impl ItemPart for About {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(text) = host.translate(&format!("metapower.about.{}", self.0)) { event.lines.push((Text::literal(text), 0xFF9A_A6B4)); }
    }
}

#[derive(Default)]
struct Power;
#[horizon_mod]
impl Hooks for Power {
    /// The clicking player's game can't know that these blocks answer a click. Without this it shows the held block as placed.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let HostSide::Client(host) = host else { return Flow::Continue };
        if event.phase != UsePhase::Block || event.click.hand != Hand::Main { return Flow::Continue; }
        let id = host.level(host.dimension()).and_then(|l| l.block(host, event.click.pos)).map(|b| b.id(host).to_string());
        if !id.is_some_and(|id| id.starts_with("metapower:")) { return Flow::Continue; }
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for kind in &KINDS {
            let entity = r.block_entity_type(kind.id).blocks(&[kind.id]).build();
            let _ = r.block_entity_part(&entity, Source(kind));
            let id = format!("metapower:{}", kind.id);
            let block = r.block_key(&id);
            r.block_capability(&ENERGY, &block, move |_, at, _, _| Some(Box::new(Store { pos: at.pos, kind }) as Box<dyn EnergyHandler>));
            let item = r.item_key(&id);
            r.item_part(item, About(kind.id));
        }
    }
}
