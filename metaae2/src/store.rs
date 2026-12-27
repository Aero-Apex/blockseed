//! What a vault holds: up to 128 kinds of items with 64-bit amounts, kept with the block and
//! offered to every other mod as ordinary item storage.
use mod_api::*;
use std::sync::Arc;

/// From this many on, an item in the Creative Items block never runs out.
pub const ENDLESS: i64 = 25_000;
/// What an amount is told as when it is more than other mods can count.
const MANY: u32 = i32::MAX as u32;

pub struct Tier { pub id: &'static str, pub kinds: usize, pub each: i64, pub color: u32 }
pub static TIERS: [Tier; 5] = [
    Tier { id: "vault_1", kinds: 8, each: 4_096, color: 0xFF7F_D6E8 },
    Tier { id: "vault_2", kinds: 16, each: 32_768, color: 0xFF6F_E08C },
    Tier { id: "vault_3", kinds: 32, each: 262_144, color: 0xFFFF_BE55 },
    Tier { id: "vault_4", kinds: 64, each: 4_194_304, color: 0xFFFF_7FB0 },
    Tier { id: "creative_items", kinds: 128, each: i64::MAX / 4, color: 0xFFC6_8BFF },
];
pub const TOP: usize = TIERS.len() - 1;

#[derive(Clone)]
pub struct Slot { pub id: String, pub item: ItemResource, pub n: i64 }
impl Slot {
    /// Items with values of their own (a worn sword, a filled box) stay countable.
    pub fn plain(&self) -> bool { self.item.as_stack().components().is_none_or(|c| c.as_nbt().is_empty()) && self.item.as_stack().damage() == 0 }
}
#[derive(Clone, Default)]
pub struct Stock {
    pub slots: Vec<Slot>,
    /// Read from the save, but not looked up yet: that takes the running game.
    raw: Vec<Compound>,
    /// Items of mods that aren't here now: kept as they were saved.
    lost: Vec<Compound>,
}

/// One saved entry as an item. `None` when no mod has it now.
fn one(host: &dyn Host, saved: &Compound) -> Option<Slot> {
    let Some(Tag::String(id)) = saved.get(&"id".into()) else { return None };
    let Some(Tag::Long(n)) = saved.get(&"n".into()) else { return None };
    let mut entry: Compound = [("id".into(), Tag::String(id.clone())), ("count".into(), Tag::Int(1))].into();
    if let Some(c) = saved.get(&"components".into()) { entry.insert("components".into(), c.clone()); }
    let stack = ItemStack::from_nbt(host, &entry)?;
    Some(Slot { id: id.to_string_lossy(), item: ItemResource::of(&stack), n: *n })
}
impl Stock {
    pub fn save(&self) -> Result<Compound, AttachmentError> {
        let slots = self.slots.iter().filter(|s| s.n > 0).map(|s| {
            let stack = s.item.as_stack();
            let mut entry: Compound = [("id".into(), Tag::String(s.id.as_str().into())), ("n".into(), Tag::Long(s.n))].into();
            let mut patch = stack.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
            if let Some(damage) = stack.damage_component() { patch.insert("minecraft:damage".into(), Tag::Int(damage as i32)); }
            if !patch.is_empty() { entry.insert("components".into(), Tag::Compound(patch)); }
            Tag::Compound(entry)
        });
        Ok([("items".into(), Tag::List(slots.chain(self.raw.iter().chain(&self.lost).cloned().map(Tag::Compound)).collect()))].into())
    }
    pub fn load(saved: &Compound) -> Self {
        let Some(Tag::List(list)) = saved.get(&"items".into()) else { return Self::default() };
        Self { raw: list.iter().filter_map(|t| if let Tag::Compound(c) = t { Some(c.clone()) } else { None }).collect(), ..Self::default() }
    }
    /// Looks up what was only read so far.
    fn wake(&mut self, host: &dyn Host) {
        for saved in std::mem::take(&mut self.raw) { match one(host, &saved) { Some(slot) => self.slots.push(slot), None => self.lost.push(saved) } }
    }
    pub fn is_empty(&self) -> bool { self.slots.iter().all(|s| s.n < 1) && self.raw.is_empty() && self.lost.is_empty() }
    pub fn find(&self, item: &ItemResource) -> Option<usize> { self.slots.iter().position(|s| s.item == *item) }
    /// How many plain items `id` there are; endless ones count as very many.
    pub fn count(&self, id: &str, tier: usize) -> i64 {
        self.slots.iter().find(|s| s.id == id && s.plain()).map_or(0, |s| if endless(s, tier) { i64::MAX / 8 } else { s.n })
    }
    pub fn total(&self) -> i64 { self.slots.iter().fold(0i64, |a, s| a.saturating_add(s.n)) }
    /// Puts items in: how many went.
    pub fn put(&mut self, id: impl FnOnce() -> String, item: &ItemResource, n: i64, tier: usize) -> i64 {
        let t = &TIERS[tier];
        match self.find(item) {
            Some(i) => {
                let room = (t.each - self.slots[i].n).max(0);
                let went = n.min(room);
                self.slots[i].n += went;
                // What is endless already takes everything and stays endless.
                if tier == TOP { n } else { went }
            }
            None if n > 0 => {
                let went = n.min(t.each);
                let slot = |id| Slot { id, item: item.clone(), n: went };
                if let Some(free) = self.slots.iter_mut().find(|s| s.n < 1) { *free = slot(id()); }
                else if self.slots.len() < t.kinds { self.slots.push(slot(id())); }
                else { return 0; }
                went
            }
            None => 0,
        }
    }
    /// Takes items out: how many came.
    pub fn take(&mut self, item: &ItemResource, n: i64, tier: usize) -> i64 {
        let Some(i) = self.find(item) else { return 0 };
        self.take_at(i, n, tier)
    }
    pub fn take_at(&mut self, i: usize, n: i64, tier: usize) -> i64 {
        if endless(&self.slots[i], tier) { return n; }
        // An emptied place stays where it is: others count on the order while they look through it.
        let came = n.min(self.slots[i].n);
        self.slots[i].n -= came;
        came
    }
    pub fn take_id(&mut self, id: &str, n: i64, tier: usize) -> i64 {
        match self.slots.iter().position(|s| s.id == id && s.plain()) { Some(i) => self.take_at(i, n, tier), None => 0 }
    }
}
/// Whether this never runs out: only in the Creative Items block, and never the block itself.
pub fn endless(slot: &Slot, tier: usize) -> bool {
    tier == TOP && slot.n >= ENDLESS && !slot.id.starts_with("metaae2:creative") && slot.plain()
}

pub static STOCK: AttachmentType<Arc<Stock>> = AttachmentType {
    namespace: "metaae2",
    name: "stock",
    default: Arc::default,
    codec: Some(AttachmentCodec { encode: |s| s.save(), decode: |c| Ok(Arc::new(Stock::load(c))) }),
    copy_on_death: false,
    sync: false,
};
pub fn stock(host: &mut dyn ServerHost, pos: [i32; 3]) -> Arc<Stock> {
    let mut held = STOCK.get_existing(host, Holder::BlockEntity(pos)).ok().flatten().unwrap_or_default();
    if !held.raw.is_empty() {
        Arc::make_mut(&mut held).wake(&*host);
        let _ = STOCK.set(host, Holder::BlockEntity(pos), held.clone());
    }
    held
}
pub fn keep(host: &mut dyn ServerHost, pos: [i32; 3], stock: Arc<Stock>) -> bool {
    let done = if stock.is_empty() { STOCK.remove(host, Holder::BlockEntity(pos)).map(|_| ()) } else { STOCK.set(host, Holder::BlockEntity(pos), stock).map(|_| ()) };
    if let Err(e) = &done { let _ = host.messages().console_log("metaae2", ConsoleLevel::Error, &format!("the vault at {pos:?} could not keep its items: {e:?}")); }
    done.is_ok()
}

/// Closes the gaps that emptied places left. Only between two ticks' work.
pub fn tidy(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let mut held = stock(host, pos);
    if held.slots.iter().any(|s| s.n < 1) { Arc::make_mut(&mut held).slots.retain(|s| s.n > 0); keep(host, pos, held); }
}

/// A vault as other mods see it: one index for each kind of item and an empty one at the end.
pub struct Shelf { pub pos: [i32; 3], pub tier: usize }
impl ResourceHandler<ItemResource> for Shelf {
    fn size(&self, host: &mut dyn ServerHost) -> usize { (stock(host, self.pos).slots.len() + 1).min(TIERS[self.tier].kinds) }
    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> { stock(host, self.pos).slots.get(index).filter(|s| s.n > 0).map(|s| s.item.clone()) }
    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        stock(host, self.pos).slots.get(index).map_or(0, |s| if endless(s, self.tier) { MANY } else { u32::try_from(s.n).unwrap_or(MANY).min(MANY) })
    }
    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &ItemResource) -> u32 { u32::try_from(TIERS[self.tier].each).unwrap_or(MANY).min(MANY) }
    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> bool {
        match stock(host, self.pos).slots.get(index) { Some(s) if s.n > 0 => s.item == *resource, _ => true }
    }
    fn insert(&self, host: &mut dyn ServerHost, tx: &Transaction, index: usize, resource: &ItemResource, amount: u32) -> u32 {
        // An item always goes to its own place, whichever index was asked for.
        match stock(host, self.pos).slots.get(index) { Some(s) if s.n > 0 && s.item != *resource => 0, _ => self.insert_any(host, tx, resource, amount) }
    }
    fn extract(&self, host: &mut dyn ServerHost, tx: &Transaction, index: usize, resource: &ItemResource, amount: u32) -> u32 {
        match stock(host, self.pos).slots.get(index) { Some(s) if s.item == *resource => self.extract_any(host, tx, resource, amount), _ => 0 }
    }
    fn insert_any(&self, host: &mut dyn ServerHost, _: &Transaction, resource: &ItemResource, amount: u32) -> u32 {
        let mut held = stock(host, self.pos);
        let id = resource.item().id(&*host).to_string();
        let went = Arc::make_mut(&mut held).put(|| id, resource, i64::from(amount), self.tier);
        if went > 0 && keep(host, self.pos, held) { went as u32 } else { 0 }
    }
    fn extract_any(&self, host: &mut dyn ServerHost, _: &Transaction, resource: &ItemResource, amount: u32) -> u32 {
        let mut held = stock(host, self.pos);
        let Some(i) = held.find(resource) else { return 0 };
        if endless(&held.slots[i], self.tier) { return amount; }
        let came = Arc::make_mut(&mut held).take_at(i, i64::from(amount), self.tier);
        if came > 0 && keep(host, self.pos, held) { came as u32 } else { 0 }
    }
}
