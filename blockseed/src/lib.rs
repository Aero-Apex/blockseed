//! Blockseed's code: the quest book's screen, the tracker beside the crosshair and the server's
//! side of both. The block itself, its phases and the trials are data files (tools/build.py).
mod data;
mod guard;
mod hall;
mod isles;
mod kit;
mod model;
mod server;
mod ui;

use kit::*;
use mod_api::*;
use model::*;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
use ui::{Book, Status};

const ID: &str = "blockseed";
const KEY: &str = "blockseed.book";
static ASK: OnceLock<ToServer<Act>> = OnceLock::new();

/// A card that says a quest is done; it slides in at the right.
struct Card { quest: u16, age: f32 }
#[derive(Default)]
struct Client {
    state: State,
    /// Whether a first state came: what was done before isn't news.
    known: bool,
    fresh: Option<State>,
    book: Option<Book>,
    items: Items,
    cards: Vec<Card>,
    have: std::collections::HashMap<ItemKey, u32>,
    time: f32,
    counted: f32,
    next: Option<u16>,
    mods: Vec<String>,
    acts: Vec<Act>,
    /// Ticks since the key for the game's own goals went down on a keyboard, counting down.
    typed: u8,
    /// A controller asked for the book.
    asked: bool,
}
static CLIENT: LazyLock<Mutex<Client>> = LazyLock::new(Default::default);
fn client() -> MutexGuard<'static, Client> {
    CLIENT.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
struct Blockseed;
impl Blockseed {
    fn with(&self, host: &dyn ClientHost, run: impl FnOnce(&mut Book, &State)) -> Flow {
        if host.mod_screen() != Some(ID) { return Flow::Continue; }
        let mut c = client();
        let Client { book, state, .. } = &mut *c;
        let Some(book) = book.as_mut() else { return Flow::Continue };
        run(book, state);
        Flow::Cancel
    }
}

