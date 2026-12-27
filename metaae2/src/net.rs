//! What the server tells an open screen, and what the screen may ask for.
use crate::machines::*;
use crate::store::*;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct Row { pub id: String, pub n: i64, pub endless: bool, pub plain: bool }
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct Rule { pub id: String, pub n: i64, pub have: i64 }
/// Everything an open screen shows.
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct View {
    /// 0 a vault, 1 to 5 a machine; `CLOSED` says that the block is gone.
    pub kind: u8,
    pub x: i32, pub y: i32, pub z: i32,
    pub tier: u8,
    pub rows: Vec<Row>,
    pub off: bool, pub cards: u8, pub mode: u8,
    pub rules: Vec<Rule>,
    pub said: u8, pub word: String,
    /// The vault a machine works for, and how far it is.
    pub linked: bool, pub far: i32,
    /// Whether this opens the screen, or only brings news.
    pub open: bool,
}
pub const CLOSED: u8 = 255;
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct Ask { pub what: u8, pub id: String, pub n: i64 }
pub mod ask {
    pub const CLOSE: u8 = 0;
    /// Take `n` of row `id` (its place in the list, as a number) into the inventory.
    pub const TAKE: u8 = 1;
    /// Store the stack in inventory slot `n`.
    pub const PUT: u8 = 2;
    /// Store everything but the hotbar.
    pub const PUT_ALL: u8 = 3;
    pub const POWER: u8 = 4;
    pub const MODE: u8 = 5;
    /// Rule for `id`: `n` to keep, below 0 to remove it.
    pub const RULE: u8 = 6;
    /// Put a speed card in (1) or take one out (-1).
    pub const CARD: u8 = 7;
}
pub static VIEW: OnceLock<ToClient<View>> = OnceLock::new();
pub const RULES: usize = 27;

