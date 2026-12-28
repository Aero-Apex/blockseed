//! The server's half: it knows each player's book, pays rewards and runs the shop, the orders and
//! the trials through the mod's own functions.
use crate::data::{CHAPTERS, OFFERS, ORDERS, QUESTS, UPGRADES};
use crate::model::*;
use mod_api::{
    AttachmentCodec, AttachmentType, Compound, Holder, Identifier, PlayerRef, ServerHost, Tag, ToClient,
};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

pub static VIEW: OnceLock<ToClient<State>> = OnceLock::new();
/// Orders on the board at once, and how long an empty place stays empty.
const BOARD: usize = 4;
const WAIT: i64 = 240;
/// Quests looked up in one tick when a player's book is read from the save.
const READ: usize = 60;

/// What the save keeps for each player besides the advancements.
static NOTES: AttachmentType<Compound> = AttachmentType {
    namespace: "blockseed",
    name: "book",
    default: Compound::new,
    codec: Some(AttachmentCodec { encode: |c| Ok(c.clone()), decode: |c| Ok(c.clone()) }),
    copy_on_death: true,
    sync: false,
};

#[derive(Default)]
struct Book {
    state: State,
    sent: Option<State>,
    /// How many quests of the save are read so far.
    read: usize,
    /// Orders: number, how many, seeds, and the second a new one comes.
    orders: Vec<(u16, u16, u16, i64)>,
    noted: bool,
}
#[derive(Default)]
struct Server {
    books: HashMap<u128, Book>,
    jobs: Vec<(u128, Act)>,
    mods: Option<HashSet<String>>,
    numbers: HashMap<String, usize>,
    clock: i64,
    chance: u64,
}
static SERVER: LazyLock<Mutex<Server>> = LazyLock::new(Default::default);
fn server() -> MutexGuard<'static, Server> {
    SERVER.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn ask(player: u128, act: Act) {
    let mut s = server();
    if s.jobs.len() < 256 {
        s.jobs.push((player, act));
    }
}
pub fn forget() { *server() = Server::default(); }
pub fn leave(player: u128) {
    let mut s = server();
    s.books.remove(&player);
    s.jobs.retain(|(p, _)| *p != player);
}
/// An advancement of this mod was earned.
pub fn earned(player: u128, id: &str) {
    let Some(path) = id.strip_prefix("blockseed:") else { return };
    let mut s = server();
    let (got, quest) = match (path.strip_prefix("q/"), path.strip_prefix("got/")) {
        (Some(q), _) => (false, q),
        (_, Some(q)) => (true, q),
        _ => return,
    };
    let Some(n) = s.number(quest) else { return };
    if let Some(book) = s.books.get_mut(&player) {
        set_bit(if got { &mut book.state.got } else { &mut book.state.done }, n);
    }
}

impl Server {
    fn number(&mut self, quest: &str) -> Option<usize> {
        if self.numbers.is_empty() {
            self.numbers = QUESTS.iter().enumerate().map(|(n, q)| (name(n, q), n)).collect();
        }
        self.numbers.get(quest).copied()
    }
    fn chance(&mut self, below: usize) -> usize {
        self.chance = self.chance.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.chance >> 33) as usize) % below.max(1)
    }
    fn has(&self, mods: &[&str]) -> bool {
        self.mods.as_ref().is_none_or(|have| mods.iter().all(|m| have.contains(*m)))
    }
}
fn name(_: usize, q: &Quest) -> String {
    format!("{}/{}", CHAPTERS[q.chapter as usize].id, q.id)
}
fn uuid(id: u128) -> String {
    let h = format!("{id:032x}");
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}
fn run(host: &mut dyn ServerHost, line: &str) -> bool {
    host.commands().run_command(line)
}
/// Runs a command as the player. Commands such as `clear` and `give` take `@s`, but refuse a UUID.
fn run_by(host: &mut dyn ServerHost, player: u128, line: &str) -> bool {
    run(host, &format!("execute as {} at @s run {line}", uuid(player)))
}
fn run_as(host: &mut dyn ServerHost, player: u128, function: &str) -> bool {
    run_by(host, player, &format!("function blockseed:{function}"))
}
fn score(host: &dyn ServerHost, holder: &str, objective: &str) -> i32 {
    host.scoreboard_score(holder, objective).unwrap_or(0)
}