#[horizon_mod]
impl Hooks for Blockseed {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(KeyRegistration::new(KEY, "key.keyboard.g").label("key.blockseed.book").category("key.category.blockseed"));
        for (key, on) in [("tracker", true), ("cards", true)] {
            let _ = r.register_setting(SettingSpec::toggle(key, format!("blockseed.setting.{key}"), on).tooltip(format!("blockseed.setting.{key}.text")));
        }
        let mut payloads = r.payload_handlers();
        let mut p = payloads.registrar("3");
        let view = p.play_to_client_typed::<State>(PayloadId("blockseed:book".into()), |state, _| {
            client().fresh = Some(state);
            Ok(())
        });
        let ask = p.play_to_server_typed::<Act>(PayloadId("blockseed:act".into()), |act, cx| {
            server::ask(cx.player().map_err(|e| format!("{e:?}"))?.uuid(), act);
            Ok(())
        });
        let _ = server::VIEW.set(view);
        let _ = ASK.set(ask);
    }

    // --- the server's side ---

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        match event.phase {
            ServerTickPhase::ServerTickEnd { .. } => { server::tick(host); isles::tick(host); hall::tick(host); }
            ServerTickPhase::ServerTickStart { .. } => guard::tick(host),
            _ => {}
        }
    }
    fn block_changed_by(&self, _: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) { guard::changed(event); hall::changed(event); }
    /// Another world may have been open before in the same game.
    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) { server::forget(); isles::forget(); guard::forget(); hall::forget(); }

    // --- the trial hall stays whole ---
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow { hall::click(host, event); Flow::Continue }
    fn right_click_item(&self, host: HostSide<'_>, event: &mut RightClickItemEvent<'_>) -> Flow { hall::click_air(host, event) }
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow { hall::place(host, event) }
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow { hall::dig(host, event) }
    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow { hall::speed(host, event); Flow::Continue }
    fn bucket_empty(&self, host: &mut dyn ServerHost, event: &mut BucketEmptyEvent<'_>) -> Flow { if host.dimension() == "minecraft:overworld" && hall::inside(event.pos, 1) { Flow::Cancel } else { Flow::Continue } }
    fn hanging_place(&self, host: &mut dyn ServerHost, event: &mut HangingPlaceEvent<'_>) -> Flow { if host.dimension() == "minecraft:overworld" && hall::inside(event.pos, 1) { Flow::Cancel } else { Flow::Continue } }
    fn explosion_detonate(&self, _: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) { hall::blast(event); }
    fn entity_mob_griefing(&self, host: &dyn Host, event: &mut EntityMobGriefingEvent) { hall::grief(host, event); }
    fn block_ignite(&self, _: &dyn LevelHost, event: &mut BlockIgniteEvent<'_>) -> Flow { hall::ignite(event) }

    fn player_advancement_done(&self, _: &mut dyn ServerHost, event: &mut PlayerAdvancementDoneEvent<'_>) {
        server::earned(event.player, event.advancement);
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::leave(event.player);
    }

    // --- the player's side ---

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let mut c = client();
        if host.local_player().is_none() {
            if c.known { *c = Client::default(); }
            return;
        }
        if c.mods.is_empty() { c.mods = host.loaded_mod_ids(); }
        if let Some(new) = c.fresh.take() {
            if c.known && new.world {
                let news: Vec<u16> = (0..data::QUESTS.len()).filter(|&q| bit(&new.done, q) && !bit(&c.state.done, q) && !bit(&new.got, q)).map(|q| q as u16).collect();
                if !news.is_empty() && host.setting_bool("cards").unwrap_or(true) {
                    let big = news.iter().any(|q| data::QUESTS[*q as usize].shape != Shape::Circle && data::QUESTS[*q as usize].shape != Shape::Square);
                    sound(host, if big { "minecraft:ui.toast.challenge_complete" } else { "minecraft:entity.player.levelup" }, if big { 0.6 } else { 0.35 }, if big { 1.0 } else { 1.5 });
                    // The count of rewards tells the rest when very many finish at once.
                    let room = 6_usize.saturating_sub(c.cards.len());
                    for quest in news.into_iter().take(room) { c.cards.push(Card { quest, age: 0.0 }); }
                }
            }
            c.known = true;
            c.next = None;
            c.state = new;
        }
        c.typed = c.typed.saturating_sub(1);
        let asked = std::mem::take(&mut c.asked);
        if (host.consume_click(ID, KEY) || asked) && host.mod_screen().is_none() {
            let Client { book, state, .. } = &mut *c;
            let new = book.is_none();
            let b = book.get_or_insert_with(|| Book::new(host));
            b.refresh();
            if new { b.arrive(state); }
            c.acts.push(Act { what: act::LOOK, n: 0, m: 0 });
            drop(c);
            host.mod_screen_open(ID);
            sound(host, "minecraft:item.book.page_turn", 0.7, 1.1);
            c = client();
        }
        let mut acts = std::mem::take(&mut c.acts);
        let mut close = false;
        if let Some(book) = c.book.as_mut() {
            acts.append(&mut book.acts);
            close = std::mem::take(&mut book.close);
        }
        drop(c);
        if close && host.mod_screen() == Some(ID) { host.mod_screen_close(ID); }
        if let Some(ask) = ASK.get() {
            for act in acts { let _ = ask.send(host, &act); }
        }
    }

    /// A controller has no button for a mod's key. Its button or radial menu for the game's own goals opens the book
    /// here instead; the key on a keyboard and the pause menu still show those goals.
    fn key_mapping_pre(&self, _: &mut dyn ClientHost, event: &mut KeyMappingPreEvent) -> Flow {
        if event.pressed && event.mapping == "key.advancements" { client().typed = 4; }
        Flow::Continue
    }
    fn screen_opening(&self, host: &dyn ClientHost, event: &mut ScreenOpeningEvent<'_>) -> Option<ScreenOpening> {
        if event.current.id != "playing" || event.new.id != "advancements" { return None; }
        let mut c = client();
        if c.typed > 0 || host.is_key_down("key.keyboard.l") || !c.known || !c.state.world { return None; }
        c.asked = true;
        Some(ScreenOpening::Cancel)
    }

    /// Every new block unlocks recipes, and the game's own goals come by the dozen up here: their pop-ups would
    /// cover the book all the time. Quests have cards of their own.
    fn toast_add(&self, _: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        let noise = matches!(event.kind, ToastKind::Recipe | ToastKind::Tutorial | ToastKind::Advancement);
        if noise && client().state.world { Flow::Cancel } else { Flow::Continue }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let mut c = client();
        if host.mod_screen() == Some(ID) {
            let Client { book, state, .. } = &mut *c;
            if let Some(book) = book.as_mut() { book.draw(&mut *event.draw, host, state, event.screen.mouse); }
        } else if host.local_player().is_some() {
            cards(&mut c, &mut *event.draw, host);
        }
    }
    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        let (at, button, modifiers) = (event.screen.mouse, event.button, event.modifiers);
        self.with(host, |book, state| book.pressed(host, state, at, button, modifiers))
    }
    fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonReleasedPreEvent<'_>) -> Flow {
        let button = event.button;
        self.with(host, |book, _| book.released(button))
    }
    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        let at = event.screen.mouse;
        self.with(host, |book, _| book.dragged(at))
    }
    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        let (at, by) = (event.screen.mouse, event.scroll[1] as f32);
        self.with(host, |book, _| book.scrolled(at, by))
    }
    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        let mut taken = false;
        let flow = self.with(host, |book, _| {
            taken = book.key(host, event.key, event.modifiers);
            // The key that opens the book closes it again.
            if !taken && matches!(event.key, "key.keyboard.g" | "key.keyboard.e") { book.close = true; taken = true; }
        });
        if taken { flow } else { Flow::Continue }
    }
    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        let c = event.c;
        self.with(host, |book, _| book.typed(host, c))
    }

    /// Jade's panel and the quests make room for the debug screen (F3), which fills both sides with text.
    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer.starts_with("jade_horizon:") && !host.native_corner_shown(Corner::TopLeft) { Flow::Cancel } else { Flow::Continue }
    }
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) || host.hud_mode() != HudMode::AllVisible || !host.native_corner_shown(Corner::TopLeft) { return; }
        let mut c = client();
        if !c.known || !c.state.world || host.mod_screen().is_some() { return; }
        c.time += event.draw.game_time_delta_ticks() / 20.0;
        if host.setting_bool("tracker").unwrap_or(true) { tracker(&mut c, &mut *event.draw, host); }
        cards(&mut c, &mut *event.draw, host);
    }
}