struct Look { dim: &'static str, pos: [i32; 3], sent: Option<View>, far: bool }
static OPEN: LazyLock<Mutex<HashMap<u128, Look>>> = LazyLock::new(Default::default);
static JOBS: Mutex<Vec<(u128, Ask)>> = Mutex::new(Vec::new());
pub fn asked(player: u128, ask: Ask) { let mut jobs = JOBS.lock().unwrap(); if jobs.len() < 512 { jobs.push((player, ask)); } }
pub fn leave(player: u128) { OPEN.lock().unwrap().remove(&player); }
/// Opens the screen of the block at `pos`. `far` is for the remote: no walking distance then.
pub fn open(player: u128, dim: &'static str, pos: [i32; 3], far: bool) { OPEN.lock().unwrap().insert(player, Look { dim, pos, sent: None, far }); }

enum Thing { Vault(usize), Machine(Work, u8) }
fn thing(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Thing> {
    let id = level.block_state(host, pos)?.block().id(host).to_string();
    let id = id.strip_prefix("metaae2:")?;
    if let Some(t) = TIERS.iter().position(|t| t.id == id) { return Some(Thing::Vault(t)); }
    WORKS.iter().position(|(_, w)| *w == id).map(|i| Thing::Machine(WORKS[i].0, i as u8 + 1))
}
pub fn is_vault(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool { matches!(thing(host, level, pos), Some(Thing::Vault(_))) }
fn view(host: &mut dyn ServerHost, dim: &'static str, pos: [i32; 3], thing: &Thing) -> View {
    let mut v = View { x: pos[0], y: pos[1], z: pos[2], ..View::default() };
    match thing {
        Thing::Vault(tier) => {
            v.tier = *tier as u8;
            tidy(host, pos);
            v.rows = stock(host, pos).slots.iter().map(|s| Row { id: s.id.clone(), n: s.n, endless: endless(s, *tier), plain: s.plain() }).collect();
        }
        Thing::Machine(_, kind) => {
            v.kind = *kind;
            let s = setup(host, pos);
            (v.off, v.cards, v.mode) = (s.off, s.cards, s.mode);
            (v.said, v.word) = last(dim, pos);
            let near = nearest(dim, pos);
            let held = near.map(|(at, tier)| (stock(host, at), tier));
            if let Some((at, tier)) = near { v.linked = true; v.tier = tier as u8; v.far = (0..3).map(|i| (at[i] - pos[i]).abs()).max().unwrap_or(0); }
            v.rules = s.rules.iter().map(|(id, n)| Rule { id: id.clone(), n: *n, have: held.as_ref().map_or(0, |(h, t)| h.count(id, *t)) }).collect();
        }
    }
    v
}

pub fn tick(host: &mut dyn ServerHost) {
    let jobs = std::mem::take(&mut *JOBS.lock().unwrap());
    if jobs.is_empty() && OPEN.lock().unwrap().is_empty() { return; }
    let players: HashMap<u128, PlayerRef> = host.players().server_players().iter().map(|p| (p.uuid(), *p)).collect();
    let mut fresh = vec![];
    for (who, ask) in jobs {
        let Some(player) = players.get(&who) else { continue };
        if ask.what == ask::CLOSE { leave(who); continue; }
        let Some((dim, pos)) = OPEN.lock().unwrap().get(&who).map(|l| (l.dim, l.pos)) else { continue };
        if !near(host, *player, who) { continue; }
        let Some(level) = host.level(dim) else { continue };
        let Some(what) = thing(host, level, pos) else { continue };
        answer(host, *player, pos, &what, ask);
        fresh.push(who);
    }
    let looks: Vec<(u128, &'static str, [i32; 3], bool)> = OPEN.lock().unwrap().iter().map(|(who, l)| (*who, l.dim, l.pos, l.sent.is_none())).collect();
    for (who, dim, pos, first) in looks {
        if !first && now() % 10 != 0 && !fresh.contains(&who) { continue; }
        let Some(player) = players.get(&who) else { leave(who); continue };
        let what = if near(host, *player, who) { host.level(dim).and_then(|l| thing(host, l, pos)) } else { None };
        let mut v = match &what { Some(t) => view(host, dim, pos, t), None => View { kind: CLOSED, ..View::default() } };
        v.open = first;
        let mut open = OPEN.lock().unwrap();
        let Some(look) = open.get_mut(&who) else { continue };
        if v.kind == CLOSED { open.remove(&who); }
        else {
            // The opening mark isn't news by itself.
            let kept = View { open: false, ..v.clone() };
            if look.sent.as_ref() == Some(&kept) { continue; }
            look.sent = Some(kept);
        }
        drop(open);
        if let Some(to) = VIEW.get() { let _ = to.send(host, *player, &v); }
    }
}
fn near(host: &dyn ServerHost, player: PlayerRef, who: u128) -> bool {
    let open = OPEN.lock().unwrap();
    let Some(look) = open.get(&who) else { return false };
    if look.far { return true; }
    let (Some(level), Some(at)) = (player.level(host), player.entity().position_at(host, 1.0)) else { return false };
    level.dimension_id() == look.dim && (0..3).all(|i| (at[i] - f64::from(look.pos[i]) - 0.5).abs() < 9.0)
}

fn answer(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], what: &Thing, a: Ask) {
    match what {
        Thing::Vault(tier) => {
            let tier = *tier;
            let mut held = stock(host, pos);
            let slots = player.inventory_slots(host).unwrap_or_default();
            match a.what {
                ask::TAKE => {
                    // Row and item must agree, or the list has changed since the click.
                    let Some((row, id)) = a.id.split_once(' ') else { return };
                    let Some(i) = row.parse::<usize>().ok().filter(|i| held.slots.get(*i).is_some_and(|s| s.id == id)) else { return };
                    let item = held.slots[i].item.clone();
                    let most = i64::from(host.max_stack_size(item.item()).unwrap_or(64)).max(1);
                    // Only what has room: nothing is thrown on the ground.
                    let room: i64 = (0..36u32).map(|s| match slots.iter().find(|(at, _)| *at == s) {
                        None => most,
                        Some((_, there)) if item.matches(there) => (most - i64::from(there.count())).max(0),
                        _ => 0,
                    }).sum();
                    let came = Arc::make_mut(&mut held).take_at(i, a.n.clamp(0, 2304).min(room), tier);
                    if came < 1 || !keep(host, pos, held) { return; }
                    let mut left = came;
                    while left > 0 {
                        let n = left.min(most);
                        let Some(stack) = item.to_stack(n as u32) else { break };
                        let _ = player.give_stack(host, stack);
                        left -= n;
                    }
                }
                ask::PUT | ask::PUT_ALL => {
                    // The vault takes the items first. Only what it surely has leaves the inventory.
                    let mut rests = vec![];
                    for (slot, mut stack) in slots {
                        let wanted = if a.what == ask::PUT { i64::from(slot) == a.n } else { (9..36).contains(&slot) };
                        if !wanted { continue; }
                        let item = ItemResource::of(&stack);
                        let name = item.item().id(&*host).to_string();
                        // The block that has everything doesn't go into itself.
                        if name == "metaae2:creative_items" { continue; }
                        let n = i64::from(stack.count());
                        let went = Arc::make_mut(&mut held).put(|| name, &item, n, tier);
                        if went < 1 { continue; }
                        rests.push((slot, item, went, if went >= n { None } else { stack.set_count((n - went) as u32).ok().map(|()| stack) }));
                    }
                    if rests.is_empty() || !keep(host, pos, held.clone()) { return; }
                    let mut back = false;
                    for (slot, item, went, rest) in rests {
                        if player.set_inventory_slot(host, slot, rest).is_err() { Arc::make_mut(&mut held).take(&item, went, tier); back = true; }
                    }
                    if back { keep(host, pos, held); }
                }
                _ => {}
            }
        }
        Thing::Machine(work, _) => {
            let mut s = (*setup(host, pos)).clone();
            match a.what {
                ask::POWER => s.off = !s.off,
                ask::MODE => s.mode = (a.n.clamp(0, 2) as u8).min(match work { Work::Miner => 2, Work::Port => 1, _ => 0 }),
                ask::RULE => {
                    if a.n < 0 { s.rules.retain(|(id, _)| *id != a.id); }
                    else if let Some(rule) = s.rules.iter_mut().find(|(id, _)| *id == a.id) { rule.1 = a.n.min(1_000_000_000); }
                    else if s.rules.len() < RULES && key(host, &a.id).is_some() { s.rules.push((a.id.clone(), a.n.min(1_000_000_000))); }
                }
                ask::CARD => {
                    let Some(card) = key(host, "metaae2:speed_card") else { return };
                    if a.n > 0 && s.cards < CARDS {
                        if !pay(host, player, card) { return; }
                        s.cards += 1;
                    } else if a.n < 0 && s.cards > 0 {
                        s.cards -= 1;
                        let _ = player.give_stack(host, ItemStack::of(card));
                    }
                }
                _ => return,
            }
            set_up(host, pos, s);
        }
    }
}
/// Takes one `item` from a player's inventory.
pub fn pay(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey) -> bool {
    let Some((slot, stack)) = player.inventory_slots(host).unwrap_or_default().into_iter().find(|(_, s)| s.item() == item) else { return false };
    player.set_inventory_slot(host, slot, stack.shrink(1)).is_ok()
}
