//! The quest book's screen: chapters at the left, a map of quests to drag and zoom, a panel for the
//! open quest, and pages for the shop, the block's upgrades, orders, trials and settings.
use crate::data::*;
use crate::kit::*;
use crate::model::*;
use mod_api::client::widgets::{TextField, WidgetId, Widgets};
use mod_api::{ClientHost, DrawContext, Text};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Quests, Shop, Upgrades, Orders, Trials, Isles, Settings }
const PAGES: [(Page, &str, &str); 7] = [
    (Page::Quests, "quests", "minecraft:writable_book"),
    (Page::Shop, "shop", "minecraft:emerald"),
    (Page::Upgrades, "upgrades", "minecraft:grass_block"),
    (Page::Orders, "orders", "minecraft:paper"),
    (Page::Trials, "trials", "minecraft:iron_sword"),
    (Page::Isles, "isles", "minecraft:elytra"),
    (Page::Settings, "settings", "minecraft:comparator"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Cover, Page(Page), Chapter(u8), Quest(u16), Map, Close, Shut, Claim(u16), ClaimAll(i16), Pick(u8), Pin(u16),
    Jump(u16), Zoom(i8), Find, Found(u16), Buy(u16), Shelf(u8), Raise(u8), Deliver(u8), Skip(u8), Trial(u8), Isle(u8),
    Hall, Home, Switch(u8), Tune(u8), Side, Thing(&'static str), Field,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Status { Locked, Open, Ready, Got }

/// One quest's place on screen is this many pixels from the next at zoom 1.
const STEP: f32 = 40.0;
const NODE: f32 = 13.0;

pub struct Book {
    page: Page,
    pub chapter: u8,
    pub open: Option<u16>,
    choice: u8,
    cam: [f32; 2],
    zoom: f32,
    to_cam: [f32; 2],
    to_zoom: f32,
    /// The chapter the list at the left last moved to.
    listed: u8,
    fit: bool,
    side: f32,
    slide: f32,
    shown: Option<u16>,
    time: f32,
    spots: Spots<Hit>,
    items: Items,
    drag: Option<[f32; 2]>,
    moved: f32,
    side_at: f32,
    side_most: f32,
    text_at: f32,
    text_most: f32,
    page_at: f32,
    page_most: f32,
    shelf: u8,
    map: Rect,
    side_rect: Rect,
    detail: Rect,
    finding: bool,
    query: String,
    field: WidgetId,
    widgets: Widgets,
    pub acts: Vec<Act>,
    pub close: bool,
    here: Vec<bool>,
    mods: HashSet<String>,
    words: HashMap<&'static str, String>,
    have: HashMap<mod_api::ItemKey, u32>,
    counted: f32,
    tip: Vec<(String, u32)>,
}

pub fn word(host: &dyn ClientHost, key: &str) -> String {
    host.translate(&format!("blockseed.{key}")).unwrap_or_else(|| key.to_owned())
}
fn fill_in(line: &str, with: &[&str]) -> String {
    with.iter().fold(line.to_owned(), |line, w| line.replacen("%s", w, 1))
}
pub fn title(host: &dyn ClientHost, quest: u16) -> String {
    let q = &QUESTS[quest as usize];
    word(host, &format!("q.{}.{}", CHAPTERS[q.chapter as usize].id, q.id))
}
pub fn status(state: &State, quest: usize) -> Status {
    if bit(&state.got, quest) { return Status::Got; }
    if bit(&state.done, quest) { return Status::Ready; }
    if QUESTS[quest].deps.iter().all(|d| bit(&state.done, *d as usize)) { Status::Open } else { Status::Locked }
}
/// How much of what a quest asks for is there: what the server saw, or what the player carries.
pub fn progress(host: &dyn ClientHost, items: &mut Items, have: &HashMap<mod_api::ItemKey, u32>, state: &State, quest: usize) -> Option<(u32, u32)> {
    let q = &QUESTS[quest];
    if bit(&state.done, quest) { return None; }
    match q.kind {
        Kind::Many(need) => {
            let best = q.what.iter().filter_map(|i| items.key(host, i)).filter_map(|k| have.get(&k)).max().copied();
            Some((best.unwrap_or(0).min(need), need))
        }
        Kind::All => {
            let mask = state.parts.iter().find(|p| p.quest as usize == quest).map_or(0, |p| p.mask);
            Some((mask.count_ones(), q.what.len() as u32))
        }
        Kind::Event => q.id.strip_prefix("count_").and_then(|n| n.parse().ok())
            .map(|n: u32| ((state.total.max(0) as u32).min(n), n)),
        _ => None,
    }
}
pub fn carried(host: &dyn ClientHost) -> HashMap<mod_api::ItemKey, u32> {
    let mut have = HashMap::new();
    for stack in host.local_inventory().unwrap_or_default().into_iter().flatten() {
        *have.entry(stack.item()).or_insert(0) += stack.count();
    }
    have
}

impl Book {
    pub fn new(host: &dyn ClientHost) -> Self {
        let mut widgets = Widgets::new();
        let field = widgets.add_text_field(TextField::new([0.0; 4], 40));
        let mods: HashSet<String> = host.loaded_mod_ids().into_iter().collect();
        let there = |list: &[&str]| list.iter().all(|m| mods.contains(*m));
        let here = QUESTS.iter().map(|q| there(q.mods) && there(CHAPTERS[q.chapter as usize].mods)).collect();
        Self {
            page: Page::Quests, chapter: 0, open: None, choice: 0, cam: [0.0; 2], zoom: 1.0, to_cam: [0.0; 2], to_zoom: 1.0,
            fit: true, listed: u8::MAX, side: 0.0, slide: 0.0, shown: None, time: 0.0, spots: Spots::default(), items: Items::default(), drag: None, moved: 0.0,
            side_at: 0.0, side_most: 0.0, text_at: 0.0, text_most: 0.0, page_at: 0.0, page_most: 0.0, shelf: 0,
            map: [0.0; 4], side_rect: [0.0; 4], detail: [0.0; 4], finding: false, query: String::new(), field, widgets,
            acts: vec![], close: false, here, mods, words: HashMap::new(), have: HashMap::new(), counted: -1.0, tip: vec![],
        }
    }
    /// Opens where the player would go on: something to collect, or else the first open quest.
    pub fn arrive(&mut self, state: &State) {
        let find = |want: Status| (0..QUESTS.len()).find(|&q| self.here[q] && !QUESTS[q].optional && status(state, q) == want);
        if let Some(q) = find(Status::Ready).or_else(|| find(Status::Open)) {
            self.chapter = QUESTS[q].chapter;
        }
        self.fit = true;
    }
    pub fn refresh(&mut self) {
        self.close = false;
        self.fit = true;
        self.counted = -1.0;
        self.finding = false;
    }
    fn say(&mut self, host: &dyn ClientHost, key: &'static str) -> String {
        self.words.entry(key).or_insert_with(|| word(host, key)).clone()
    }
    fn act(&mut self, what: u8, n: i32, m: i32) { self.acts.push(Act { what, n, m }); }
    fn there(&self, mods: &[&str]) -> bool { mods.iter().all(|m| self.mods.contains(*m)) }
    fn button(&mut self, d: &mut dyn DrawContext, rect: Rect, text: &str, color: u32, hit: Option<Hit>) -> bool {
        let hot = hit.is_some_and(|hit| self.spots.add(d, rect, hit));
        let on = hit.is_some();
        let base = if on { mix(RAISED, color, if hot { 0.55 } else { 0.32 }) } else { PANEL };
        let [x, y, w, h] = rect;
        panel(d, rect, base, if on { mix(LINE, color, if hot { 1.0 } else { 0.7 }) } else { LINE });
        if on { d.fill([x + 1.0, y + 1.0, w - 2.0, 1.0], alpha(0xFFFF_FFFF, 0.14)); }
        let line = fit(d, text, w - 4.0);
        text_mid(d, &line, [x, y, w, h + 1.0], if on { INK } else { DIM });
        hot
    }
    fn slot(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, item: &'static str, count: u32, at: [f32; 2], edge: u32) -> bool {
        let rect = [at[0], at[1], 20.0, 20.0];
        let hot = self.spots.add(d, rect, Hit::Thing(item)) && inside(rect, self.spots.mouse);
        panel(d, rect, if hot { LINE } else { 0xFF11_161C }, if hot { INK } else { edge });
        self.items.draw(d, host, item, [at[0] + 2.0, at[1] + 2.0], 16.0);
        if count > 1 {
            let n = short(count as u64);
            let x = at[0] + 20.0 - d.text_width(&n);
            d.text(&n, [x, at[1] + 12.0], 0xFFFF_FFFF, true);
        }
        if hot { let name = self.items.name(host, item); self.tip = vec![(name, INK)]; }
        hot
    }
    fn seeds(&mut self, d: &mut dyn DrawContext, at: [f32; 2], text: &str, color: u32) -> f32 {
        d.sprite("blockseed:seed", [0.0, 0.0, 9.0, 9.0], [at[0], at[1] - 1.0, 9.0, 9.0], None);
        d.text(text, [at[0] + 11.0, at[1]], color, false);
        11.0 + d.text_width(text)
    }

    pub fn draw(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, mouse: [f32; 2]) {
        let dt = (d.game_time_delta_ticks() / 20.0).clamp(0.0, 0.1);
        self.time += dt;
        self.spots.begin(mouse);
        self.tip.clear();
        if self.counted < 0.0 || self.time - self.counted > 0.5 {
            self.have = carried(host);
            self.counted = self.time;
        }
        let [w, h] = d.size();
        d.blur_behind();
        d.fill([0.0, 0.0, w, h], 0x9006_080B);
        let m = if w > 640.0 { 14.0 } else { 5.0 };
        // On very large screens the book stays a book, in the middle.
        let (fw, fh) = ((w - 2.0 * m).min(860.0).floor(), (h - 2.0 * m).min(540.0).floor());
        let frame = [((w - fw) / 2.0).floor(), ((h - fh) / 2.0).floor(), fw, fh];
        self.spots.cover(frame, Hit::Cover);
        panel(d, [frame[0] - 1.0, frame[1] - 1.0, frame[2] + 2.0, frame[3] + 2.0], BACK, 0xFF3B_4857);
        let top = 24.0;
        let body = [frame[0], frame[1] + top, frame[2], frame[3] - top];
        if !state.world {
            self.head(d, host, state, [frame[0], frame[1], frame[2], top], false);
            let lines = { let t = self.say(host, "elsewhere"); wrap(d, &t, 260.0_f32.min(body[2] - 20.0)) };
            for (i, l) in lines.iter().enumerate() {
                text_mid(d, l, [body[0], body[1] + body[3] / 2.0 - 5.0 * lines.len() as f32 + 11.0 * i as f32, body[2], 10.0], SOFT);
            }
            return;
        }
        match self.page {
            Page::Quests => self.quests(d, host, state, body, dt),
            _ => {
                let pad = 8.0;
                let inner = [body[0] + pad, body[1] + 6.0, body[2] - 2.0 * pad, body[3] - 10.0];
                match self.page {
                    Page::Shop => self.shop(d, host, state, inner),
                    Page::Upgrades => self.upgrades(d, host, state, inner),
                    Page::Orders => self.orders(d, host, state, inner),
                    Page::Trials => self.trials(d, host, state, inner),
                    Page::Isles => self.isles(d, host, state, inner),
                    _ => self.settings(d, host, state, inner),
                }
            }
        }
        self.head(d, host, state, [frame[0], frame[1], frame[2], top], true);
        if self.finding { self.search(d, host, state, frame); }
        if !self.tip.is_empty() {
            let lines: Vec<Text> = self.tip.iter().map(|(t, c)| {
                let mut text = Text::literal(t.clone());
                text.style.color = Some(format!("#{:06x}", c & 0xFF_FFFF).into());
                text
            }).collect();
            let _ = d.gui_tooltip(&lines, mouse);
        }
    }

    fn head(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, [x, y, w, h]: Rect, tabs: bool) {
        d.fill_gradient([x + 1.0, y, w - 2.0, h], 0xFF26_303B, 0xFF1A_2129);
        d.fill([x, y + h - 1.0, w, 1.0], 0xFF3B_4857);
        let mut right = x + w - 18.0;
        let hot = self.spots.add(d, [right, y + 4.0, 14.0, 15.0], Hit::Close);
        let c = if hot { RED } else { SOFT };
        line(d, [right + 4.0, y + 8.0], [right + 11.0, y + 15.0], 1.6, c, c);
        line(d, [right + 11.0, y + 8.0], [right + 4.0, y + 15.0], 1.6, c, c);
        if !tabs { return; }
        let amount = short(state.seeds.max(0) as u64);
        right -= d.text_width(&amount) + 17.0;
        self.seeds(d, [right, y + 8.0], &amount, GOLD);
        right -= 8.0;
        let wide = w > 560.0;
        for (page, key, icon) in PAGES.iter().rev() {
            let name = self.say(host, match *key {
                "quests" => "page.quests", "shop" => "page.shop", "upgrades" => "page.upgrades",
                "orders" => "page.orders", "trials" => "page.trials", "isles" => "page.isles", _ => "page.settings",
            });
            let on = self.page == *page;
            let tw = if wide || on { d.text_width(&name) + 25.0 } else { 20.0 };
            right -= tw + 2.0;
            let rect = [right, y + 2.0, tw, h - 3.0];
            let hot = self.spots.add(d, rect, Hit::Page(*page));
            if on { d.fill([right, y + 2.0, tw, h - 3.0], BACK); d.fill([right, y + 2.0, tw, 1.0], GREEN); }
            else if hot { d.fill([right, y + 2.0, tw, h - 3.0], 0x30FF_FFFF); }
            self.items.draw(d, host, icon, [right + 3.0, y + 5.0], 14.0);
            if wide || on { d.text(&name, [right + 20.0, y + 8.0], if on { INK } else { SOFT }, false); }
            else if hot { self.tip = vec![(name, INK)]; }
            let mark = match page {
                Page::Trials => state.trial > 0,
                Page::Isles => ISLES.iter().any(|i| state.phase >= i.opens && !bit(&state.done, i.quest as usize)),
                Page::Orders => state.orders.iter().any(|o| o.wait == 0 && self.count(host, ORDERS[o.order as usize].item) >= o.count as u32),
                _ => false,
            };
            if mark { shape(d, Shape::Circle, [right + tw - 3.0, y + 5.0], 2.5, GOLD, GOLD); }
        }
        // What the block is at, at the left.
        let left = x + 5.0;
        let room = right - left - 6.0;
        if let Some(p) = PHASES.get(state.phase as usize) && room > 40.0 {
            self.items.draw(d, host, p.icon, [left, y + 4.0], 15.0);
            let name = word(host, &format!("phase.{}", p.id));
            let part = if state.need > 0 { state.step as f32 / state.need as f32 } else { 1.0 };
            let line = fit(d, &name, room - 20.0);
            d.text(&line, [left + 19.0, y + 5.0], p.color, false);
            bar(d, [left + 19.0, y + 15.0, (room - 22.0).min(110.0), 3.0], part, p.color);
            if inside([left, y, room.min(130.0), h], self.spots.mouse) {
                let blocks = if state.need > 0 { fill_in(&word(host, "phase_line"), &[&state.step.to_string(), &state.need.to_string()]) } else { word(host, "phase_last") };
                let all = fill_in(&word(host, "phase_total"), &[&state.total.to_string()]);
                self.tip = vec![(name, p.color), (blocks, SOFT), (all, SOFT)];
            }
        }
    }
    fn count(&mut self, host: &dyn ClientHost, item: &str) -> u32 {
        self.items.key(host, item).and_then(|k| self.have.get(&k)).copied().unwrap_or(0)
    }

    // --- the quests page ---

    fn quests(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, body: Rect, dt: f32) {
        let wide = body[2] >= 560.0;
        let (thin, full) = (25.0, 128.0);
        let over = !self.finding && inside(self.side_rect, self.spots.mouse);
        let goal = if wide || over { 1.0 } else { 0.0 };
        self.side += (goal - self.side) * ease(dt, 16.0);
        if (goal - self.side).abs() < 0.01 { self.side = goal; }
        let side = thin + (full - thin) * self.side;
        let left = if wide { full } else { thin };
        self.map = [body[0] + left, body[1], body[2] - left, body[3]];
        let open = if self.open.is_some() { 1.0 } else { 0.0 };
        self.slide += (open - self.slide) * ease(dt, 14.0);
        if self.open.is_some() { self.shown = self.open; }
        if self.slide < 0.01 && self.open.is_none() { self.slide = 0.0; self.shown = None; }
        let dw = (body[2] * 0.42).clamp(150.0, 210.0);
        self.draw_map(d, host, state, dt, dw);
        if let Some(q) = self.shown {
            let rect = [body[0] + body[2] - dw * self.slide, body[1], dw, body[3]];
            if d.push_clip([body[0] + left, body[1], body[2] - left, body[3]]).is_ok() {
                self.draw_detail(d, host, state, q as usize, rect);
                let _ = d.pop_clip();
            }
        }
        self.side_rect = [body[0], body[1], side, body[3]];
        self.draw_side(d, host, state, self.side_rect, wide);
    }

    fn chapter_count(&self, state: &State, chapter: u8) -> (u32, u32, u32) {
        QUESTS.iter().enumerate().filter(|(n, q)| q.chapter == chapter && self.here[*n]).fold((0, 0, 0), |(all, done, ready), (n, _)| {
            let s = status(state, n);
            (all + 1, done + u32::from(s >= Status::Ready), ready + u32::from(s == Status::Ready))
        })
    }

    fn draw_side(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, rect: Rect, wide: bool) {
        let [x, y, w, h] = rect;
        self.spots.cover(rect, Hit::Side);
        if !wide && self.side > 0.0 { d.fill_gradient([x + w, y, 5.0, h], 0x5000_0000, 0x5000_0000); }
        d.fill(rect, 0xFF13_181E);
        d.fill([x + w - 1.0, y, 1.0, h], LINE);
        if d.push_clip(rect).is_err() { return; }
        let (mut at, mut group) = (y + 3.0 - self.side_at, u8::MAX);
        let (sel_top, mut sel) = (at, 0.0);
        for (n, c) in CHAPTERS.iter().enumerate() {
            let (all, done, ready) = self.chapter_count(state, n as u8);
            if all == 0 { continue; }
            if c.group != group {
                if group != u8::MAX || self.side > 0.5 {
                    if self.side > 0.5 {
                        let name = word(host, &format!("group.{}", c.group));
                        d.text_scaled(&name, [x + 6.0, at + 3.0], alpha(DIM, self.side), false, 0.75);
                    } else { d.fill([x + 5.0, at + 5.0, 14.0, 1.0], LINE); }
                }
                group = c.group;
                at += 11.0;
            }
            let row = [x + 1.0, at, w - 3.0, 19.0];
            let hot = self.spots.add(d, row, Hit::Chapter(n as u8));
            let on = self.chapter == n as u8;
            if on { sel = at - sel_top; }
            if on { d.fill(row, mix(0xFF13_181E, c.color, 0.22)); d.fill([x + 1.0, at, 2.0, 19.0], c.color); }
            else if hot { d.fill(row, 0x22FF_FFFF); }
            self.items.draw(d, host, c.icon, [x + 5.0, at + 2.0], 15.0);
            if self.side > 0.3 {
                let name = word(host, &format!("ch.{}", c.id));
                let count = format!("{done}/{all}");
                let cw = d.text_width(&count) * 0.75;
                let name = fit(d, &name, w - 34.0);
                d.text(&name, [x + 24.0, at + 3.0], alpha(if on { INK } else { SOFT }, self.side), false);
                bar(d, [x + 24.0, at + 14.0, w - 34.0 - cw, 2.0], done as f32 / all as f32, if done == all { GREEN } else { c.color });
                d.text_scaled(&count, [x + w - 6.0 - cw, at + 12.0], alpha(DIM, self.side), false, 0.75);
            } else if hot {
                let name = word(host, &format!("ch.{}", c.id));
                self.tip = vec![(name, c.color), (format!("{done}/{all}"), SOFT)];
            }
            if ready > 0 {
                let c = [x + 20.0, at + 4.5];
                shape(d, Shape::Circle, c, 3.6, 0xFF13_181E, 0xFF13_181E);
                shape(d, Shape::Circle, c, 2.7, GOLD, GOLD);
            } else if done == all && self.side < 0.3 {
                let c = [x + 20.0, at + 15.0];
                shape(d, Shape::Circle, c, 2.7, GREEN, GREEN);
            }
            at += 20.0;
        }
        self.side_most = (at + self.side_at - y - h + 3.0).max(0.0);
        // A chapter that opens comes into view in the list.
        if self.listed != self.chapter {
            self.listed = self.chapter;
            if sel < self.side_at + 4.0 || sel + 24.0 > self.side_at + h { self.side_at = sel - h / 2.0; }
        }
        self.side_at = self.side_at.clamp(0.0, self.side_most);
        if self.side_most > 0.0 {
            let len = h * h / (h + self.side_most);
            d.fill([x + w - 2.0, y + (h - len) * self.side_at / self.side_most, 1.0, len], DIM);
        }
        let _ = d.pop_clip();
    }

    /// The chapter's bounds in map steps.
    fn bounds(&self) -> [f32; 4] {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for (n, q) in QUESTS.iter().enumerate() {
            if q.chapter == self.chapter && self.here[n] {
                b = [b[0].min(q.at[0]), b[1].min(q.at[1]), b[2].max(q.at[0]), b[3].max(q.at[1])];
            }
        }
        if b[0] > b[2] { [0.0; 4] } else { b }
    }
    fn screen_at(&self, at: [f32; 2]) -> [f32; 2] {
        let [x, y, w, h] = self.map;
        [x + w / 2.0 + (at[0] * STEP - self.cam[0]) * self.zoom, y + h / 2.0 + (at[1] * STEP - self.cam[1]) * self.zoom]
    }

    fn draw_map(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, dt: f32, panel_w: f32) {
        let map = self.map;
        let [x, y, w, h] = map;
        let chapter = &CHAPTERS[self.chapter as usize];
        if self.fit {
            let b = self.bounds();
            let (bw, bh) = ((b[2] - b[0]) * STEP + 62.0, (b[3] - b[1]) * STEP + 46.0);
            // The name above and the buttons below keep their room.
            self.to_zoom = (w / bw).min((h - 48.0) / bh).clamp(0.45, 1.5);
            self.to_cam = [(b[0] + b[2]) / 2.0 * STEP, (b[1] + b[3]) / 2.0 * STEP - 4.0 / self.to_zoom];
            if self.open.is_some() { self.to_cam[0] += panel_w * 0.4 / self.to_zoom; }
            if self.time < 0.2 { self.cam = self.to_cam; self.zoom = self.to_zoom * 0.92; }
            self.fit = false;
        }
        let t = ease(dt, 13.0);
        self.zoom += (self.to_zoom - self.zoom) * t;
        for i in 0..2 { self.cam[i] += (self.to_cam[i] - self.cam[i]) * t; }
        if d.push_clip(map).is_err() { return; }
        self.spots.cover(map, Hit::Map);
        // The ground: the chapter's own block, far back and dark, moving a little with the map.
        d.fill(map, 0xFF0F_1318);
        let tile = 32.0;
        let off = [(-self.cam[0] * 0.35 * self.zoom).rem_euclid(tile), (-self.cam[1] * 0.35 * self.zoom).rem_euclid(tile)];
        d.tiled_sprite(chapter.back, [x + off[0] - tile, y + off[1] - tile, w + 2.0 * tile, h + 2.0 * tile], tile, 0xFF3A_3F45);
        d.fill_gradient([x, y, w, h * 0.5], 0xE00E_1217, 0x900E_1217);
        d.fill_gradient([x, y + h * 0.5, w, h * 0.5], 0x900E_1217, 0xE80E_1217);
        glow(d, [x + w / 2.0, y + h * 0.45], w.min(h) * 0.75, alpha(chapter.color, 0.10));
        let ids: Vec<usize> = (0..QUESTS.len()).filter(|&n| QUESTS[n].chapter == self.chapter && self.here[n]).collect();
        let hovered = match self.spots.hot { Some(Hit::Quest(q)) => Some(q as usize), _ => None };
        let focus = hovered.or(self.open.map(|q| q as usize));
        // Lines first, so the quests lie on top of them.
        for pass in 0..2 {
            for &n in &ids {
                for &dep in QUESTS[n].deps {
                    let dep = dep as usize;
                    if QUESTS[dep].chapter != self.chapter || !self.here[dep] { continue; }
                    let lit = focus == Some(n) || focus == Some(dep);
                    if lit != (pass == 1) { continue; }
                    let (a, b) = (self.screen_at(QUESTS[dep].at), self.screen_at(QUESTS[n].at));
                    let (from, to) = (status(state, dep), status(state, n));
                    let thick = (2.4 * self.zoom).max(1.4);
                    let (ca, cb) = if to >= Status::Ready { (chapter.color, chapter.color) }
                        else if from >= Status::Ready { (chapter.color, mix(LINE, chapter.color, 0.45)) }
                        else { (0xFF34_3E4A, 0xFF34_3E4A) };
                    line(d, a, b, thick + 2.0, 0xC007_090C, 0xC007_090C);
                    if lit { line(d, a, b, thick + 0.8, mix(ca, 0xFFFF_FFFF, 0.55), mix(cb, 0xFFFF_FFFF, 0.55)); }
                    else { line(d, a, b, thick, ca, cb); }
                    // Small lights run along the lines that lead on.
                    if from >= Status::Ready && to == Status::Open {
                        let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt().max(1.0);
                        let run = (self.time * 26.0 * self.zoom / len).fract();
                        let p = [a[0] + (b[0] - a[0]) * run, a[1] + (b[1] - a[1]) * run];
                        glow(d, p, 5.0 * self.zoom, alpha(0xFFFF_FFFF, 0.5 * (1.0 - (2.0 * run - 1.0).abs())));
                    }
                }
            }
        }
        for &n in &ids { self.node(d, host, state, n, hovered == Some(n)); }
        // The chapter's name and progress float over the map, on a shade that hides what lies under them.
        d.fill_gradient([x, y, w, 16.0], 0xF00E_1217, 0xB80E_1217);
        d.fill_gradient([x, y + 16.0, w, 18.0], 0xB80E_1217, 0x000E_1217);
        d.fill_gradient([x, y + h - 30.0, w, 30.0], 0x000E_1217, 0xE00E_1217);
        let (all, done, _) = self.chapter_count(state, self.chapter);
        let name = word(host, &format!("ch.{}", chapter.id));
        d.text(&name, [x + 8.0, y + 7.0], chapter.color, true);
        let line = word(host, &format!("ch.{}.text", chapter.id));
        let room = w - 16.0 - panel_w * self.slide;
        let line = fit(d, &line, room.max(60.0) / 0.75);
        d.text_scaled(&line, [x + 8.0, y + 18.0], DIM, false, 0.75);
        let foot = y + h - 17.0;
        bar(d, [x + 8.0, foot + 8.0, 70.0, 3.0], done as f32 / all.max(1) as f32, if done == all { GREEN } else { chapter.color });
        let percent = done * 100 / all.max(1);
        d.text_scaled(&format!("{done}/{all}  {percent}%"), [x + 8.0, foot], SOFT, true, 0.85);
        let mut left = x + 88.0;
        // Rewards with a choice wait for the player's own click.
        let ready = QUESTS.iter().enumerate().filter(|(n, q)| q.chapter == self.chapter && q.choice.is_empty() && self.there(q.mods) && status(state, *n) == Status::Ready).count();
        if ready > 0 {
            let text = fill_in(&self.say(host, "claim_all"), &[&ready.to_string()]);
            let bw = d.text_width(&text) + 12.0;
            self.button(d, [left, foot - 2.0, bw, 15.0], &text, GOLD, Some(Hit::ClaimAll(self.chapter as i16)));
            left += bw + 4.0;
        }
        let right = x + w - panel_w * self.slide - 5.0;
        if right - left > 62.0 {
            for (i, (label, hit)) in [("+", Hit::Zoom(1)), ("-", Hit::Zoom(-1)), ("[ ]", Hit::Zoom(0)), ("?", Hit::Find)].into_iter().enumerate() {
                let rect = [right - 16.0 * (i as f32 + 1.0), foot - 2.0, 15.0, 15.0];
                let hot = self.button(d, rect, if matches!(label, "?" | "[ ]") { "" } else { label }, 0xFF6F_7F90, Some(hit));
                if label == "[ ]" {
                    let [a, b] = [rect[0] + 3.0, rect[1] + 3.0];
                    for (cx, cy, dx, dy) in [(0.0, 0.0, 1.0, 1.0), (9.0, 0.0, -1.0, 1.0), (0.0, 9.0, 1.0, -1.0), (9.0, 9.0, -1.0, -1.0)] {
                        let (x0, y0) = (a + cx, b + cy);
                        d.fill([if dx > 0.0 { x0 } else { x0 - 3.0 }, if dy > 0.0 { y0 } else { y0 - 1.0 }, 3.0, 1.0], INK);
                        d.fill([if dx > 0.0 { x0 } else { x0 - 1.0 }, if dy > 0.0 { y0 } else { y0 - 3.0 }, 1.0, 3.0], INK);
                    }
                }
                if label == "?" {
                    let c = [rect[0] + 6.5, rect[1] + 6.5];
                    shape(d, Shape::Circle, c, 3.8, INK, INK);
                    shape(d, Shape::Circle, c, 2.5, RAISED, RAISED);
                    line_at(d, [c[0] + 2.6, c[1] + 2.6], [c[0] + 5.6, c[1] + 5.6]);
                }
                if hot { let key = match i { 0 => "zoom_in", 1 => "zoom_out", 2 => "zoom_fit", _ => "find" }; self.tip = vec![(self.say(host, key), INK)]; }
            }
        }
        let _ = d.pop_clip();
    }

    fn node(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, n: usize, hot: bool) {
        let q = &QUESTS[n];
        let c = self.screen_at(q.at);
        let r = NODE * q.size * self.zoom * if hot { 1.1 } else { 1.0 };
        let [x, y, w, h] = self.map;
        if c[0] < x - 2.0 * r || c[0] > x + w + 2.0 * r || c[1] < y - 2.0 * r || c[1] > y + h + 2.0 * r { return; }
        let color = CHAPTERS[q.chapter as usize].color;
        let s = status(state, n);
        let pulse = 0.5 + 0.5 * (self.time * 4.0).sin();
        if s == Status::Ready { glow(d, c, r * (1.9 + 0.25 * pulse), alpha(GOLD, 0.55)); }
        else if s == Status::Open { glow(d, c, r * 1.6, alpha(color, 0.22)); }
        let (rim, top, bottom) = match s {
            Status::Got => (GREEN, 0xFF2A_4A33, 0xFF1B_3324),
            Status::Ready => (mix(GOLD, 0xFFFF_FFFF, 0.35 * pulse), 0xFF5A_4A24, 0xFF3A_2F18),
            Status::Open => (mix(color, 0xFFFF_FFFF, 0.15), 0xFF38_444F, 0xFF25_2E37),
            Status::Locked => (0xFF45_505C, 0xFF20_262D, 0xFF17_1C22),
        };
        let rim = if hot || self.open == Some(n as u16) { 0xFFFF_FFFF } else { rim };
        shape(d, q.shape, [c[0], c[1] + 1.6 * self.zoom], r + 1.6 * self.zoom, 0x9000_0000, 0x9000_0000);
        shape(d, q.shape, c, r + 1.5 * self.zoom.max(0.7), rim, mix(rim, 0xFF00_0000, 0.25));
        shape(d, q.shape, c, r, top, bottom);
        let size = r * 1.24;
        self.items.draw(d, host, q.icon, [c[0] - size / 2.0, c[1] - size / 2.0], size);
        if s == Status::Locked { shape(d, q.shape, c, r, 0x6E14_191F, 0x6E14_191F); }
        let mark = [c[0] + r * 0.74, c[1] - r * 0.74];
        let k = 0.8 * self.zoom.max(0.75);
        match s {
            Status::Got => {
                shape(d, Shape::Circle, mark, 5.0 * k, 0xFF0F_2016, 0xFF0F_2016);
                shape(d, Shape::Circle, mark, 4.2 * k, GREEN, 0xFF45_A845);
                check(d, mark, k);
            }
            Status::Ready => {
                shape(d, Shape::Circle, mark, 5.4 * k, 0xFF2B_1F06, 0xFF2B_1F06);
                shape(d, Shape::Circle, mark, 4.6 * k, GOLD, 0xFFE0_9A20);
                line(d, [mark[0], mark[1] - 2.9 * k], [mark[0], mark[1] + 0.6 * k], 1.5 * k, 0xFF2B_1F06, 0xFF2B_1F06);
                line(d, [mark[0], mark[1] + 1.6 * k], [mark[0], mark[1] + 3.0 * k], 1.5 * k, 0xFF2B_1F06, 0xFF2B_1F06);
            }
            _ => {}
        }
        if state.pins.contains(&(n as u16)) {
            let p = [c[0] - r * 0.74, c[1] - r * 0.74];
            shape(d, Shape::Diamond, p, 3.6 * k, 0xFF0B_1420, 0xFF0B_1420);
            shape(d, Shape::Diamond, p, 2.6 * k, 0xFF6F_C3FF, 0xFF6F_C3FF);
        }
        let part = if s == Status::Open { progress(host, &mut self.items, &self.have, state, n) } else { None };
        if let Some((have, need)) = part && have > 0 && need > 1 {
            bar(d, [c[0] - r * 0.8, c[1] + r + 3.0 * self.zoom, r * 1.6, 2.0], have as f32 / need as f32, color);
        }
        self.spots.add(d, [c[0] - r, c[1] - r, 2.0 * r, 2.0 * r], Hit::Quest(n as u16));
        if hot {
            let (key, tone) = match s { Status::Got => ("state.got", GREEN), Status::Ready => ("state.ready", GOLD), Status::Open => ("state.open", SOFT), Status::Locked => ("state.locked", DIM) };
            let mut tip = vec![(title(host, n as u16), INK), (self.say(host, key), tone)];
            if let Some((have, need)) = part { tip[1].0 = format!("{}  {have}/{need}", tip[1].0); }
            if q.optional { tip.push((self.say(host, "optional"), 0xFF8F_B7E8)); }
            self.tip = tip;
        } else if self.zoom > 1.3 {
            let name = title(host, n as u16);
            let tw = d.text_width(&name) * 0.75;
            d.text_scaled(&name, [c[0] - tw / 2.0, c[1] + r + 5.0], if s == Status::Locked { DIM } else { SOFT }, true, 0.75);
        }
    }

    fn draw_detail(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, n: usize, rect: Rect) {
        let q = &QUESTS[n];
        let [x, y, w, h] = rect;
        let color = CHAPTERS[q.chapter as usize].color;
        let s = status(state, n);
        self.detail = rect;
        self.spots.cover(rect, Hit::Cover);
        d.fill_gradient([x - 7.0, y, 7.0, h], 0x3000_0000, 0x3000_0000);
        d.fill(rect, PANEL);
        d.fill([x, y, 1.0, h], mix(LINE, color, 0.6));
        d.fill_gradient([x + 1.0, y, w - 1.0, 40.0], mix(PANEL, color, 0.22), PANEL);
        let (left, inner) = (x + 8.0, w - 16.0);
        let foot = y + h - 23.0;
        let hot = self.spots.add(d, [x + w - 15.0, y + 3.0, 12.0, 12.0], Hit::Shut);
        let c = if hot { INK } else { DIM };
        line(d, [x + w - 12.0, y + 6.0], [x + w - 6.0, y + 12.0], 1.4, c, c);
        line(d, [x + w - 6.0, y + 6.0], [x + w - 12.0, y + 12.0], 1.4, c, c);
        let view = [x + 1.0, y, w - 14.0 * 0.0 - 1.0, foot - y - 3.0];
        if d.push_clip(view).is_err() { return; }
        let mut at = y + 8.0 - self.text_at;
        let icon = [left + 12.0, at + 11.0];
        let (rim, fill) = match s { Status::Got => (GREEN, 0xFF23_3F2C), Status::Ready => (GOLD, 0xFF4A_3C1E), Status::Open => (color, RAISED), Status::Locked => (DIM, RAISED) };
        shape(d, q.shape, icon, 13.0, rim, mix(rim, 0xFF00_0000, 0.25));
        shape(d, q.shape, icon, 11.8, fill, fill);
        self.items.draw(d, host, q.icon, [icon[0] - 8.0, icon[1] - 8.0], 16.0);
        let name = title(host, n as u16);
        let lines = wrap(d, &name, inner - 42.0);
        for l in &lines { d.text(l, [left + 30.0, at + 2.0], INK, true); at += 10.0; }
        let (key, tone) = match s { Status::Got => ("state.got", GREEN), Status::Ready => ("state.ready", GOLD), Status::Open => ("state.open", color), Status::Locked => ("state.locked", DIM) };
        let mut state_line = self.say(host, key);
        if q.optional { state_line = format!("{state_line}, {}", self.say(host, "optional").to_lowercase()); }
        d.text_scaled(&state_line, [left + 30.0, at + 3.0], tone, false, 0.8);
        at = (at + 15.0).max(y + 36.0 - self.text_at);
        let text = word(host, &format!("q.{}.{}.text", CHAPTERS[q.chapter as usize].id, q.id));
        for l in wrap(d, &text, inner) { d.text(&l, [left, at], SOFT, false); at += 10.0; }
        at += 5.0;
        // What has to come first.
        let missing: Vec<u16> = q.deps.iter().copied().filter(|p| !bit(&state.done, *p as usize)).collect();
        if !missing.is_empty() && s < Status::Ready {
            at = self.section(d, host, "needs", [left, at], inner);
            for dep in missing {
                let row = [left, at, inner, 13.0];
                let hot = self.spots.add(d, row, Hit::Jump(dep));
                if hot { d.fill(row, 0x22FF_FFFF); }
                self.items.draw(d, host, QUESTS[dep as usize].icon, [left + 1.0, at + 1.0], 11.0);
                let line = fit(d, &title(host, dep), inner - 16.0);
                d.text(&line, [left + 15.0, at + 3.0], if hot { INK } else { SOFT }, false);
                at += 14.0;
            }
            at += 3.0;
        }
        if !q.what.is_empty() {
            let key = match (q.kind, q.what.len()) {
                (Kind::Kill, _) => "task.kill", (Kind::Place, _) => "task.place", (Kind::All, _) => "task.all",
                (_, 1) => "task.one", _ => "task.any",
            };
            at = self.section(d, host, key, [left, at], inner);
            let mask = state.parts.iter().find(|p| p.quest as usize == n).map_or(0, |p| p.mask);
            let done = s >= Status::Ready;
            if q.what.len() == 1 || q.kind == Kind::All {
                let need = if let Kind::Many(n) = q.kind { n } else { 1 };
                for (i, item) in q.what.iter().enumerate() {
                    self.slot(d, host, item, 1, [left, at], LINE);
                    let there = done || (q.kind == Kind::All && mask >> i.min(30) & 1 == 1);
                    let name = if q.kind == Kind::Kill { word(host, &format!("foe.{}", item.rsplit(':').next().unwrap_or(item))) } else { self.items.name(host, item) };
                    let have = if there { need } else if matches!(q.kind, Kind::Kill | Kind::Place) { 0 } else { self.count(host, item).min(need) };
                    let count = format!("{have}/{need}");
                    let name = fit(d, &name, inner - 26.0 - d.text_width(&count) - 4.0);
                    d.text(&name, [left + 24.0, at + 3.0], if there { GREEN } else { INK }, false);
                    d.text(&count, [left + inner - d.text_width(&count), at + 3.0], if there { GREEN } else { DIM }, false);
                    bar(d, [left + 24.0, at + 14.0, inner - 24.0, 3.0], have as f32 / need as f32, if there { GREEN } else { color });
                    at += 23.0;
                }
            } else {
                let per = ((inner + 2.0) / 22.0).floor().max(1.0) as usize;
                for (i, item) in q.what.iter().enumerate().take(per * 3) {
                    let mine = !done && self.count(host, item) > 0;
                    self.slot(d, host, item, 1, [left + 22.0 * (i % per) as f32, at + 22.0 * (i / per) as f32], if mine { GREEN } else { LINE });
                }
                at += 22.0 * q.what.len().min(per * 3).div_ceil(per) as f32 + 1.0;
                if let Kind::Many(need) = q.kind {
                    let have = progress(host, &mut self.items, &self.have, state, n).map_or(need, |p| p.0);
                    d.text(&format!("{have}/{need}"), [left, at], DIM, false);
                    bar(d, [left + 40.0, at + 2.0, inner - 40.0, 3.0], have as f32 / need as f32, color);
                    at += 12.0;
                }
            }
            at += 3.0;
        } else if let Some((have, need)) = progress(host, &mut self.items, &self.have, state, n) {
            at = self.section(d, host, "progress", [left, at], inner);
            let count = format!("{have}/{need}");
            let room = inner - d.text_width(&count) - 6.0;
            bar(d, [left, at + 2.0, room, 4.0], have as f32 / need.max(1) as f32, color);
            d.text(&count, [left + inner - d.text_width(&count), at], SOFT, false);
            at += 14.0;
        }
        at = self.section(d, host, "reward", [left, at], inner);
        let mut tx = left;
        if q.seeds > 0 { tx += self.seeds(d, [tx, at + 1.0], &q.seeds.to_string(), GOLD) + 10.0; }
        if q.xp > 0 {
            self.items.draw(d, host, "minecraft:experience_bottle", [tx, at - 1.0], 10.0);
            d.text(&fill_in(&self.say(host, "xp"), &[&q.xp.to_string()]), [tx + 12.0, at + 1.0], 0xFF9F_E86A, false);
        }
        at += 13.0;
        let per = ((inner + 2.0) / 22.0).floor().max(1.0) as usize;
        for (i, (item, count)) in q.items.iter().enumerate() {
            self.slot(d, host, item, *count as u32, [left + 22.0 * (i % per) as f32, at + 22.0 * (i / per) as f32], LINE);
        }
        at += 22.0 * q.items.len().div_ceil(per) as f32;
        if !q.choice.is_empty() {
            at += 3.0;
            at = self.section(d, host, "pick", [left, at], inner);
            for (i, (item, count)) in q.choice.iter().enumerate() {
                let on = self.choice as usize == i && s != Status::Got;
                let p = [left + 24.0 * i as f32, at];
                self.slot(d, host, item, *count as u32, p, if on { GOLD } else { LINE });
                if s != Status::Got {
                    self.spots.cover([p[0], p[1], 20.0, 20.0], Hit::Pick(i as u8));
                    if inside([p[0], p[1], 20.0, 20.0], self.spots.mouse) { let name = self.items.name(host, item); self.tip = vec![(name, INK)]; }
                }
            }
            at += 24.0;
        }
        self.text_most = (at + self.text_at - (foot - 3.0)).max(0.0);
        self.text_at = self.text_at.clamp(0.0, self.text_most);
        let _ = d.pop_clip();
        if self.text_most > 0.0 {
            let len = view[3] * view[3] / (view[3] + self.text_most);
            d.fill([x + w - 2.0, y + (view[3] - len) * self.text_at / self.text_most, 1.0, len], DIM);
        }
        // The foot: collect, and keep it in sight.
        d.fill([x + 1.0, foot - 3.0, w - 1.0, 1.0], LINE);
        let pinned = state.pins.contains(&(n as u16));
        let mut bx = left;
        if s < Status::Ready {
            let hot = self.button(d, [left, foot + 1.0, 18.0, 16.0], "", if pinned { 0xFF6F_C3FF } else { 0xFF6F_7F90 }, Some(Hit::Pin(n as u16)));
            shape(d, Shape::Diamond, [left + 9.0, foot + 9.0], 4.0, if pinned { 0xFF8F_D3FF } else { SOFT }, if pinned { 0xFF4F_A3E8 } else { DIM });
            if hot { self.tip = vec![(self.say(host, if pinned { "unpin" } else { "pin" }), INK)]; }
            bx += 21.0;
        }
        let rect = [bx, foot + 1.0, left + inner - bx, 16.0];
        match s {
            Status::Ready => { let t = self.say(host, "claim"); self.button(d, rect, &t, GOLD, Some(Hit::Claim(n as u16))); }
            Status::Got => { let t = self.say(host, "claimed"); self.button(d, rect, &t, GREEN, None); check(d, [rect[0] + 9.0, rect[1] + 8.0], 1.1); }
            _ => { let t = self.say(host, if s == Status::Open { "not_yet" } else { "state.locked" }); self.button(d, rect, &t, DIM, None); }
        }
    }
    fn section(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, key: &'static str, at: [f32; 2], w: f32) -> f32 {
        let name = self.say(host, key).to_uppercase();
        d.text_scaled(&name, [at[0], at[1] + 1.0], DIM, false, 0.75);
        let used = d.text_width(&name) * 0.75 + 5.0;
        d.fill([at[0] + used, at[1] + 4.0, (w - used).max(0.0), 1.0], LINE);
        at[1] + 11.0
    }

    // --- search ---

    fn search(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, frame: Rect) {
        self.spots.cover(frame, Hit::Cover);
        d.fill(frame, 0xA006_080B);
        let w = 230.0_f32.min(frame[2] - 20.0);
        let (x, y) = ((frame[0] + (frame[2] - w) / 2.0).floor(), frame[1] + 30.0);
        let words: Vec<String> = self.query.to_lowercase().split_whitespace().map(str::to_owned).collect();
        let found: Vec<u16> = if words.is_empty() { vec![] } else {
            (0..QUESTS.len()).filter(|&n| self.here[n]).filter(|&n| {
                let text = format!("{} {}", title(host, n as u16), QUESTS[n].what.join(" ").replace('_', " ")).to_lowercase();
                words.iter().all(|w| text.contains(w.as_str()))
            }).map(|n| n as u16).take(((frame[3] - 70.0) / 18.0).max(1.0) as usize).collect()
        };
        let nothing = found.is_empty() && !words.is_empty();
        let h = 26.0 + 18.0 * if nothing { 1.0 } else { found.len() as f32 };
        panel(d, [x, y, w, h], PANEL, 0xFF5A_6B7D);
        self.spots.cover([x, y, w, h], Hit::Field);
        if let Some(field) = self.widgets.text_field_mut(self.field) { field.rect = [x + 4.0, y + 4.0, w - 8.0, 17.0]; }
        let _ = self.widgets.draw(d, host, self.spots.mouse);
        if self.query.is_empty() { let hint = self.say(host, "find_hint"); d.text(&hint, [x + 10.0, y + 9.0], DIM, false); }
        if nothing { let none = self.say(host, "find_none"); d.text(&none, [x + 10.0, y + 29.0], SOFT, false); }
        for (i, q) in found.into_iter().enumerate() {
            let row = [x + 3.0, y + 24.0 + 18.0 * i as f32, w - 6.0, 17.0];
            let hot = self.spots.add(d, row, Hit::Found(q));
            if hot { d.fill(row, 0x28FF_FFFF); }
            let quest = &QUESTS[q as usize];
            self.items.draw(d, host, quest.icon, [row[0] + 2.0, row[1] + 1.0], 14.0);
            let chapter = word(host, &format!("ch.{}", CHAPTERS[quest.chapter as usize].id));
            let cw = d.text_width(&chapter) * 0.75;
            let name = fit(d, &title(host, q), row[2] - cw - 30.0);
            let tone = match status(state, q as usize) { Status::Got => GREEN, Status::Ready => GOLD, Status::Open => INK, Status::Locked => DIM };
            d.text(&name, [row[0] + 20.0, row[1] + 5.0], tone, false);
            d.text_scaled(&chapter, [row[0] + row[2] - cw - 3.0, row[1] + 6.0], DIM, false, 0.75);
        }
    }

    // --- the other pages ---

    fn heading(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, key: &'static str, text: &'static str, [x, y, w, _]: Rect) -> f32 {
        let name = self.say(host, key);
        d.text(&name, [x, y + 1.0], INK, true);
        let line = self.say(host, text);
        let line = fit(d, &line, w / 0.8);
        d.text_scaled(&line, [x, y + 13.0], DIM, false, 0.8);
        y + 25.0
    }
    /// Starts a page's scrolling part; `None` when there is no room.
    fn scroll(&mut self, d: &mut dyn DrawContext, view: Rect, tall: f32) -> Option<f32> {
        self.page_most = (tall - view[3]).max(0.0);
        self.page_at = self.page_at.clamp(0.0, self.page_most);
        if self.page_most > 0.0 {
            d.scroll_area(view, self.page_at, self.page_most);
            let len = view[3] * view[3] / (view[3] + self.page_most);
            d.fill([view[0] + view[2] + 3.0, view[1], 2.0, view[3]], 0xFF11_161C);
            d.fill([view[0] + view[2] + 3.0, view[1] + (view[3] - len) * self.page_at / self.page_most, 2.0, len], DIM);
        }
        d.push_clip(view).ok().map(|()| view[1] - self.page_at)
    }

    fn shop(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, page: Rect) {
        let [x, y, w, h] = page;
        let top = self.heading(d, host, "page.shop", "shop.line", page);
        let mut cx = x;
        for (i, shelf) in SHELVES.iter().enumerate() {
            let name = word(host, &format!("shelf.{}", shelf.id));
            let on = self.shelf == i as u8;
            let cw = if w > 420.0 || on { d.text_width(&name) + 23.0 } else { 20.0 };
            let rect = [cx, top, cw, 16.0];
            let hot = self.spots.add(d, rect, Hit::Shelf(i as u8));
            panel(d, rect, if on { mix(RAISED, GREEN, 0.25) } else if hot { RAISED } else { PANEL }, if on { GREEN } else { LINE });
            self.items.draw(d, host, shelf.icon, [cx + 3.0, top + 1.5], 13.0);
            if cw > 21.0 { d.text(&name, [cx + 18.0, top + 4.0], if on { INK } else { SOFT }, false); } else if hot { self.tip = vec![(name, INK)]; }
            cx += cw + 3.0;
        }
        let offers: Vec<usize> = (0..OFFERS.len()).filter(|&n| OFFERS[n].shelf == self.shelf && self.there(OFFERS[n].mods)).collect();
        let columns = ((w + 4.0) / 128.0).floor().max(1.0);
        let cw = ((w + 4.0) / columns - 4.0).floor();
        let view = [x, top + 20.0, w, h - (top - y) - 20.0];
        let rows = (offers.len() as f32 / columns).ceil();
        let Some(from) = self.scroll(d, view, rows * 28.0) else { return };
        for (i, n) in offers.into_iter().enumerate() {
            let o = &OFFERS[n];
            let rect = [x + (i as f32 % columns) * (cw + 4.0), from + (i as f32 / columns).floor() * 28.0, cw, 25.0];
            let shut = state.phase < o.opens;
            let rich = state.seeds >= o.price as i32 && !shut;
            let hot = self.spots.add(d, rect, Hit::Buy(n as u16)) && inside(view, self.spots.mouse);
            panel(d, rect, if hot && rich { mix(RAISED, GREEN, 0.16) } else { PANEL }, if hot && rich { GREEN } else { LINE });
            self.items.draw(d, host, o.item, [rect[0] + 4.0, rect[1] + 4.0], 16.0);
            if o.count > 1 {
                let c = o.count.to_string();
                d.text(&c, [rect[0] + 22.0 - d.text_width(&c), rect[1] + 14.0], INK, true);
            }
            let name = self.items.name(host, o.item);
            let line = fit(d, &name, cw - 30.0);
            d.text(&line, [rect[0] + 25.0, rect[1] + 4.0], if shut { DIM } else { INK }, false);
            if shut {
                let phase = word(host, &format!("phase.{}", PHASES[o.opens as usize].id));
                let line = fit(d, &fill_in(&self.say(host, "opens"), &[&phase]), (cw - 28.0) / 0.8);
                d.text_scaled(&line, [rect[0] + 25.0, rect[1] + 15.0], DIM, false, 0.8);
                d.fill(rect, 0x6010_1418);
            } else { self.seeds(d, [rect[0] + 25.0, rect[1] + 14.0], &o.price.to_string(), if rich { GOLD } else { RED }); }
            if hot {
                self.tip = vec![(format!("{} ×{}", name, o.count), INK)];
                let more = if shut { None } else if rich { Some(("buy_tip", SOFT)) } else { Some(("poor", RED)) };
                if let Some((key, tone)) = more { let t = self.say(host, key); self.tip.push((t, tone)); }
            }
        }
        let _ = d.pop_clip();
    }

    fn upgrades(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, page: Rect) {
        let [x, y, w, h] = page;
        let top = self.heading(d, host, "page.upgrades", "up.line", page);
        let view = [x, top, w, h - (top - y)];
        let Some(from) = self.scroll(d, view, UPGRADES.len() as f32 * 37.0) else { return };
        for (n, u) in UPGRADES.iter().enumerate() {
            let rect = [x, from + 37.0 * n as f32, w, 34.0];
            let level = state.levels.get(n).copied().unwrap_or(0) as usize;
            let (shut, full) = (state.phase < u.opens, level >= u.prices.len());
            panel(d, rect, PANEL, if full { mix(LINE, GREEN, 0.6) } else { LINE });
            panel(d, [x + 5.0, rect[1] + 5.0, 24.0, 24.0], RAISED, LINE);
            self.items.draw(d, host, u.icon, [x + 8.0, rect[1] + 8.0], 18.0);
            let name = word(host, &format!("up.{}", u.id));
            d.text(&name, [x + 35.0, rect[1] + 5.0], if shut { DIM } else { INK }, false);
            let pips = x + 41.0 + d.text_width(&name);
            for i in 0..u.prices.len() {
                let c = if i < level { GREEN } else { 0xFF2B_343E };
                panel(d, [pips + 8.0 * i as f32, rect[1] + 6.0, 6.0, 6.0], c, if i < level { 0xFF2F_6B2C } else { LINE });
            }
            let bw = 74.0;
            let text = word(host, &format!("up.{}.text", u.id));
            for (i, l) in wrap(d, &text, (w - 45.0 - bw) / 0.8).iter().take(2).enumerate() {
                d.text_scaled(l, [x + 35.0, rect[1] + 16.0 + 8.0 * i as f32], SOFT, false, 0.8);
            }
            let b = [x + w - bw - 6.0, rect[1] + 9.0, bw, 16.0];
            if full { let t = self.say(host, "up.full"); self.button(d, b, &t, GREEN, None); }
            else if shut {
                let phase = word(host, &format!("phase.{}", PHASES[u.opens as usize].id));
                self.button(d, b, &phase, DIM, None);
                if inside(b, self.spots.mouse) { self.tip = vec![(fill_in(&self.say(host, "opens"), &[&phase]), SOFT)]; }
            } else {
                let price = u.prices[level];
                let rich = state.seeds >= price as i32;
                self.button(d, b, "", if rich { GREEN } else { DIM }, rich.then_some(Hit::Raise(n as u8)));
                let t = price.to_string();
                let tw = d.text_width(&t) + 11.0;
                self.seeds(d, [b[0] + (bw - tw) / 2.0, b[1] + 4.5], &t, if rich { GOLD } else { RED });
            }
        }
        let _ = d.pop_clip();
    }

    fn orders(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, page: Rect) {
        let [x, y, w, h] = page;
        let top = self.heading(d, host, "page.orders", "orders.line", page);
        let total = fill_in(&self.say(host, "orders.done"), &[&state.delivered.to_string()]);
        d.text(&total, [x + w - d.text_width(&total), y + 1.0], GOLD, false);
        let view = [x, top, w, h - (top - y)];
        let Some(from) = self.scroll(d, view, state.orders.len() as f32 * 39.0) else { return };
        for (n, o) in state.orders.iter().enumerate() {
            let rect = [x, from + 39.0 * n as f32, w, 36.0];
            if o.wait > 0 {
                panel(d, rect, 0xFF12_171D, LINE);
                let clock = format!("{}:{:02}", o.wait / 60, o.wait % 60);
                let t = fill_in(&self.say(host, "orders.wait"), &[&clock]);
                text_mid(d, &t, rect, DIM);
                continue;
            }
            let order = &ORDERS[o.order as usize];
            let have = self.count(host, order.item).min(o.count as u32);
            let full = have >= o.count as u32;
            panel(d, rect, if full { mix(PANEL, GOLD, 0.10) } else { PANEL }, if full { GOLD } else { LINE });
            self.slot(d, host, order.item, 1, [x + 7.0, rect[1] + 8.0], LINE);
            let bw = 62.0;
            let name = format!("{} × {}", o.count, self.items.name(host, order.item));
            let name = fit(d, &name, w - 48.0 - bw - 22.0);
            d.text(&name, [x + 34.0, rect[1] + 6.0], INK, false);
            let bar_w = (w - 48.0 - bw - 70.0).clamp(30.0, 160.0);
            bar(d, [x + 34.0, rect[1] + 20.0, bar_w, 4.0], have as f32 / o.count as f32, if full { GREEN } else { 0xFF6F_C3FF });
            d.text_scaled(&format!("{have}/{}", o.count), [x + 38.0 + bar_w, rect[1] + 19.0], if full { GREEN } else { SOFT }, false, 0.8);
            let price = o.seeds.to_string();
            let sx = x + w - bw - 24.0 - 14.0 - d.text_width(&price);
            self.seeds(d, [sx, rect[1] + 14.0], &price, GOLD);
            let b = [x + w - bw - 24.0, rect[1] + 10.0, bw, 16.0];
            let t = self.say(host, "orders.give");
            self.button(d, b, &t, if full { GOLD } else { DIM }, full.then_some(Hit::Deliver(n as u8)));
            let s = [x + w - 20.0, rect[1] + 10.0, 14.0, 16.0];
            let hot = self.button(d, s, "", 0xFF6F_7F90, Some(Hit::Skip(n as u8)));
            line(d, [s[0] + 4.0, s[1] + 5.0], [s[0] + 10.0, s[1] + 11.0], 1.4, SOFT, SOFT);
            line(d, [s[0] + 10.0, s[1] + 5.0], [s[0] + 4.0, s[1] + 11.0], 1.4, SOFT, SOFT);
            if hot { self.tip = vec![(self.say(host, "orders.skip"), INK)]; }
        }
        let _ = d.pop_clip();
    }

    fn trials(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, page: Rect) {
        let [x, y, w, h] = page;
        let top = self.heading(d, host, "page.trials", "trial.line", page);
        let (key, hit) = if state.in_hall { ("trial.home", Hit::Home) } else if state.trial > 0 { ("trial.join", Hit::Hall) } else { ("trial.visit", Hit::Hall) };
        let t = self.say(host, key);
        let bw = d.text_width(&t) + 14.0;
        self.button(d, [x + w - bw, y, bw, 16.0], &t, if state.trial > 0 { GOLD } else { 0xFF6F_C3FF }, Some(hit));
        let columns = if w > 400.0 { 3.0 } else { 2.0 };
        let cw = ((w + 5.0) / columns - 5.0).floor();
        let view = [x, top, w, h - (top - y)];
        let Some(from) = self.scroll(d, view, (TRIALS.len() as f32 / columns).ceil() * 71.0) else { return };
        for (n, t) in TRIALS.iter().enumerate() {
            let rect = [x + (n as f32 % columns) * (cw + 5.0), from + (n as f32 / columns).floor() * 71.0, cw, 66.0];
            let shut = state.phase < t.opens;
            let won = bit(&state.done, t.quest as usize);
            let runs = state.trial as usize == n + 1;
            let color = if shut { DIM } else { t.color };
            panel(d, rect, PANEL, if runs { GOLD } else { mix(LINE, color, 0.5) });
            d.fill_gradient([rect[0] + 1.0, rect[1] + 1.0, cw - 2.0, 30.0], mix(PANEL, color, 0.25), PANEL);
            let c = [rect[0] + 16.0, rect[1] + 17.0];
            shape(d, Shape::Star, c, 11.5, color, mix(color, 0xFF00_0000, 0.35));
            shape(d, Shape::Star, c, 10.0, RAISED, PANEL);
            self.items.draw(d, host, t.icon, [c[0] - 7.0, c[1] - 7.0], 14.0);
            let name = fit(d, &word(host, &format!("trial.{}", n + 1)), cw - 36.0);
            d.text(&name, [rect[0] + 31.0, rect[1] + 7.0], if shut { DIM } else { INK }, false);
            let boss = fit(d, &fill_in(&self.say(host, "trial.boss"), &[&word(host, &format!("boss.{}", t.boss))]), (cw - 36.0) / 0.8);
            d.text_scaled(&boss, [rect[0] + 31.0, rect[1] + 18.0], SOFT, false, 0.8);
            if won { check(d, [rect[0] + cw - 9.0, rect[1] + 9.0], 1.5); }
            let reward = fill_in(&self.say(host, "trial.pays"), &[&(4 * (n + 1)).to_string()]);
            d.text_scaled(&reward, [rect[0] + 7.0, rect[1] + 34.0], DIM, false, 0.8);
            let b = [rect[0] + 6.0, rect[1] + 45.0, cw - 12.0, 16.0];
            if shut {
                let phase = word(host, &format!("phase.{}", PHASES[t.opens as usize].id));
                let line = fill_in(&self.say(host, "opens"), &[&phase]);
                self.button(d, b, &line, DIM, None);
            } else {
                let label = self.say(host, if runs { "trial.runs" } else if won { "trial.again" } else { "trial.start" });
                self.button(d, b, &label, t.color, (state.trial == 0).then_some(Hit::Trial(n as u8 + 1)));
            }
        }
        let _ = d.pop_clip();
    }

    fn isles(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, page: Rect) {
        let [x, y, w, h] = page;
        let mut top = self.heading(d, host, "page.isles", "isle.line", [x, y, if state.away { w - 70.0 } else { w }, h]);
        if state.away {
            let t = self.say(host, "isle.home");
            let bw = d.text_width(&t) + 14.0;
            self.button(d, [x + w - bw, y, bw, 16.0], &t, 0xFF6F_C3FF, Some(Hit::Home));
        }
        top += 1.0;
        let columns = if w > 560.0 { 3.0 } else { 2.0 };
        let cw = ((w + 5.0) / columns - 5.0).floor();
        let tall = 74.0;
        let view = [x, top, w, h - (top - y)];
        let Some(from) = self.scroll(d, view, (ISLES.len() as f32 / columns).ceil() * (tall + 5.0)) else { return };
        for (n, isle) in ISLES.iter().enumerate() {
            let rect = [x + (n as f32 % columns) * (cw + 5.0), from + (n as f32 / columns).floor() * (tall + 5.0), cw, tall];
            let shut = state.phase < isle.opens;
            let (been, won) = (bit(&state.done, isle.quest as usize), bit(&state.done, isle.won as usize));
            let color = if shut { DIM } else { isle.color };
            panel(d, rect, PANEL, mix(LINE, color, 0.5));
            // The island floats in a strip of its own sky.
            let sky = [rect[0] + 1.0, rect[1] + 1.0, 88.0, tall - 2.0];
            d.fill_gradient(sky, if shut { 0xFF1A_2027 } else { mix(0xFF2B_4C7E, color, 0.12) }, if shut { PANEL } else { mix(0xFF7F_B4E6, color, 0.2) });
            let bob = if shut { 0.0 } else { (self.time * 1.1 + n as f32 * 1.7).sin() * 1.6 };
            d.sprite(&format!("blockseed:isle/{}", isle.id), [0.0, 0.0, 84.0, 64.0], [sky[0] + 2.0, sky[1] + 4.0 + bob, 84.0, 64.0], if shut { Some(0xFF11_161C) } else { None });
            let (left, room) = (rect[0] + 95.0, cw - 101.0);
            let name = fit(d, &word(host, &format!("isle.{}", isle.id)), room - if won { 12.0 } else { 0.0 });
            d.text(&name, [left, rect[1] + 7.0], if shut { DIM } else { INK }, false);
            if won { check(d, [rect[0] + cw - 9.0, rect[1] + 10.0], 1.5); }
            let about = word(host, &format!("isle.{}.text", isle.id));
            for (i, l) in wrap(d, &about, room / 0.8).iter().take(2).enumerate() { d.text_scaled(l, [left, rect[1] + 18.0 + 8.0 * i as f32], SOFT, false, 0.8); }
            let boss = fit(d, &fill_in(&self.say(host, "trial.boss"), &[&word(host, &format!("boss.{}", isle.boss_name))]), room / 0.8);
            d.text_scaled(&boss, [left, rect[1] + 36.0], if shut { DIM } else { mix(INK, color, 0.6) }, false, 0.8);
            let b = [left, rect[1] + tall - 21.0, room, 16.0];
            if shut {
                let phase = word(host, &format!("phase.{}", PHASES[isle.opens as usize].id));
                let line = fill_in(&self.say(host, "opens"), &[&phase]);
                self.button(d, b, &line, DIM, None);
                continue;
            }
            let wait = state.isles.get(n).copied().unwrap_or(0);
            let line = match wait { 0 => self.say(host, "isle.ready"), 255 => self.say(host, "isle.fight"), m => fill_in(&self.say(host, "isle.soon"), &[&m.to_string()]) };
            if been { let line = fit(d, &line, room / 0.8); d.text_scaled(&line, [left, rect[1] + 45.0], if wait == 0 { GOLD } else { DIM }, false, 0.8); }
            let label = self.say(host, if been { "isle.go" } else { "isle.first" });
            self.button(d, b, &label, isle.color, Some(Hit::Isle(n as u8)));
        }
        let _ = d.pop_clip();
    }

    fn settings(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, state: &State, page: Rect) {
        let [x, y, w, h] = page;
        let top = self.heading(d, host, "page.settings", "set.line", page);
        let last = state.phase as usize + 1 >= PHASES.len();
        let per = (w / 72.0).floor().max(1.0);
        let rows = (PHASES.len() as f32 / per).ceil();
        let view = [x, top, w, h - (top - y)];
        let Some(from) = self.scroll(d, view, 2.0 * 29.0 + 30.0 + if last { rows * 19.0 } else { 14.0 }) else { return };
        let mut at = from;
        for (n, key) in ["still", "calm"].into_iter().enumerate() {
            let rect = [x, at, w, 26.0];
            let hot = self.spots.add(d, rect, Hit::Switch(n as u8));
            panel(d, rect, if hot { RAISED } else { PANEL }, if hot { DIM } else { LINE });
            d.text(&word(host, &format!("set.{key}")), [x + 8.0, at + 4.0], INK, false);
            let line = fit(d, &word(host, &format!("set.{key}.text")), (w - 50.0) / 0.8);
            d.text_scaled(&line, [x + 8.0, at + 15.0], DIM, false, 0.8);
            let on = !state.sets.get(n).copied().unwrap_or(false);
            let s = [x + w - 32.0, at + 7.0, 24.0, 12.0];
            panel(d, s, if on { 0xFF2C_5B33 } else { 0xFF2A_3038 }, if on { GREEN } else { DIM });
            d.fill([if on { s[0] + 13.0 } else { s[0] + 2.0 }, s[1] + 2.0, 9.0, 8.0], if on { 0xFFD8_FFD2 } else { SOFT });
            at += 29.0;
        }
        at += 4.0;
        let name = self.say(host, "tune");
        d.text(&name, [x, at], INK, true);
        let line = self.say(host, if last { "tune.text" } else { "tune.later" });
        d.text_scaled(&line, [x, at + 11.0], DIM, false, 0.8);
        at += 24.0;
        if last {
            let cw = (w / per - 3.0).floor();
            for n in 0..PHASES.len() {
                let rect = [x + (n as f32 % per) * (cw + 3.0), at + (n as f32 / per).floor() * 19.0, cw, 16.0];
                let on = state.tune as usize == n;
                let hot = self.spots.add(d, rect, Hit::Tune(n as u8));
                let (icon, color) = if n == 0 { ("minecraft:nether_star", GREEN) } else { (PHASES[n - 1].icon, PHASES[n - 1].color) };
                panel(d, rect, if on { mix(RAISED, color, 0.35) } else if hot { RAISED } else { PANEL }, if on { color } else { LINE });
                self.items.draw(d, host, icon, [rect[0] + 2.0, rect[1] + 2.0], 12.0);
                let name = if n == 0 { self.say(host, "tune.all") } else { word(host, &format!("phase.{}", PHASES[n - 1].id)) };
                let name = fit(d, &name, cw - 18.0);
                d.text(&name, [rect[0] + 16.0, rect[1] + 4.0], if on { INK } else { SOFT }, false);
            }
        }
        let _ = d.pop_clip();
    }

    // --- input ---

    pub fn pressed(&mut self, host: &dyn ClientHost, state: &State, at: [f32; 2], button: i32, modifiers: u32) {
        let hit = self.spots.at(at);
        if button != 0 {
            if self.finding { self.end_search(host); } else { self.open = None; }
            return;
        }
        let click = |pitch: f32| sound(host, "minecraft:ui.button.click", 0.2, pitch);
        match hit {
            None => {}
            Some(Hit::Map) => { self.drag = Some(at); self.moved = 0.0; }
            Some(Hit::Cover | Hit::Side | Hit::Thing(_)) => { if self.finding { self.end_search(host); } }
            Some(Hit::Field) => { self.widgets.mouse_pressed(host, at, button, modifiers); }
            Some(Hit::Close) => { click(0.9); self.close = true; }
            Some(Hit::Shut) => { click(0.9); self.open = None; }
            Some(Hit::Page(page)) => { click(1.1); self.page = page; self.page_at = 0.0; self.fit = true; }
            Some(Hit::Chapter(c)) => { click(1.1); self.go(c); }
            Some(Hit::Quest(q)) => { self.drag = Some(at); self.moved = 0.0; click(1.3); self.pick(if self.open == Some(q) { None } else { Some(q) }); }
            Some(Hit::Jump(q) | Hit::Found(q)) => { click(1.2); self.end_search(host); self.page = Page::Quests; self.go(QUESTS[q as usize].chapter); self.pick(Some(q)); self.look_at(q); }
            Some(Hit::Claim(q)) => { self.act(act::CLAIM, q as i32, self.choice as i32); self.choice = 0; }
            Some(Hit::ClaimAll(c)) => self.act(act::CLAIM_ALL, c as i32, 0),
            Some(Hit::Pick(i)) => { click(1.2); self.choice = i; }
            Some(Hit::Pin(q)) => { click(1.2); self.act(act::PIN, q as i32, 0); }
            Some(Hit::Zoom(0)) => self.fit = true,
            Some(Hit::Zoom(z)) => { let [x, y, w, h] = self.map; self.zoom_by(z as f32 * 2.0, [x + w / 2.0, y + h / 2.0]); }
            Some(Hit::Find) => { click(1.2); self.begin_search(host); }
            Some(Hit::Shelf(s)) => { click(1.1); self.shelf = s; self.page_at = 0.0; }
            Some(Hit::Buy(n)) => {
                let o = &OFFERS[n as usize];
                let times = if modifiers & 1 != 0 { (state.seeds / (o.price as i32).max(1)).clamp(1, 5) } else { 1 };
                if state.seeds >= o.price as i32 && state.phase >= o.opens { self.act(act::BUY, n as i32, times); }
                else { sound(host, "minecraft:block.note_block.bass", 0.4, 0.7); }
            }
            Some(Hit::Raise(n)) => self.act(act::RAISE, n as i32, 0),
            Some(Hit::Deliver(n)) => self.act(act::DELIVER, n as i32, 0),
            Some(Hit::Skip(n)) => { click(0.9); self.act(act::SKIP, n as i32, 0); }
            Some(Hit::Trial(n)) => { click(0.8); self.act(act::TRIAL, n as i32, 0); self.close = true; }
            Some(Hit::Isle(n)) => { click(0.8); self.act(act::ISLE, n as i32, 0); self.close = true; }
            Some(Hit::Hall) => { self.act(act::HALL, 0, 0); self.close = true; }
            Some(Hit::Home) => { self.act(act::HOME, 0, 0); self.close = true; }
            Some(Hit::Switch(n)) => { click(1.1); self.act(act::SWITCH, n as i32, 0); }
            Some(Hit::Tune(n)) => self.act(act::TUNE, n as i32, 0),
        }
    }
    pub fn go(&mut self, chapter: u8) {
        if self.chapter != chapter { self.open = None; }
        self.chapter = chapter;
        self.fit = true;
    }
    fn pick(&mut self, quest: Option<u16>) {
        self.open = quest;
        self.text_at = 0.0;
        self.choice = 0;
        // Keep the quest in view beside the panel.
        if let Some(q) = quest {
            let c = self.screen_at(QUESTS[q as usize].at);
            let free = self.map[0] + self.map[2] - (self.map[2] * 0.46).clamp(150.0, 210.0) - 24.0;
            if c[0] > free { self.to_cam[0] += (c[0] - free) / self.zoom; }
        }
    }
    fn look_at(&mut self, quest: u16) {
        let at = QUESTS[quest as usize].at;
        self.fit = false;
        self.to_zoom = 1.0;
        self.to_cam = [at[0] * STEP + self.map[2] * 0.2, at[1] * STEP];
    }
    fn zoom_by(&mut self, notches: f32, at: [f32; 2]) {
        let old = self.to_zoom;
        self.to_zoom = (old * 1.15_f32.powf(notches)).clamp(0.35, 2.2);
        let [x, y, w, h] = self.map;
        let from = [at[0] - x - w / 2.0, at[1] - y - h / 2.0];
        for i in 0..2 { self.to_cam[i] += from[i] * (1.0 / old - 1.0 / self.to_zoom); }
    }
    pub fn released(&mut self, _button: i32) { self.drag = None; self.widgets.mouse_released(0); }
    pub fn dragged(&mut self, at: [f32; 2]) {
        let Some(from) = self.drag else { return };
        let by = [at[0] - from[0], at[1] - from[1]];
        self.moved += by[0].abs() + by[1].abs();
        for i in 0..2 { self.cam[i] -= by[i] / self.zoom; self.to_cam[i] = self.cam[i]; }
        self.drag = Some(at);
    }
    pub fn scrolled(&mut self, at: [f32; 2], notches: f32) {
        if self.finding { return; }
        if self.page != Page::Quests { self.page_at = (self.page_at - notches * 24.0).clamp(0.0, self.page_most); return; }
        if inside(self.side_rect, at) { self.side_at = (self.side_at - notches * 24.0).clamp(0.0, self.side_most); }
        else if self.shown.is_some() && inside(self.detail, at) { self.text_at = (self.text_at - notches * 18.0).clamp(0.0, self.text_most); }
        else { self.zoom_by(notches, at); }
    }
    fn begin_search(&mut self, host: &dyn ClientHost) {
        self.finding = true;
        self.query.clear();
        if let Some(f) = self.widgets.text_field_mut(self.field) { f.set_value(""); }
        self.widgets.set_focus(host, Some(self.field));
    }
    fn end_search(&mut self, host: &dyn ClientHost) { self.finding = false; self.widgets.set_focus(host, None); }
    /// Whether the key was the book's.
    pub fn key(&mut self, host: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
        let escape = key == "key.keyboard.escape";
        if self.finding {
            if escape { self.end_search(host); return true; }
            self.widgets.key_pressed(host, key, modifiers);
            self.query = self.widgets.text_field(self.field).map(|f| f.value().to_owned()).unwrap_or_default();
            return true;
        }
        match key {
            "key.keyboard.escape" if self.open.is_some() && self.page == Page::Quests => { self.open = None; true }
            "key.keyboard.f" => { self.page = Page::Quests; self.begin_search(host); true }
            "key.keyboard.tab" | "key.keyboard.down" | "key.keyboard.up" if self.page == Page::Quests => {
                let back = key == "key.keyboard.up" || modifiers & 1 != 0;
                let n = CHAPTERS.len();
                let mut c = self.chapter as usize;
                for _ in 0..n {
                    c = if back { (c + n - 1) % n } else { (c + 1) % n };
                    if (0..QUESTS.len()).any(|q| QUESTS[q].chapter as usize == c && self.here[q]) { break; }
                }
                self.go(c as u8);
                sound(host, "minecraft:ui.button.click", 0.15, 1.2);
                true
            }
            "key.keyboard.1" | "key.keyboard.2" | "key.keyboard.3" | "key.keyboard.4" | "key.keyboard.5" | "key.keyboard.6" => {
                let n = (key.as_bytes()[key.len() - 1] - b'1') as usize;
                self.page = PAGES[n].0; self.page_at = 0.0; self.fit = true;
                true
            }
            _ => false,
        }
    }
    pub fn typed(&mut self, host: &dyn ClientHost, c: char) {
        if !self.finding { return; }
        self.widgets.char_typed(host, c);
        self.query = self.widgets.text_field(self.field).map(|f| f.value().to_owned()).unwrap_or_default();
    }
}

fn line_at(d: &mut dyn DrawContext, a: [f32; 2], b: [f32; 2]) { line(d, a, b, 1.6, INK, INK); }
pub fn check(d: &mut dyn DrawContext, at: [f32; 2], k: f32) {
    let c = 0xFFFF_FFFF;
    line(d, [at[0] - 2.2 * k, at[1] + 0.1 * k], [at[0] - 0.5 * k, at[1] + 1.8 * k], 1.3 * k, c, c);
    line(d, [at[0] - 0.7 * k, at[1] + 1.8 * k], [at[0] + 2.3 * k, at[1] - 1.6 * k], 1.3 * k, c, c);
}