/// The pinned quests, or the next one when none is pinned, at the left edge.
fn tracker(c: &mut Client, d: &mut dyn DrawContext, host: &dyn ClientHost) {
    if c.time - c.counted > 0.4 || c.counted > c.time {
        c.counted = c.time;
        c.have = ui::carried(host);
    }
    let there = |mods: &[&str], c: &Client| mods.iter().all(|m| c.mods.iter().any(|h| h == m));
    let mut list: Vec<u16> = c.state.pins.iter().copied().filter(|q| !bit(&c.state.got, *q as usize)).collect();
    let pinned = !list.is_empty();
    if !pinned {
        if c.next.is_none() {
            c.next = (0..data::QUESTS.len()).find(|&n| {
                let q = &data::QUESTS[n];
                // The journey goes on by itself, and orders have a page of their own.
                !matches!(data::CHAPTERS[q.chapter as usize].id, "journey" | "orders") && !q.optional && ui::status(&c.state, n) == Status::Open && there(q.mods, c) && there(data::CHAPTERS[q.chapter as usize].mods, c)
            }).map(|n| n as u16);
        }
        list.extend(c.next);
    }
    let ready = (0..data::QUESTS.len()).filter(|&q| bit(&c.state.done, q) && !bit(&c.state.got, q)).count();
    let [_, h] = d.size();
    let (x, mut y) = (3.0, (h * 0.30).floor());
    let w = 124.0;
    let key = "G";
    for quest in list.into_iter().take(4) {
        let q = &data::QUESTS[quest as usize];
        let color = data::CHAPTERS[q.chapter as usize].color;
        let done = bit(&c.state.done, quest as usize);
        let part = ui::progress(host, &mut c.items, &c.have, &c.state, quest as usize);
        let tall = if part.is_some() && !done { 22.0 } else { 17.0 };
        d.fill([x, y, w, tall], 0x8C0C_1015);
        d.fill([x, y, 2.0, tall], if done { GOLD } else { color });
        c.items.draw(d, host, q.icon, [x + 4.0, y + 1.5], 14.0);
        let name = fit(d, &ui::title(host, quest), (w - 24.0) / 0.85);
        d.text_scaled(&name, [x + 21.0, y + 5.0], if done { GOLD } else { INK }, true, 0.85);
        if let Some((have, need)) = part && !done {
            let count = format!("{have}/{need}");
            let cw = d.text_width(&count) * 0.7;
            bar(d, [x + 21.0, y + 16.0, w - 28.0 - cw, 2.0], have as f32 / need.max(1) as f32, color);
            d.text_scaled(&count, [x + w - 4.0 - cw, y + 14.0], SOFT, true, 0.7);
        }
        y += tall + 2.0;
    }
    if ready > 0 {
        let text = if ready == 1 { ui::word(host, "hud.ready1") } else { ui::word(host, "hud.ready").replacen("%s", &ready.to_string(), 1) }.replacen("%s", key, 1);
        let tw = d.text_width(&text) * 0.75;
        d.fill([x, y, tw + 10.0, 11.0], 0x8C0C_1015);
        d.fill([x, y, 2.0, 11.0], GOLD);
        d.text_scaled(&text, [x + 6.0, y + 3.0], GOLD, true, 0.75);
    }
}

