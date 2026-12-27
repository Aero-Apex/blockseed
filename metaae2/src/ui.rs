//! The two screens: a vault's shelves, and a machine's page.
use crate::kit::*;
use crate::machines::{CARDS, said};
use crate::net::*;
use crate::store::{ENDLESS, TIERS, TOP};
use mod_api::*;

const VIOLET: u32 = 0xFFA6_8CFF;
const CELL: f32 = 22.0;
const NAMES: [&str; 6] = ["", "miner", "crafter", "grower", "collector", "port"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit { Cover, Close, Row(u16), Slot(u16), PutAll, Sort, Power, Mode(u8), CardIn, CardOut, Rule(u16), Less(u16), More(u16), Gone(u16), Pick, Picked(u16), Back }

#[derive(Default)]
pub struct Screen {
    pub view: View,
    pub asks: Vec<Ask>,
    pub close: bool,
    items: Items,
    spots: Spots<Hit>,
    query: String,
    scroll: f32,
    most: f32,
    sort: u8,
    picking: bool,
    /// Every item there is, and those the search leaves over.
    all: Vec<String>,
    found: Vec<u16>,
    found_for: Option<String>,
    /// The rule whose number is being typed.
    chosen: Option<u16>,
    fresh_number: bool,
    tip: Vec<(String, u32)>,
    age: f32,
}

fn big(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); } out.push(c); }
    out
}
/// The colour of every hue in turn, for what never ends.
fn glow_of(t: f32) -> u32 {
    let c = |k: f32| (165.0 + 90.0 * (std::f32::consts::TAU * (t + k)).cos()) as u32;
    0xFF00_0000 | c(0.0) << 16 | c(0.333) << 8 | c(0.667)
}

impl Screen {
    pub fn new(view: View) -> Self { Self { view, ..Self::default() } }
    fn ask(&mut self, what: u8, id: impl Into<String>, n: i64) { self.asks.push(Ask { what, id: id.into(), n }); }
    fn say(host: &dyn ClientHost, key: &str) -> String { let k = format!("metaae2.{key}"); host.translate(&k).unwrap_or(k) }
    fn say1(host: &dyn ClientHost, key: &str, v: &str) -> String { Self::say(host, key).replace("%s", v) }