/// Done, and what a quest of several parts has so far.
fn look(host: &mut dyn ServerHost, player: PlayerRef, path: &str, what: &[&str]) -> (bool, i32) {
    let Ok(id) = Identifier::parse(&format!("blockseed:{path}")) else { return (false, 0) };
    let Some(progress) = player.advancement_progress(host, &id) else { return (false, 0) };
    let mask = what.iter().enumerate().take(31).fold(0, |mask, (i, item)| {
        let short = item.rsplit(':').next().unwrap_or(item);
        let there = progress.criteria.iter().any(|c| c.name == short && c.obtained_at.is_some());
        if there { mask | 1 << i } else { mask }
    });
    (progress.done, mask)
}

pub fn tick(host: &mut dyn ServerHost) {
    let mut s = server();
    if s.mods.is_none() {
        s.mods = Some(host.loaded_mod_ids().into_iter().collect());
        s.chance = host.players().server_players().len() as u64 ^ 0x5EED_B10C;
    }
    s.clock += 1;
    let (tick, now) = (s.clock, s.clock / 20);
    let players = host.players().server_players();
    for player in &players {
        s.books.entry(player.uuid()).or_default();
        if s.books[&player.uuid()].read < QUESTS.len() {
            read(host, &mut s, *player);
        }
    }
    let jobs = std::mem::take(&mut s.jobs);
    let busy = !jobs.is_empty();
    drop(s);
    for (player, act) in jobs {
        if let Some(player) = host.player(player) {
            obey(host, player, &act);
        }
    }
    if !busy && tick % 5 != 0 {
        return;
    }
    let world = score(host, "#world", "bs") == 1;
    let mut s = server();
    for player in players {
        show(host, &mut s, player, world, now);
    }
}

/// Reads some more of a player's book out of the save.
fn read(host: &mut dyn ServerHost, s: &mut Server, player: PlayerRef) {
    let id = player.uuid();
    let from = s.books[&id].read;
    let to = (from + READ).min(QUESTS.len());
    for (n, quest) in QUESTS.iter().enumerate().take(to).skip(from) {
        let name = name(n, quest);
        let what = if quest.kind == Kind::All { quest.what } else { &[] };
        let (done, mask) = look(host, player, &format!("q/{name}"), what);
        let got = done && look(host, player, &format!("got/{name}"), &[]).0;
        let Some(book) = s.books.get_mut(&id) else { return };
        if done { set_bit(&mut book.state.done, n); }
        if got { set_bit(&mut book.state.got, n); }
        if !done && mask != 0 { book.state.parts.push(Part { quest: n as u16, mask }); }
    }
    if from == 0 {
        let notes = NOTES.get(host, Holder::Player(id)).unwrap_or_default();
        let ints = |key: &str| match notes.get(&key.into()) {
            Some(Tag::IntArray(v)) => v.clone(),
            _ => vec![],
        };
        let (pins, orders, delivered, waits) = (ints("pins"), ints("orders"), ints("delivered"), ints("waits"));
        let now = s.clock / 20;
        if let Some(book) = s.books.get_mut(&id) {
            book.state.pins = pins.iter().filter(|p| (**p as usize) < QUESTS.len()).map(|p| *p as u16).collect();
            book.state.delivered = delivered.first().copied().unwrap_or(0);
            book.orders = orders.chunks_exact(3).filter(|o| (o[0] as usize) < ORDERS.len())
                .map(|o| (o[0] as u16, o[1] as u16, o[2] as u16, 0))
                // A place that was empty stays empty for its time: leaving the world brings no new orders.
                .chain(waits.iter().map(|w| (0, 0, 0, now + i64::from((*w).clamp(1, WAIT as i32))))).take(BOARD).collect();
        }
    }
    if let Some(book) = s.books.get_mut(&id) {
        book.read = to;
    }
}

fn keep(host: &mut dyn ServerHost, book: &Book, player: u128, now: i64) {
    let waits = book.orders.iter().filter(|o| o.3 != 0).map(|o| (o.3 - now).clamp(1, WAIT) as i32).collect();
    let orders = book.orders.iter().filter(|o| o.3 == 0).flat_map(|o| [o.0 as i32, o.1 as i32, o.2 as i32]).collect();
    let pins = book.state.pins.iter().map(|p| *p as i32).collect();
    let notes: Compound = [
        ("pins".into(), Tag::IntArray(pins)),
        ("orders".into(), Tag::IntArray(orders)),
        ("delivered".into(), Tag::IntArray(vec![book.state.delivered])),
        ("waits".into(), Tag::IntArray(waits)),
    ].into();
    let _ = NOTES.set(host, Holder::Player(player), notes);
}