fn cards(c: &mut Client, d: &mut dyn DrawContext, host: &dyn ClientHost) {
    if c.cards.is_empty() { return; }
    let dt = (d.game_time_delta_ticks() / 20.0).clamp(0.0, 0.1);
    // At the right, below the place where minimaps and their coordinates lie, and above the food bar.
    let [w, h] = d.size();
    let (cw, top) = (150.0, (h - 76.0).clamp(4.0, 120.0));
    let most = (((h - 45.0 - top) / 31.0) as usize).clamp(1, 3);
    let mut y = top;
    let Client { cards, items, .. } = c;
    for (n, card) in cards.iter_mut().enumerate().take(most) {
        // One after the other, so each is read.
        if n == 0 || card.age > 0.0 || y > top { card.age += dt; }
        let q = &data::QUESTS[card.quest as usize];
        let color = data::CHAPTERS[q.chapter as usize].color;
        let slide = (card.age / 0.25).min(1.0) * ((4.6 - card.age) / 0.3).clamp(0.0, 1.0);
        let x = w - (cw + 4.0) * (1.0 - (1.0 - slide) * (1.0 - slide));
        panel(d, [x, y, cw, 28.0], 0xF217_1D24, mix(LINE, GOLD, 0.75));
        d.fill_gradient([x + 1.0, y + 1.0, cw - 2.0, 13.0], alpha(color, 0.25), alpha(color, 0.0));
        let at = [x + 15.0, y + 14.0];
        shape(d, q.shape, at, 10.5, GOLD, mix(GOLD, 0xFF00_0000, 0.3));
        shape(d, q.shape, at, 9.2, 0xFF3A_4650, 0xFF25_2E37);
        items.draw(d, host, q.icon, [at[0] - 6.5, at[1] - 6.5], 13.0);
        d.text_scaled(&ui::word(host, "card"), [x + 30.0, y + 5.0], GOLD, false, 0.75);
        let name = fit(d, &ui::title(host, card.quest), cw - 35.0);
        d.text(&name, [x + 30.0, y + 14.0], INK, true);
        d.fill([x + 1.0, y + 26.0, (cw - 2.0) * (1.0 - card.age / 4.6).clamp(0.0, 1.0), 1.0], alpha(GOLD, 0.8));
        y += 31.0;
    }
    cards.retain(|card| card.age < 4.6);
}