    pub fn draw(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        self.age += d.game_time_delta_ticks() / 20.0;
        self.tip.clear();
        self.spots.begin(mouse);
        let [sw, sh] = d.size();
        d.fill([0.0, 0.0, sw, sh], 0x9006_080C);
        let vault = self.view.kind == 0;
        let w = (sw - 16.0).min(if vault || self.picking { 372.0 } else { 300.0 }).floor();
        let h = (sh - 12.0).min(if vault { 318.0 } else { 262.0 }).floor();
        // The vault's panel ends where its last whole shelf and the bag end.
        let h = if vault && !self.picking { let fixed = 38.0 + 21.0 + 88.0; fixed + ((h - fixed) / CELL).floor().max(1.0) * CELL } else { h };
        let f = [((sw - w) / 2.0).floor(), ((sh - h) / 2.0).floor(), w, h];
        self.spots.cover(f, Hit::Cover);
        let tint = if vault && self.view.tier as usize == TOP { glow_of(self.age * 0.12) } else if vault { TIERS[self.view.tier as usize].color } else { VIOLET };
        panel(d, [f[0] - 1.0, f[1] - 1.0, w + 2.0, h + 2.0], BACK, mix(tint, 0xFF20_2832, 0.45));
        self.head(d, host, f, tint);
        let body = [f[0] + 8.0, f[1] + 30.0, w - 16.0, h - 38.0];
        if self.picking { self.pick(d, host, body) } else if vault { self.vault(d, host, body, tint) } else { self.machine(d, host, body) }
        if !self.tip.is_empty() {
            let lines: Vec<Text> = self.tip.iter().map(|(t, c)| { let mut text = Text::literal(t.clone()); text.style.color = Some(format!("#{:06x}", c & 0xFF_FFFF).into()); text }).collect();
            let _ = d.gui_tooltip(&lines, mouse);
        }
    }
    fn head(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, [x, y, w, _]: Rect, tint: u32) {
        d.fill_gradient([x + 1.0, y, w - 2.0, 23.0], mix(0xFF26_303B, tint, 0.14), 0xFF1A_2129);
        d.fill([x, y + 23.0, w, 1.0], mix(tint, 0xFF20_2832, 0.45));
        let id = if self.view.kind == 0 { TIERS[self.view.tier as usize].id } else { NAMES[(self.view.kind as usize).min(5)] };
        let id = format!("metaae2:{id}");
        self.items.draw(d, host, &id, [x + 5.0, y + 4.0], 16.0);
        let name = self.items.name(host, &id);
        d.text(&name, [x + 26.0, y + 8.0], INK, true);
        let close = [x + w - 20.0, y + 4.0, 16.0, 16.0];
        let hot = self.spots.add(d, close, Hit::Close);
        if hot { d.fill(close, 0x30FF_FFFF); }
        let (c, m) = (if hot { INK } else { SOFT }, [close[0] + 8.0, close[1] + 8.0]);
        line(d, [m[0] - 3.0, m[1] - 3.0], [m[0] + 3.0, m[1] + 3.0], 1.4, c, c);
        line(d, [m[0] - 3.0, m[1] + 3.0], [m[0] + 3.0, m[1] - 3.0], 1.4, c, c);
        if self.view.kind == 0 {
            let t = &TIERS[self.view.tier as usize];
            let text = format!("{} / {}", self.view.rows.len(), t.kinds);
            let part = self.view.rows.len() as f32 / t.kinds as f32;
            let tw = d.text_width(&text);
            d.text(&text, [x + w - 28.0 - tw, y + 5.0], SOFT, false);
            bar(d, [x + w - 28.0 - 60.0_f32.max(tw), y + 16.0, 60.0_f32.max(tw), 3.0], part, if part > 0.95 { RED } else { tint });
        }
    }
    fn button(&mut self, d: &mut dyn DrawContext, r: Rect, text: &str, hit: Hit, on: bool) -> bool {
        let hot = self.spots.add(d, r, hit);
        panel(d, r, if on { mix(RAISED, VIOLET, 0.35) } else if hot { mix(RAISED, INK, 0.12) } else { RAISED }, if on { VIOLET } else { LINE });
        text_mid(d, text, r, if on || hot { INK } else { SOFT });
        hot
    }
    /// The line that is typed into: it always listens.
    fn field(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, r: Rect) {
        panel(d, r, 0xFF0A_0D11, if self.query.is_empty() { LINE } else { VIOLET });
        let at = [r[0] + 6.0, r[1] + (r[3] - 8.0) / 2.0];
        if self.query.is_empty() { d.text(&Self::say(host, "find"), at, DIM, false); } else { let q = self.query.clone(); d.text(&q, at, INK, false); }
        if self.age.fract() < 0.5 { d.fill([at[0] + d.text_width(&self.query), at[1] - 1.0, 1.0, 10.0], INK); }
    }
    fn wheel(&mut self, d: &mut dyn DrawContext, r: Rect, rows: usize, size: f32) {
        self.most = (rows as f32 * size - r[3]).max(0.0);
        self.scroll = self.scroll.clamp(0.0, self.most);
        if self.most > 0.0 {
            let tall = (r[3] * r[3] / (rows as f32 * size)).max(12.0);
            d.fill([r[0] + r[2] + 2.0, r[1], 2.0, r[3]], 0xFF0A_0D11);
            d.fill([r[0] + r[2] + 2.0, r[1] + (r[3] - tall) * self.scroll / self.most, 2.0, tall], DIM);
        }
    }