/// Brings a player's book up to date and sends it when something in it changed.
fn show(host: &mut dyn ServerHost, s: &mut Server, player: PlayerRef, world: bool, now: i64) {
    let id = player.uuid();
    if s.books.get(&id).is_none_or(|b| b.read < QUESTS.len()) {
        return;
    }
    let phase = score(host, "#phase", "bs").clamp(0, 250) as u8;
    // A place on the board that waited long enough gets a new order.
    if world {
        while s.books[&id].orders.len() < BOARD {
            let next = pick(s, id, phase);
            if let Some(book) = s.books.get_mut(&id) { book.orders.push(next); book.noted = false; }
        }
        for i in 0..BOARD {
            let due = s.books[&id].orders[i].3;
            if due != 0 && due <= now {
                let next = pick(s, id, phase);
                if let Some(book) = s.books.get_mut(&id) { book.orders[i] = next; book.noted = false; }
            }
        }
    }
    let name = player.name(host).unwrap_or_default();
    let state = State {
        world,
        phase,
        seeds: score(host, &name, "bs_seeds"),
        total: score(host, "#total", "bs"),
        step: score(host, "#step", "bs"),
        need: score(host, "#need", "bs"),
        levels: UPGRADES.iter().map(|u| score(host, &format!("#{}", u.id), "bs").clamp(0, 9) as u8).collect(),
        sets: ["#still", "#calm"].iter().map(|k| score(host, k, "bs") == 1).collect(),
        tune: score(host, "#tune", "bs").clamp(-1, 200).wrapping_add(1) as u8,
        trial: score(host, "#trial", "bs").clamp(0, 99) as u8,
        isles: crate::isles::waits(host),
        away: crate::isles::away(host, player),
        in_hall: in_hall(host, player),
        ..Default::default()
    };
    let Some(book) = s.books.get_mut(&id) else { return };
    let old = std::mem::take(&mut book.state);
    book.state = State {
        done: old.done, got: old.got, pins: old.pins, parts: old.parts, delivered: old.delivered,
        orders: book.orders.iter().map(|o| OrderView {
            order: o.0, count: o.1, seeds: o.2,
            // Told in steps of five seconds, so a waiting board isn't sent every second.
            wait: if o.3 == 0 { 0 } else { ((o.3 - now).max(1) as u16).div_ceil(5) * 5 },
        }).collect(),
        ..state
    };
    if !book.noted {
        book.noted = true;
        keep(host, book, id, now);
    }
    if book.sent.as_ref() != Some(&book.state)
        && let Some(view) = VIEW.get()
        && view.send(host, player, &book.state).is_ok()
    {
        book.sent = Some(book.state.clone());
    }
}

fn in_hall(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let world: &dyn mod_api::Host = host;
    let Some([x, y, z]) = player.entity().position(world) else { return false };
    x.abs() < 30.0 && (y - 100.0).abs() < 30.0 && (z - 20000.0).abs() < 30.0
        && player.dimension(world).is_some_and(|d| d.to_string() == "minecraft:overworld")
}

/// A new order that fits the phase, isn't on the board yet and asks for something that exists.
fn pick(s: &mut Server, player: u128, phase: u8) -> (u16, u16, u16, i64) {
    let taken: Vec<u16> = s.books.get(&player).map(|b| b.orders.iter().map(|o| o.0).collect()).unwrap_or_default();
    let fits: Vec<u16> = ORDERS.iter().enumerate()
        .filter(|(n, o)| o.from <= phase && phase < o.from.saturating_add(9) && !taken.contains(&(*n as u16)) && s.has(o.mods))
        .map(|(n, _)| n as u16).collect();
    let Some(&n) = fits.get(s.chance(fits.len())) else { return (0, ORDERS[0].count, ORDERS[0].seeds, 0) };
    let order = &ORDERS[n as usize];
    // Later in the game people ask for more and pay for it.
    let scale = 1 + s.chance(1 + (phase.saturating_sub(order.from) / 2) as usize) as u16;
    (n, order.count.saturating_mul(scale), order.seeds.saturating_mul(scale), 0)
}

