//! What the quest book is made of. `data.rs`, written by tools/build.py, holds the book itself.
use crate::kit::Shape;
use mod_api::PayloadCodec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Have one of these.
    Item,
    /// Have this many of one of these, in one stack.
    Many(u32),
    /// Have each of these once.
    All,
    /// Defeat one of these; `what` holds spawn eggs or other pictures of them.
    Kill,
    /// Go there; the text says where.
    Go,
    /// Place one of these.
    Place,
    /// Anything else the game or this mod notices; the text says what.
    Event,
}
pub struct Chapter {
    pub id: &'static str,
    pub icon: &'static str,
    pub color: u32,
    pub back: &'static str,
    pub group: u8,
    pub mods: &'static [&'static str],
}
pub struct Quest {
    pub chapter: u8,
    pub id: &'static str,
    pub icon: &'static str,
    pub shape: Shape,
    pub size: f32,
    pub at: [f32; 2],
    pub deps: &'static [u16],
    pub optional: bool,
    pub kind: Kind,
    pub what: &'static [&'static str],
    pub seeds: u16,
    pub xp: u16,
    pub items: &'static [(&'static str, u16)],
    /// The player takes one of these on top.
    pub choice: &'static [(&'static str, u16)],
    pub mods: &'static [&'static str],
}
pub struct Phase {
    pub id: &'static str,
    pub icon: &'static str,
    pub color: u32,
}
pub struct Offer {
    pub item: &'static str,
    pub count: u16,
    pub price: u16,
    pub shelf: u8,
    pub opens: u8,
    pub mods: &'static [&'static str],
}
pub struct Shelf {
    pub id: &'static str,
    pub icon: &'static str,
}
pub struct Upgrade {
    pub id: &'static str,
    pub icon: &'static str,
    pub prices: &'static [u16],
    pub opens: u8,
}
pub struct Trial {
    pub color: u32,
    pub icon: &'static str,
    pub boss: &'static str,
    pub opens: u8,
    pub quest: u16,
}
/// A place on a sky island, counted from its middle.
pub type Spot = [i32; 3];
pub struct Isle {
    pub id: &'static str,
    pub color: u32,
    pub opens: u8,
    /// The building's lowest corner and its size.
    pub lo: Spot,
    pub size: Spot,
    pub arrive: Spot,
    pub boss: Spot,
    pub boss_name: &'static str,
    pub seeds: u16,
    pub quest: u16,
    pub won: u16,
    /// Chests, and whether each is the rich one.
    pub chests: &'static [(Spot, bool)],
    /// Where wild bees live, when MetaBees is there.
    pub nests: &'static [(Spot, &'static str)],
    /// What other mods add: always, item, how many.
    pub loot: &'static [(bool, &'static str, u8)],
}
/// A thing people ask for on the Orders page.
pub struct Order {
    pub item: &'static str,
    pub count: u16,
    pub seeds: u16,
    pub from: u8,
    pub mods: &'static [&'static str],
}

/// Everything a player's book shows, as the server knows it.
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct State {
    /// Whether this world is a Blockseed world at all.
    pub world: bool,
    pub seeds: i32,
    pub phase: u8,
    pub total: i32,
    pub step: i32,
    pub need: i32,
    pub done: Vec<u8>,
    pub got: Vec<u8>,
    /// The levels of the block's upgrades.
    pub levels: Vec<u8>,
    /// The world's switches: still, calm.
    pub sets: Vec<bool>,
    pub tune: u8,
    /// The trial that runs now, 0 for none.
    pub trial: u8,
    pub in_hall: bool,
    /// For each island: minutes until its boss is back, 0 when it waits, 255 while it fights.
    pub isles: Vec<u8>,
    pub away: bool,
    pub pins: Vec<u16>,
    pub orders: Vec<OrderView>,
    pub delivered: i32,
    /// Quests that ask for several things: which of them are there already.
    pub parts: Vec<Part>,
}
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct Part {
    pub quest: u16,
    pub mask: i32,
}
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct OrderView {
    pub order: u16,
    pub count: u16,
    pub seeds: u16,
    /// Seconds until this place has a new order, 0 when it has one.
    pub wait: u16,
}

/// What a player asks the server to do.
#[derive(PayloadCodec, Clone, Debug, PartialEq)]
pub struct Act {
    pub what: u8,
    pub n: i32,
    pub m: i32,
}
pub mod act {
    pub const LOOK: u8 = 0;
    pub const CLAIM: u8 = 1;
    pub const CLAIM_ALL: u8 = 2;
    pub const BUY: u8 = 3;
    pub const RAISE: u8 = 4;
    pub const TRIAL: u8 = 5;
    pub const HALL: u8 = 6;
    pub const HOME: u8 = 7;
    pub const SWITCH: u8 = 8;
    pub const TUNE: u8 = 9;
    pub const PIN: u8 = 10;
    pub const DELIVER: u8 = 11;
    pub const SKIP: u8 = 12;
    pub const ISLE: u8 = 13;
}

pub fn bit(bits: &[u8], n: usize) -> bool {
    bits.get(n / 8).is_some_and(|b| b >> (n % 8) & 1 == 1)
}
pub fn set_bit(bits: &mut Vec<u8>, n: usize) -> bool {
    if bits.len() <= n / 8 {
        bits.resize(n / 8 + 1, 0);
    }
    let old = bits[n / 8];
    bits[n / 8] |= 1 << (n % 8);
    bits[n / 8] != old
}