    fn vault(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, [x, y, w, h]: Rect, tint: u32) {
        self.field(d, host, [x, y, w - 156.0, 16.0]);
        let sort = Self::say(host, ["sort.many", "sort.name", "sort.order"][self.sort as usize % 3]);
        self.button(d, [x + w - 152.0, y, 74.0, 16.0], &sort, Hit::Sort, false);
        let all = Self::say(host, "put_all");
        if self.button(d, [x + w - 74.0, y, 74.0, 16.0], &all, Hit::PutAll, false) { self.tip.push((Self::say(host, "put_all.text"), SOFT)); }
        // Shelves.
        let bag = 4.0 * 18.0 + 16.0;
        let cols = ((w - 4.0) / CELL).floor().max(1.0);
        let grid = [x + ((w - cols * CELL) / 2.0).floor(), y + 21.0, cols * CELL, ((h - 21.0 - bag) / CELL).floor().max(1.0) * CELL];
        let q = self.query.to_lowercase();
        let mut list: Vec<u16> = vec![];
        for i in 0..self.view.rows.len() {
            let id = self.view.rows[i].id.clone();
            if q.is_empty() || id.replace('_', " ").contains(&q) || self.items.name(host, &id).to_lowercase().contains(&q) { list.push(i as u16); }
        }
        let rows = &self.view.rows;
        match self.sort % 3 {
            0 => list.sort_by_key(|i| (std::cmp::Reverse((rows[*i as usize].endless, rows[*i as usize].n)), *i)),
            1 => { let mut named: Vec<(String, u16)> = list.iter().map(|i| (self.items.name(host, &rows[*i as usize].id), *i)).collect(); named.sort(); list = named.into_iter().map(|(_, i)| i).collect(); }
            _ => {}
        }
        let c = cols as usize;
        self.wheel(d, grid, list.len().div_ceil(c), CELL);
        let first = (self.scroll / CELL).round() as usize * c;
        let fields = c * (grid[3] / CELL) as usize;
        for k in 0..fields {
            let r = [grid[0] + (k % c) as f32 * CELL, grid[1] + (k / c) as f32 * CELL, CELL - 1.0, CELL - 1.0];
            d.fill(r, 0xFF14_191F);
            let Some(&i) = list.get(first + k) else { continue };
            let row = self.view.rows[i as usize].clone();
            let hot = self.spots.add(d, r, Hit::Row(i));
            if row.endless { let g = glow_of(self.age * 0.15 + k as f32 * 0.03); d.fill(r, mix(0xFF14_191F, g, 0.22)); d.fill([r[0], r[1] + r[3] - 1.0, r[2], 1.0], g); }
            else if self.view.tier as usize == TOP && row.plain { d.fill([r[0], r[1] + r[3] - 1.0, (r[2] * row.n as f32 / ENDLESS as f32).min(r[2]), 1.0], tint); }
            if hot { d.fill(r, 0x38FF_FFFF); }
            self.items.draw(d, host, &row.id, [r[0] + 2.5, r[1] + 1.0], 16.0);
            let n = if row.endless { "∞".to_owned() } else { short(row.n.max(0) as u64) };
            let s = if row.endless { 1.0 } else { 0.62 };
            d.text_scaled(&n, [r[0] + r[2] - 1.0 - d.text_width(&n) * s, r[1] + r[3] - 1.0 - 8.0 * s], if row.endless { 0xFFFF_F3C0 } else { INK }, true, s);
            if hot {
                self.tip.push((self.items.name(host, &row.id), INK));
                if row.endless { self.tip.push((Self::say(host, "endless"), 0xFFFF_E08A)); } else {
                    self.tip.push((Self::say1(host, "count", &big(row.n)), SOFT));
                    if self.view.tier as usize == TOP && row.plain { self.tip.push((Self::say1(host, "to_endless", &big((ENDLESS - row.n).max(0))), 0xFFFF_E08A)); }
                }
                self.tip.push((Self::say(host, "take"), DIM));
            }
        }
        if list.is_empty() { let t = Self::say(host, if q.is_empty() { "empty" } else { "nothing" }); text_mid(d, &t, grid, DIM); }
        // The player's own things: a click stores a stack.
        let top = y + h - bag + 8.0;
        let left = x + ((w - 162.0) / 2.0).floor();
        let have = host.local_inventory().unwrap_or_default();
        for s in 0..36usize {
            let (cx, cy) = ((s % 9) as f32, if s < 9 { 3.0 } else { (s / 9 - 1) as f32 });
            let r = [left + cx * 18.0, top + cy * 18.0 + if s < 9 { 4.0 } else { 0.0 }, 17.0, 17.0];
            d.fill(r, 0xFF1B_222A);
            let Some(Some(stack)) = have.get(s) else { continue };
            let hot = self.spots.add(d, r, Hit::Slot(s as u16));
            if hot { d.fill(r, 0x38FF_FFFF); self.tip.push((host.hover_name(stack), INK)); self.tip.push((Self::say(host, "put"), DIM)); }
            d.item_stack(stack, [r[0] + 0.5, r[1] + 0.5], 16.0);
            d.gui_draw_item_decorations_with(stack, [r[0] + 0.5, r[1] + 0.5], None);
        }
    }

