//! One screen for every Meta block. The server says what is on it, part by part, and this draws it.
//! This file is the same in every Meta mod: tools/kit.py copies it from metakit/.
#![allow(dead_code)]
use crate::base::*;
use crate::kit::*;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

/// What a part of the screen is.
pub mod kind {
    /// A light and a line that says what the block is doing. `n`: 0 good, 1 waiting, 2 bad.
    pub const STATUS: u8 = 0;
    /// A small title above what follows.
    pub const HEAD: u8 = 1;
    /// A place for an item. Without one, `text` names the item that is drawn faintly.
    pub const SLOT: u8 = 2;
    /// A bar from 0 to `most`, with `text` on the left and `word` on the right.
    pub const BAR: u8 = 3;
    pub const BUTTON: u8 = 4;
    pub const TEXT: u8 = 5;
    /// The next part starts a new line.
    pub const NEXT: u8 = 6;
    /// A creature: `id` its type.
    pub const CREATURE: u8 = 7;
}
pub const GOOD: i64 = 0;
pub const WAITS: i64 = 1;
pub const BAD: i64 = 2;

#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct Part {
    pub kind: u8, pub id: String, pub text: String, pub word: String,
    pub n: i64, pub most: i64, pub act: u8, pub arg: i64, pub on: bool, pub color: i32,
    /// Lines of the tooltip, as text keys or finished words.
    pub tip: Vec<String>,
}
impl Part {
    pub fn act(mut self, act: u8, arg: i64) -> Self { self.act = act; self.arg = arg; self }
    pub fn on(mut self, on: bool) -> Self { self.on = on; self }
    pub fn tip(mut self, tip: impl Into<String>) -> Self { self.tip.push(tip.into()); self }
    pub fn color(mut self, color: u32) -> Self { self.color = color as i32; self }
}
#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct View {
    pub open: bool, pub gone: bool,
    pub block: String, pub tint: i32, pub wide: i32,
    /// Whether the player's own things are shown below, to click into the block.
    pub bag: bool,
    pub parts: Vec<Part>,
}
impl View {
    pub fn new(block: &str, tint: u32) -> Self { Self { block: block.into(), tint: tint as i32, wide: 248, ..Self::default() } }
    pub fn add(&mut self, p: Part) -> &mut Self { self.parts.push(p); self }
    pub fn status(&mut self, mood: i64, text: &str, word: &str) { self.add(Part { kind: kind::STATUS, n: mood, text: text.into(), word: word.into(), ..Part::default() }); }
    pub fn head(&mut self, text: &str) { self.add(Part { kind: kind::HEAD, text: text.into(), ..Part::default() }); }
    pub fn text(&mut self, text: &str, word: &str) { self.add(Part { kind: kind::TEXT, text: text.into(), word: word.into(), ..Part::default() }); }
    pub fn next(&mut self) { self.add(Part { kind: kind::NEXT, ..Part::default() }); }
    pub fn bar(&mut self, text: &str, n: i64, most: i64, word: String, color: u32) { self.add(Part { kind: kind::BAR, text: text.into(), word, n, most, color: color as i32, ..Part::default() }); }
}
pub fn slot(t: &Thing, faint: &str) -> Part { Part { kind: kind::SLOT, id: if t.empty() { String::new() } else { t.id.clone() }, n: t.n, text: faint.into(), ..Part::default() } }
pub fn button(text: &str, act: u8, arg: i64) -> Part { Part { kind: kind::BUTTON, text: text.into(), act, arg, ..Part::default() } }

#[derive(PayloadCodec, Clone, Default, Debug, PartialEq)]
pub struct Ask { pub act: u8, pub arg: i64, pub more: bool }
pub const CLOSE: u8 = 255;
/// The stack in inventory slot `arg` was clicked.
pub const BAG: u8 = 254;