fn obey(host: &mut dyn ServerHost, player: PlayerRef, act: &Act) {
    let (id, n) = (player.uuid(), act.n);
    let at = n.max(0) as usize;
    match act.what {
        act::LOOK => {
            if let Some(book) = server().books.get_mut(&id) { book.sent = None; }
        }
        act::CLAIM if at < QUESTS.len() => claim(host, id, at, act.m),
        act::CLAIM_ALL => {
            let ready: Vec<usize> = {
                let s = server();
                let Some(book) = s.books.get(&id) else { return };
                (0..QUESTS.len())
                    .filter(|&q| (n < 0 || QUESTS[q].chapter as i32 == n) && QUESTS[q].choice.is_empty())
                    .filter(|&q| bit(&book.state.done, q) && !bit(&book.state.got, q) && s.has(QUESTS[q].mods))
                    .take(40).collect()
            };
            for quest in ready { claim(host, id, quest, 0); }
        }
        act::BUY if at < OFFERS.len() => {
            if OFFERS[at].opens as i32 <= score(host, "#phase", "bs") && server().has(OFFERS[at].mods) {
                for _ in 0..act.m.clamp(1, 5) { run_as(host, id, &format!("act/buy/{at}")); }
            }
        }
        act::RAISE if at < UPGRADES.len() => { run_as(host, id, &format!("act/raise/{at}")); }
        act::ISLE => crate::isles::go(host, player, at),
        act::TRIAL if (1..=crate::data::TRIALS.len() as i32).contains(&n) => { run_as(host, id, &format!("trial/ask/{n}")); }
        // Whoever is there already gets no second helping of the safety that comes with arriving.
        act::HALL if !in_hall(host, player) => { run_as(host, id, "trial/move/0"); }
        act::HOME => { run_as(host, id, "trial/move/1"); }
        act::SWITCH if at < 3 => { run_as(host, id, &format!("act/switch/{at}")); }
        act::TUNE if at < 32 => { run_as(host, id, &format!("act/tune {{n:{n}}}")); }
        act::PIN if at < QUESTS.len() => {
            if let Some(book) = server().books.get_mut(&id) {
                let quest = at as u16;
                match book.state.pins.iter().position(|p| *p == quest) {
                    Some(i) => { book.state.pins.remove(i); }
                    None => {
                        book.state.pins.push(quest);
                        if book.state.pins.len() > 4 { book.state.pins.remove(0); }
                    }
                }
                book.noted = false;
            }
        }
        act::DELIVER if at < BOARD => deliver(host, player, at),
        act::SKIP if at < BOARD => {
            let mut s = server();
            let due = s.clock / 20 + WAIT / 2;
            if let Some(book) = s.books.get_mut(&id) && let Some(o) = book.orders.get_mut(at) && o.3 == 0 { o.3 = due; book.noted = false; }
        }
        _ => {}
    }
}

fn claim(host: &mut dyn ServerHost, id: u128, quest: usize, choice: i32) {
    let q = &QUESTS[quest];
    {
        let mut s = server();
        let there = s.has(q.mods);
        let Some(book) = s.books.get_mut(&id) else { return };
        if !there || !bit(&book.state.done, quest) || !set_bit(&mut book.state.got, quest) { return; }
    }
    if !run_as(host, id, &format!("claim/{quest}")) { return; }
    if let Some((item, count)) = q.choice.get(choice.max(0) as usize).or(q.choice.first()) {
        run_by(host, id, &format!("give @s {item} {count}"));
    }
}

fn deliver(host: &mut dyn ServerHost, player: PlayerRef, at: usize) {
    let id = player.uuid();
    let Some(&(n, count, seeds, 0)) = server().books.get(&id).and_then(|b| b.orders.get(at)) else { return };
    let item = ORDERS[n as usize].item;
    let Some(key) = Identifier::parse(item).ok().and_then(|i| host.item_key(&i)) else { return };
    let have: u32 = player.inventory(host).unwrap_or_default().iter()
        .filter(|s| s.item() == key).map(|s| s.count()).sum();
    if have < count as u32 || !run_by(host, id, &format!("clear @s {item} {count}")) { return; }
    run_by(host, id, &format!("scoreboard players add @s bs_seeds {seeds}"));
    run_by(host, id, &format!("experience add @s {} points", seeds * 4));
    let done = {
        let mut s = server();
        let due = s.clock / 20 + WAIT;
        let Some(book) = s.books.get_mut(&id) else { return };
        if let Some(o) = book.orders.get_mut(at) { o.3 = due; }
        book.state.delivered += 1;
        book.noted = false;
        book.state.delivered
    };
    for goal in crate::data::DELIVERIES.iter().filter(|g| g.0 <= done) {
        run_by(host, id, &format!("advancement grant @s only blockseed:q/{}", goal.1));
    }
    run_as(host, id, "act/paid");
}