    fn machine(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, [x, y, w, h]: Rect) {
        let v = self.view.clone();
        let kind = NAMES[(v.kind as usize).min(5)];
        // What it is doing now.
        let (key, color) = match v.said { said::WORKING => ("working", GREEN), said::NO_VAULT => ("no_vault", RED), said::FULL => ("full", RED), said::MISSING => ("missing", GOLD), said::DONE => ("done", GREEN), said::OFF => ("off", DIM), said::READING => ("reading", SOFT), said::RULES => ("rules", GOLD), _ => ("waiting", SOFT) };
        let word = if v.word.contains(':') { self.items.name(host, &v.word) } else { v.word.clone() };
        let mut text = Self::say1(host, &format!("said.{key}"), &word);
        if v.said == said::WAITING { text = Self::say(host, &format!("said.waiting.{kind}")); }
        panel(d, [x, y, w, 30.0], PANEL, LINE);
        d.fill([x + 7.0, y + 7.0, 5.0, 5.0], color);
        d.text(&fit(d, &text, w - 78.0), [x + 17.0, y + 6.0], INK, false);
        let link = if v.linked { let n = self.items.name(host, &format!("metaae2:{}", TIERS[v.tier as usize].id)); Self::say(host, if v.far == 1 { "linked1" } else { "linked" }).replacen("%s", &n, 1).replacen("%s", &v.far.to_string(), 1) } else { Self::say(host, "unlinked") };
        d.text(&fit(d, &link, w - 78.0), [x + 17.0, y + 18.0], DIM, false);
        let power = Self::say(host, if v.off { "power.off" } else { "power.on" });
        self.button(d, [x + w - 54.0, y + 7.0, 48.0, 16.0], &power, Hit::Power, !v.off);
        // Speed.
        let mut top = y + 36.0;
        d.text(&Self::say(host, "speed"), [x, top + 4.0], SOFT, false);
        let from = x + 44.0;
        for i in 0..CARDS {
            let r = [from + f32::from(i) * 20.0, top, 18.0, 16.0];
            let on = i < v.cards;
            let hot = self.spots.add(d, r, if on { Hit::CardOut } else { Hit::CardIn });
            panel(d, r, if on { mix(RAISED, GOLD, 0.25) } else { 0xFF0A_0D11 }, if hot { INK } else if on { GOLD } else { LINE });
            if on { self.items.draw(d, host, "metaae2:speed_card", [r[0] + 2.0, r[1] + 1.0], 14.0); }
            if hot && self.tip.is_empty() { self.tip.push((Self::say(host, if on { "card.out" } else { "card.in" }), SOFT)); }
        }
        let modes: &[&str] = match v.kind { 1 => &["mode.plain", "mode.fortune", "mode.silk"], 5 => &["mode.out", "mode.in"], _ => &[] };
        let mw = ((x + w - (from + 88.0)) / modes.len().max(1) as f32).floor();
        for (i, m) in modes.iter().enumerate() {
            let label = Self::say(host, m);
            if self.button(d, [from + 88.0 + i as f32 * mw, top, mw - 2.0, 16.0], &label, Hit::Mode(i as u8), v.mode as usize == i) { self.tip.push((Self::say(host, &format!("{m}.text")), SOFT)); }
        }
        top += 23.0;
        if matches!(v.kind, 1 | 4) {
            for (i, l) in wrap(d, &Self::say(host, &format!("help.{kind}")), w).iter().enumerate() { d.text(l, [x, top + 11.0 * i as f32], SOFT, false); }
            return;
        }
        // Rules.
        let title = Self::say(host, &format!("rules.{kind}"));
        d.text(&fit(d, &title, w - 78.0), [x, top + 4.0], INK, false);
        let add = Self::say(host, "add");
        if v.rules.len() < RULES { self.button(d, [x + w - 72.0, top, 72.0, 16.0], &add, Hit::Pick, false); }
        top += 20.0;
        let list = [x, top, w - 5.0, y + h - top];
        const ROW: f32 = 21.0;
        if v.rules.is_empty() {
            for (i, l) in wrap(d, &Self::say(host, &format!("help.{kind}")), w).iter().enumerate() { d.text(l, [x, top + 4.0 + 11.0 * i as f32], DIM, false); }
            return;
        }
        self.wheel(d, list, v.rules.len(), ROW);
        let first = (self.scroll / ROW).round() as usize;
        for (k, i) in (first..v.rules.len()).take((list[3] / ROW) as usize).enumerate() {
            let (rule, n) = (&v.rules[i], i as u16);
            let r = [list[0], list[1] + k as f32 * ROW, list[2], ROW - 2.0];
            panel(d, r, PANEL, if self.chosen == Some(n) { VIOLET } else { LINE });
            self.items.draw(d, host, &rule.id, [r[0] + 3.0, r[1] + 1.5], 16.0);
            let name = self.items.name(host, &rule.id);
            d.text(&fit(d, &name, r[2] - 134.0), [r[0] + 23.0, r[1] + if v.kind == 2 { 2.0 } else { 5.0 }], INK, false);
            let part = if rule.n > 0 { rule.have as f32 / rule.n as f32 } else { 1.0 };
            if v.kind == 2 { bar(d, [r[0] + 23.0, r[1] + 13.0, r[2] - 136.0, 2.0], part, if part >= 1.0 { GREEN } else { GOLD }); }
            let e = r[0] + r[2];
            if self.button(d, [e - 104.0, r[1] + 2.0, 14.0, 15.0], "-", Hit::Less(n), false) || self.button(d, [e - 34.0, r[1] + 2.0, 14.0, 15.0], "+", Hit::More(n), false) { self.tip.push((Self::say(host, "steps"), SOFT)); }
            let number = [e - 88.0, r[1] + 2.0, 52.0, 15.0];
            let hot = self.spots.add(d, number, Hit::Rule(n));
            d.fill(number, 0xFF0A_0D11);
            let mut t = short(rule.n.max(0) as u64);
            if self.chosen == Some(n) { t = rule.n.to_string(); if self.age.fract() < 0.5 { t.push('_'); } }
            text_mid(d, &t, number, if hot || self.chosen == Some(n) { INK } else { SOFT });
            if hot { self.tip.push((Self::say(host, "type"), SOFT)); }
            let gone = [e - 17.0, r[1] + 2.0, 14.0, 15.0];
            let hot = self.spots.add(d, gone, Hit::Gone(n));
            text_mid(d, "x", gone, if hot { RED } else { DIM });
        }
    }