pub static VIEW: OnceLock<ToClient<View>> = OnceLock::new();
pub static ASK: OnceLock<ToServer<Ask>> = OnceLock::new();
pub fn join(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut p = payloads.registrar("1");
    let _ = VIEW.set(p.play_to_client_typed::<View>(PayloadId(format!("{}:view", crate::ID)), |view, _| {
        let mut news = NEWS.lock().unwrap();
        let open = view.open || news.as_ref().is_some_and(|n: &View| n.open);
        *news = Some(View { open, ..view });
        Ok(())
    }));
    let _ = ASK.set(p.play_to_server_typed::<Ask>(PayloadId(format!("{}:ask", crate::ID)), |ask, cx| {
        let who = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
        let mut jobs = JOBS.lock().unwrap();
        if jobs.len() < 512 { jobs.push((who, ask)); }
        Ok(())
    }));
}

// --- the server's side ---
struct Look { dim: &'static str, pos: Pos, sent: Option<View> }
static OPEN: LazyLock<Mutex<HashMap<u128, Look>>> = LazyLock::new(Default::default);
static JOBS: Mutex<Vec<(u128, Ask)>> = Mutex::new(Vec::new());
pub fn open(player: u128, dim: &'static str, pos: Pos) { OPEN.lock().unwrap().insert(player, Look { dim, pos, sent: None }); }
pub fn leave(player: u128) { OPEN.lock().unwrap().remove(&player); }
pub type Tell = fn(&mut dyn ServerHost, LevelRef, Pos, &str, PlayerRef) -> Option<View>;
pub type Obey = fn(&mut dyn ServerHost, LevelRef, Pos, &str, PlayerRef, Ask);
/// Once a tick: does what players clicked and tells them what changed.
pub fn tick(host: &mut dyn ServerHost, tell: Tell, obey: Obey) {
    let jobs = std::mem::take(&mut *JOBS.lock().unwrap());
    if jobs.is_empty() && OPEN.lock().unwrap().is_empty() { return; }
    let players: HashMap<u128, PlayerRef> = host.players().server_players().iter().map(|p| (p.uuid(), *p)).collect();
    let mut fresh = vec![];
    for (who, ask) in jobs {
        let Some(player) = players.get(&who) else { continue };
        if ask.act == CLOSE { leave(who); continue; }
        let Some((dim, pos)) = OPEN.lock().unwrap().get(&who).map(|l| (l.dim, l.pos)) else { continue };
        let Some(level) = host.level(dim).filter(|_| near(host, *player, dim, pos)) else { continue };
        let block = block_at(host, level, pos);
        obey(host, level, pos, &block, *player, ask);
        fresh.push(who);
    }
    let looks: Vec<(u128, &'static str, Pos, bool)> = OPEN.lock().unwrap().iter().map(|(who, l)| (*who, l.dim, l.pos, l.sent.is_none())).collect();
    for (who, dim, pos, first) in looks {
        if !first && now() % 5 != 0 && !fresh.contains(&who) { continue; }
        let Some(player) = players.get(&who) else { leave(who); continue };
        let level = host.level(dim).filter(|_| near(host, *player, dim, pos));
        let view = level.and_then(|l| { let block = block_at(host, l, pos); tell(host, l, pos, &block, *player) });
        let mut view = view.unwrap_or(View { gone: true, ..View::default() });
        view.open = first;
        {
            let mut open = OPEN.lock().unwrap();
            let Some(look) = open.get_mut(&who) else { continue };
            let bare = View { open: false, ..view.clone() };
            if view.gone { open.remove(&who); } else if look.sent.as_ref() == Some(&bare) { continue; } else { look.sent = Some(bare); }
        }
        if let Some(to) = VIEW.get() { let _ = to.send(host, *player, &view); }
    }
}
/// The place of a screen that belongs to no block, such as a book's.
pub const HAND: Pos = [0, -30_000, 0];
fn near(host: &dyn ServerHost, player: PlayerRef, dim: &str, pos: Pos) -> bool {
    if pos == HAND { return player.level(host).is_some_and(|l| l.dimension_id() == dim); }
    let (Some(level), Some(at)) = (player.level(host), player.entity().position_at(host, 1.0)) else { return false };
    level.dimension_id() == dim && (0..3).all(|i| (at[i] - f64::from(pos[i]) - 0.5).abs() < 10.0)
}

// --- the player's side ---
static NEWS: Mutex<Option<View>> = Mutex::new(None);
static SCREEN: Mutex<Option<Screen>> = Mutex::new(None);
pub fn with(host: &dyn ClientHost, run: impl FnOnce(&mut Screen)) -> Flow {
    if host.mod_screen() != Some(crate::ID) { return Flow::Continue; }
    let mut screen = SCREEN.lock().unwrap();
    let Some(screen) = screen.as_mut() else { return Flow::Continue };
    run(screen);
    Flow::Cancel
}
pub fn client_tick(host: &mut dyn ClientHost) {
    let news = NEWS.lock().unwrap().take();
    let mut screen = SCREEN.lock().unwrap();
    if host.local_player().is_none() { *screen = None; return; }
    let mut open = false;
    if let Some(view) = news {
        if view.gone { if let Some(s) = screen.as_mut() { s.close = true; } }
        else if view.open { *screen = Some(Screen { view, ..Screen::default() }); open = true; }
        else if let Some(s) = screen.as_mut() { s.view = view; }
    }
    let (mut asks, mut close) = (vec![], false);
    if let Some(s) = screen.as_mut() { asks = std::mem::take(&mut s.asks); close = s.close; }
    let shown = host.mod_screen() == Some(crate::ID);
    if screen.is_some() && !open && (close || !shown) { asks.push(Ask { act: CLOSE, ..Ask::default() }); *screen = None; }
    drop(screen);
    if open { host.mod_screen_open(crate::ID); } else if close && shown { host.mod_screen_close(crate::ID); }
    if let Some(to) = ASK.get() { for ask in asks { let _ = to.send(host, &ask); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit { Cover, Close, Do(u16), Bag(u16) }
#[derive(Default)]
pub struct Screen { pub view: View, asks: Vec<Ask>, close: bool, items: Items, spots: Spots<Hit>, scroll: f32, most: f32, age: f32, tip: Vec<(String, u32)> }

const CELL: f32 = 20.0;
fn say(host: &dyn ClientHost, items: &mut Items, key: &str, word: &str) -> String {
    let word = if word.contains(':') && !word.contains(' ') { word.split('+').map(|w| items.name(host, w)).collect::<Vec<_>>().join(" + ") } else { host.translate(word).unwrap_or_else(|| word.to_owned()) };
    let text = if key.contains(':') && !key.contains(' ') { items.name(host, key) } else { host.translate(&format!("{}.{key}", crate::ID)).unwrap_or_else(|| key.to_owned()) };
    text.replace("%s", &word)
}
impl Screen {
    /// Where each part goes in a column `w` wide, and how tall that is.
    fn plan(&mut self, d: &dyn DrawContext, host: &dyn ClientHost, w: f32) -> (Vec<Rect>, f32) {
        let (mut out, mut x, mut y, mut tall) = (vec![], 0.0f32, 0.0f32, 0.0f32);
        let parts = self.view.parts.clone();
        for p in &parts {
            let whole = |x: &mut f32, y: &mut f32, tall: &mut f32, h: f32, gap: f32| { if *x > 0.0 { *y += *tall + 3.0; } let r = [0.0, *y, w, h]; *x = 0.0; *y += h + gap; *tall = 0.0; r };
            let r = match p.kind {
                kind::STATUS => whole(&mut x, &mut y, &mut tall, 18.0, 5.0),
                kind::HEAD => { if x > 0.0 || y > 0.0 { if x > 0.0 { y += tall + 3.0; } x = 0.0; tall = 0.0; y += 2.0; } whole(&mut x, &mut y, &mut tall, 9.0, 2.0) }
                kind::BAR => whole(&mut x, &mut y, &mut tall, 16.0, 4.0),
                kind::TEXT => { let n = wrap(d, &say(host, &mut self.items, &p.text, &p.word), w).len() as f32; whole(&mut x, &mut y, &mut tall, n * 10.0, 3.0) }
                kind::NEXT => { if x > 0.0 { y += tall + 2.0; } x = 0.0; tall = 0.0; [0.0, y, 0.0, 0.0] }
                _ => {
                    let (pw, ph) = match p.kind { kind::SLOT => (CELL, CELL), kind::CREATURE => (52.0, 52.0), _ => (d.text_width(&say(host, &mut self.items, &p.text, &p.word)) + 14.0, 17.0) };
                    if x > 0.0 && x + pw > w { y += tall + 2.0; x = 0.0; tall = 0.0; }
                    let r = [x, y, pw, ph];
                    x += pw + if p.kind == kind::SLOT { 1.0 } else { 3.0 };
                    tall = tall.max(ph);
                    r
                }
            };
            out.push(r);
        }
        (out, if x > 0.0 { y + tall } else { (y - 3.0).max(0.0) })
    }
    pub fn draw(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        self.age += d.game_time_delta_ticks() / 20.0;
        self.tip.clear();
        self.spots.begin(mouse);
        let [sw, sh] = d.size();
        d.fill([0.0, 0.0, sw, sh], 0x9006_080C);
        let tint = self.view.tint as u32;
        let w = (self.view.wide as f32).min(sw - 12.0).floor();
        let inner = w - 16.0;
        let (rects, tall) = self.plan(d, host, inner);
        // The player's things stand beside the machine; in a narrow window they lie on its edge.
        let bag = if self.view.bag { 90.0 } else { 0.0 };
        let room = (sh - 12.0 - 38.0).max(40.0);
        let body = tall.min(room);
        let h = (38.0 + body).floor();
        let f = [((sw - w - bag) / 2.0).max(4.0).floor(), ((sh - h) / 2.0).floor(), w, h];
        self.spots.cover(f, Hit::Cover);
        panel(d, [f[0] - 1.0, f[1] - 1.0, w + 2.0, h + 2.0], BACK, mix(tint, 0xFF20_2832, 0.45));
        // The title.
        let [x, y, ..] = f;
        d.fill_gradient([x + 1.0, y, w - 2.0, 23.0], mix(0xFF26_303B, tint, 0.16), 0xFF1A_2129);
        d.fill([x, y + 23.0, w, 1.0], mix(tint, 0xFF20_2832, 0.45));
        let block = self.view.block.clone();
        self.items.draw(d, host, &block, [x + 5.0, y + 4.0], 16.0);
        let name = self.items.name(host, &block);
        d.text(&fit(d, &name, w - 56.0), [x + 26.0, y + 8.0], INK, true);
        let close = [x + w - 20.0, y + 4.0, 16.0, 16.0];
        let hot = self.spots.add(d, close, Hit::Close);
        if hot { d.fill(close, 0x30FF_FFFF); }
        let (c, m) = (if hot { INK } else { SOFT }, [close[0] + 8.0, close[1] + 8.0]);
        line(d, [m[0] - 3.0, m[1] - 3.0], [m[0] + 3.0, m[1] + 3.0], 1.4, c, c);
        line(d, [m[0] - 3.0, m[1] + 3.0], [m[0] + 3.0, m[1] - 3.0], 1.4, c, c);
        // The parts.
        let (left, top) = (x + 8.0, y + 30.0);
        self.most = (tall - body).max(0.0);
        self.scroll = self.scroll.clamp(0.0, self.most);
        let view = [x + 1.0, top - 1.0, w - 2.0, body + 2.0];
        if self.most > 0.0 {
            let _ = d.push_clip(view);
            let knob = (body * body / tall).max(12.0);
            d.fill([x + w - 5.0, top, 2.0, body], 0xFF0A_0D11);
            d.fill([x + w - 5.0, top + (body - knob) * self.scroll / self.most, 2.0, knob], DIM);
        }
        let parts = self.view.parts.clone();
        for (i, (p, r)) in parts.iter().zip(&rects).enumerate() {
            let r = [left + r[0], top + r[1] - self.scroll, r[2], r[3]];
            if r[1] + r[3] < view[1] || r[1] > view[1] + view[3] { continue; }
            self.part(d, host, i as u16, p, r, tint);
        }
        if self.most > 0.0 { let _ = d.pop_clip(); }
        if self.view.bag { let by = ((sh - 190.0) / 2.0).floor(); self.bag(d, host, [(x + w + 4.0).min(sw - 88.0), by.max(2.0), 86.0, 190.0], tint); }
        if !self.tip.is_empty() {
            let lines: Vec<Text> = self.tip.iter().map(|(t, c)| { let mut text = Text::literal(t.clone()); text.style.color = Some(format!("#{:06x}", c & 0xFF_FFFF).into()); text }).collect();
            let _ = d.gui_tooltip(&lines, mouse);
        }
    }
    fn part(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, i: u16, p: &Part, r: Rect, tint: u32) {
        let text = say(host, &mut self.items, &p.text, &p.word);
        let color = if p.color == 0 { tint } else { p.color as u32 };
        let mut hot = false;
        if p.act != 0 { hot = self.spots.add(d, r, Hit::Do(i)); } else if inside(r, self.spots.mouse) && !p.tip.is_empty() { hot = true; }
        match p.kind {
            kind::STATUS => {
                let c = [GREEN, GOLD, RED][(p.n.clamp(0, 2)) as usize];
                panel(d, r, PANEL, LINE);
                let pulse = if p.n == GOOD { 0.55 + 0.45 * (self.age * 3.0).sin().abs() } else { 1.0 };
                glow(d, [r[0] + 9.0, r[1] + 9.0], 6.0, alpha(c, 0.35 * pulse));
                d.fill([r[0] + 7.0, r[1] + 7.0, 4.0, 4.0], c);
                d.text(&fit(d, &text, r[2] - 22.0), [r[0] + 17.0, r[1] + 5.0], INK, false);
            }
            kind::HEAD => d.text(&text, [r[0], r[1]], SOFT, false),
            kind::TEXT => for (n, l) in wrap(d, &text, r[2]).iter().enumerate() { d.text(l, [r[0], r[1] + n as f32 * 10.0], DIM, false); },
            kind::BAR => {
                let word = say(host, &mut self.items, &p.word, "");
                d.text(&say(host, &mut self.items, &p.text, ""), [r[0], r[1]], SOFT, false);
                let tw = d.text_width(&word);
                d.text(&word, [r[0] + r[2] - tw, r[1]], INK, false);
                bar(d, [r[0], r[1] + 11.0, r[2], 4.0], p.n as f32 / p.most.max(1) as f32, color);
            }
            kind::BUTTON => {
                panel(d, r, if p.on { mix(RAISED, color, 0.35) } else if hot { mix(RAISED, INK, 0.12) } else { RAISED }, if p.on { color } else { LINE });
                text_mid(d, &text, r, if p.on || hot { INK } else { SOFT });
            }
            kind::SLOT => {
                panel(d, r, 0xFF14_191F, if p.on { color } else { 0xFF26_2F39 });
                let at = [r[0] + 2.0, r[1] + 2.0];
                if p.id.is_empty() {
                    if !p.text.is_empty() { self.items.draw(d, host, &p.text, at, 16.0); d.fill([r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], 0xC814_191F); }
                } else {
                    self.items.draw(d, host, &p.id, at, 16.0);
                    if p.n > 1 && p.most == 0 { let n = short(p.n as u64); let s = if n.len() > 2 { 0.65 } else { 0.8 }; d.text_scaled(&n, [r[0] + r[2] - 2.0 - d.text_width(&n) * s, r[1] + r[3] - 1.0 - 8.0 * s], INK, true, s); }
                }
                if p.most > 0 { bar(d, [r[0] + 1.0, r[1] + r[3] - 2.0, r[2] - 2.0, 1.0], p.n as f32 / p.most as f32, color); }
                if hot || (inside(r, self.spots.mouse) && !p.id.is_empty()) { d.fill([r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], 0x30FF_FFFF); if !p.id.is_empty() { let n = self.items.name(host, &p.id); self.tip.push((n, INK)); } hot = true; }
            }
            kind::CREATURE => {
                panel(d, r, 0xFF10_151A, LINE);
                let size = 20.0 * if p.most > 0 { p.most as f32 / 100.0 } else { 1.0 };
                let _ = d.entity(&GuiEntity::kind(p.id.clone()), GuiEntityView::new([r[0], r[1], r[0] + r[2], r[1] + r[3]], size, 0.0, GuiEntityLook::Turned { yaw: self.age * 40.0, pitch: 0.0 }));
            }
            _ => {}
        }
        if hot { for (n, t) in p.tip.iter().enumerate() { let (k, w) = t.split_once('|').unwrap_or((t, "")); let l = say(host, &mut self.items, k, w); self.tip.push((l, if n == 0 && self.tip.is_empty() { INK } else { SOFT })); } }
    }
    /// The player's own things: a click puts one into the block, with Shift the whole stack.
    fn bag(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, r: Rect, tint: u32) {
        self.spots.cover(r, Hit::Cover);
        panel(d, r, BACK, mix(tint, 0xFF20_2832, 0.3));
        let title = host.translate("container.inventory").unwrap_or_default();
        d.text(&fit(d, &title, r[2] - 12.0), [r[0] + 7.0, r[1] + 8.0], SOFT, false);
        let have = host.local_inventory().unwrap_or_default();
        for s in 0..36usize {
            // The hotbar is the last column.
            let (cx, cy) = if s < 9 { (3, s) } else { ((s - 9) / 9, (s - 9) % 9) };
            let r = [r[0] + 6.0 + cx as f32 * 18.0 + if s < 9 { 2.0 } else { 0.0 }, r[1] + 22.0 + cy as f32 * 18.0, 17.0, 17.0];
            d.fill(r, if s < 9 { 0xFF23_2C36 } else { 0xFF1B_222A });
            let Some(Some(stack)) = have.get(s) else { continue };
            if self.spots.add(d, r, Hit::Bag(s as u16)) { d.fill(r, 0x38FF_FFFF); self.tip.push((host.hover_name(stack), INK)); }
            d.item_stack(stack, [r[0] + 0.5, r[1] + 0.5], 16.0);
            d.gui_draw_item_decorations_with(stack, [r[0] + 0.5, r[1] + 0.5], None);
        }
    }
    pub fn pressed(&mut self, host: &dyn ClientHost, at: [f32; 2], more: bool) {
        match self.spots.at(at) {
            None | Some(Hit::Close) => self.close = true,
            Some(Hit::Cover) => return,
            Some(Hit::Do(i)) => { let Some(p) = self.view.parts.get(i as usize) else { return }; self.asks.push(Ask { act: p.act, arg: p.arg, more }); }
            Some(Hit::Bag(s)) => self.asks.push(Ask { act: BAG, arg: i64::from(s), more }),
        }
        sound(host, "minecraft:ui.button.click", 0.25, 1.3);
    }
    pub fn shut(&mut self) { self.close = true; }
    pub fn scrolled(&mut self, by: f32) { self.scroll = (self.scroll - by * 16.0).clamp(0.0, self.most); }
}