    fn pick(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, [x, y, w, h]: Rect) {
        if self.all.is_empty() { self.all = host.item_ids().iter().map(|i| i.to_string()).filter(|i| i != "minecraft:air").take(65_000).collect(); }
        self.field(d, host, [x, y, w - 64.0, 16.0]);
        let back = Self::say(host, "back");
        self.button(d, [x + w - 60.0, y, 60.0, 16.0], &back, Hit::Back, false);
        if self.found_for.as_ref() != Some(&self.query) {
            let q = self.query.to_lowercase().replace(' ', "_");
            let own = |id: &str| id.split(':').next_back().unwrap_or("").starts_with(&q);
            let mut hits: Vec<u16> = (0..self.all.len()).filter(|i| self.all[*i].contains(&q)).map(|i| i as u16).collect();
            if !q.is_empty() { hits.sort_by_key(|i| (!own(&self.all[*i as usize]), self.all[*i as usize].len())); }
            self.found = hits;
            self.found_for = Some(self.query.clone());
            self.scroll = 0.0;
        }
        let cols = ((w - 4.0) / CELL).floor();
        let grid = [x + ((w - cols * CELL) / 2.0).floor(), y + 21.0, cols * CELL, ((h - 21.0) / CELL).floor() * CELL];
        let c = cols as usize;
        self.wheel(d, grid, self.found.len().div_ceil(c), CELL);
        let first = (self.scroll / CELL).round() as usize * c;
        for k in 0..c * (grid[3] / CELL) as usize {
            let Some(&i) = self.found.get(first + k) else { break };
            let r = [grid[0] + (k % c) as f32 * CELL, grid[1] + (k / c) as f32 * CELL, CELL - 1.0, CELL - 1.0];
            let hot = self.spots.add(d, r, Hit::Picked(i));
            d.fill(r, if hot { 0xFF33_3F4C } else { 0xFF14_191F });
            let id = self.all[i as usize].clone();
            self.items.draw(d, host, &id, [r[0] + 2.5, r[1] + 2.5], 16.0);
            if hot { self.tip.push((self.items.name(host, &id), INK)); self.tip.push((id, DIM)); }
        }
        if self.found.is_empty() { let t = Self::say(host, "nothing"); text_mid(d, &t, grid, DIM); }
    }

    // --- input ---
    pub fn pressed(&mut self, host: &dyn ClientHost, at: [f32; 2], button: i32, modifiers: u32) {
        let (shift, ctrl) = (modifiers & 1 != 0, modifiers & (2 | 8) != 0);
        let Some(hit) = self.spots.at(at) else { return };
        let click = |p: f32| sound(host, "minecraft:ui.button.click", 0.2, p);
        let step = if ctrl { 1000 } else if shift { 64 } else { 1 };
        if !matches!(hit, Hit::Rule(_) | Hit::Less(_) | Hit::More(_)) { self.chosen = None; }
        match hit {
            Hit::Cover => {}
            Hit::Close => { click(0.9); self.close = true; }
            Hit::Row(i) => {
                let Some(row) = self.view.rows.get(i as usize) else { return };
                let most = self.items.key(host, &row.id).and_then(|k| host.max_stack_size(k)).unwrap_or(64) as i64;
                // Left a stack, right a single one, with Shift as much as fits.
                let n = if shift { 2304 } else if button == 1 { 1 } else { most };
                let id = format!("{i} {}", row.id);
                self.ask(ask::TAKE, id, n);
                sound(host, "minecraft:entity.item.pickup", 0.2, 1.4);
            }
            Hit::Slot(s) => { self.ask(ask::PUT, "", i64::from(s)); sound(host, "minecraft:entity.item.pickup", 0.2, 0.8); }
            Hit::PutAll => { click(1.0); self.ask(ask::PUT_ALL, "", 0); }
            Hit::Sort => { click(1.1); self.sort = (self.sort + 1) % 3; }
            Hit::Power => { click(1.0); self.ask(ask::POWER, "", 0); }
            Hit::Mode(m) => { click(1.1); self.ask(ask::MODE, "", i64::from(m)); }
            Hit::CardIn => { click(1.3); self.ask(ask::CARD, "", 1); }
            Hit::CardOut => { click(0.8); self.ask(ask::CARD, "", -1); }
            Hit::Rule(n) => { click(1.2); self.chosen = Some(n); self.fresh_number = true; }
            Hit::Less(n) | Hit::More(n) => {
                click(1.2);
                let by = if hit == Hit::Less(n) { -step } else { step };
                if let Some(rule) = self.view.rules.get_mut(n as usize) { rule.n = (rule.n + by).max(0); let (id, n) = (rule.id.clone(), rule.n); self.ask(ask::RULE, id, n); }
            }
            Hit::Gone(n) => { click(0.8); if (n as usize) < self.view.rules.len() { let rule = self.view.rules.remove(n as usize); self.ask(ask::RULE, rule.id, -1); } }
            Hit::Pick => { click(1.1); self.picking = true; self.query.clear(); self.scroll = 0.0; }
            Hit::Back => { click(0.9); self.picking = false; self.query.clear(); self.scroll = 0.0; }
            Hit::Picked(i) => {
                click(1.3);
                let id = self.all[i as usize].clone();
                if !self.view.rules.iter().any(|r| r.id == id) { self.ask(ask::RULE, id.clone(), 64); self.view.rules.push(Rule { id, n: 64, have: 0 }); }
                self.picking = false; self.query.clear(); self.scroll = 0.0;
            }
        }
    }
    pub fn scrolled(&mut self, by: f32) { self.scroll = (self.scroll - by * CELL).clamp(0.0, self.most); }
    fn listens(&self) -> bool { self.picking || self.view.kind == 0 }
    fn number(&mut self, change: impl FnOnce(i64) -> i64) {
        let Some(rule) = self.chosen.and_then(|n| self.view.rules.get_mut(n as usize)) else { return };
        rule.n = change(rule.n).clamp(0, 1_000_000_000);
        let (id, n) = (rule.id.clone(), rule.n);
        self.ask(ask::RULE, id, n);
    }
    /// Whether the key was used here.
    pub fn key(&mut self, key: &str) -> bool {
        match key {
            "key.keyboard.escape" if self.picking => { self.picking = false; self.query.clear(); self.scroll = 0.0; true }
            "key.keyboard.escape" if self.chosen.is_some() => { self.chosen = None; true }
            "key.keyboard.enter" if self.chosen.is_some() => { self.chosen = None; true }
            "key.keyboard.backspace" if self.chosen.is_some() => { self.fresh_number = false; self.number(|n| n / 10); true }
            "key.keyboard.backspace" => { self.query.pop(); self.scroll = 0.0; true }
            "key.keyboard.escape" => false,
            "key.keyboard.e" if !self.listens() => { self.close = true; true }
            // Letters belong to the search, not to the game's keys.
            _ => self.listens() || self.chosen.is_some(),
        }
    }
    pub fn typed(&mut self, c: char) {
        if self.chosen.is_some() {
            if let Some(v) = c.to_digit(10) { let fresh = std::mem::take(&mut self.fresh_number); self.number(|n| if fresh { i64::from(v) } else { n * 10 + i64::from(v) }); }
        } else if self.listens() && !c.is_control() && self.query.chars().count() < 32 { self.query.push(c); self.scroll = 0.0; }
    }
}
