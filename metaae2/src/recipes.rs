//! How things are made: the world's own recipe files, read a few at a time so that no tick
//! waits for them, and kept by what they make.
use mod_api::*;
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

/// How many recipe files are read in one tick.
const A_TICK: usize = 60;

pub struct Need { pub any: Arc<Vec<String>>, pub n: i64 }
pub enum Way {
    /// A crafting grid: the game itself is asked what comes out.
    Grid { w: u32, h: u32, slots: Vec<Option<usize>> },
    /// Any other machine's work.
    Machine,
}
pub struct Make { pub out: String, pub n: i64, pub way: Way, pub needs: Vec<Need> }

#[derive(Default)]
pub struct Book {
    begun: bool,
    todo: VecDeque<Identifier>,
    all: usize,
    known: HashSet<String>,
    tags: HashMap<String, Arc<Vec<String>>>,
    by: HashMap<String, Vec<Arc<Make>>>,
}
pub static BOOK: Mutex<Option<Book>> = Mutex::new(None);

/// Forgets everything: another world or changed data packs.
pub fn reset() { *BOOK.lock().unwrap() = None; }
/// The ways to make `id`, simplest first.
pub fn ways(id: &str) -> Vec<Arc<Make>> { BOOK.lock().unwrap().as_ref().and_then(|b| b.by.get(id).cloned()).unwrap_or_default() }
/// How much is read, from 0 to 1.
pub fn ready() -> f32 {
    BOOK.lock().unwrap().as_ref().map_or(0.0, |b| if !b.begun { 0.0 } else if b.all == 0 { 1.0 } else { 1.0 - b.todo.len() as f32 / b.all as f32 })
}

/// Reads the next few files. Asked every tick while a crafter is there.
pub fn read_on(host: &dyn ServerHost) {
    let mut held = BOOK.lock().unwrap();
    let book = held.get_or_insert_with(Book::default);
    if !book.begun {
        book.begun = true;
        book.known = host.item_ids().iter().map(|i| i.to_string()).collect();
        book.todo = host.list_resources(PackType::ServerData, "recipe", ".json").into();
        book.all = book.todo.len();
        for (out, n, needs) in PRESSED {
            book.add(Make { out: (*out).into(), n: *n, way: Way::Machine, needs: needs.iter().map(|id| Need { any: Arc::new(vec![(*id).into()]), n: 1 }).collect() });
        }
        return;
    }
    for _ in 0..A_TICK {
        let Some(id) = book.todo.pop_front() else { break };
        let Some(bytes) = host.resource(PackType::ServerData, &id) else { continue };
        let Ok(json) = serde_json::from_slice::<Value>(&bytes) else { continue };
        if let Some(make) = book.parse(host, &json) { book.add(make); }
    }
    if book.todo.is_empty() && !book.tags.is_empty() {
        // Fewest parts first: a plain way before a roundabout one.
        for list in book.by.values_mut() { list.sort_by_key(|m| (m.needs.iter().map(|n| n.n).sum::<i64>() + m.n - 1) / m.n.max(1)); }
        book.tags.clear();
    }
}

/// What AE2's inscriber makes: its recipes are part of its code, not files. The presses stay whole.
const PRESSED: &[(&str, i64, &[&str])] = &[
    ("ae2:logic_processor", 1, &["minecraft:gold_ingot", "minecraft:redstone", "ae2:silicon"]),
    ("ae2:calculation_processor", 1, &["ae2:certus_quartz_crystal", "minecraft:redstone", "ae2:silicon"]),
    ("ae2:engineering_processor", 1, &["minecraft:diamond", "minecraft:redstone", "ae2:silicon"]),
    ("ae2:certus_quartz_dust", 1, &["ae2:certus_quartz_crystal"]),
    ("ae2:fluix_dust", 1, &["ae2:fluix_crystal"]),
    ("ae2:ender_dust", 1, &["minecraft:ender_pearl"]),
    ("ae2:sky_dust", 1, &["ae2:sky_stone_block"]),
    ("ae2:charged_certus_quartz_crystal", 1, &["ae2:certus_quartz_crystal"]),
];

impl Book {
    fn add(&mut self, make: Make) {
        let there = self.known.contains(&make.out) && make.needs.iter().all(|n| !n.any.is_empty());
        // A block into itself and back again is no way to make anything.
        if there && !make.needs.iter().any(|n| n.any.iter().all(|id| *id == make.out)) {
            self.by.entry(make.out.clone()).or_default().push(Arc::new(make));
        }
    }
    fn tag(&mut self, host: &dyn ServerHost, tag: &str) -> Arc<Vec<String>> {
        if let Some(found) = self.tags.get(tag) { return found.clone(); }
        let tags = host.tags();
        let ids = Identifier::parse(tag).ok().and_then(|id| tags.key(&id)).and_then(|key| tags.items(key)).unwrap_or_default();
        let ids = Arc::new(ids.iter().map(|k| k.id(host).to_string()).collect::<Vec<_>>());
        self.tags.insert(tag.into(), ids.clone());
        ids
    }
    fn any(&mut self, host: &dyn ServerHost, v: &Value) -> Option<Arc<Vec<String>>> {
        match v {
            Value::String(s) => match s.strip_prefix('#') {
                Some(tag) => Some(self.tag(host, tag)),
                None => Some(Arc::new(if self.known.contains(s) { vec![s.clone()] } else { vec![] })),
            },
            Value::Array(list) => {
                let mut all = vec![];
                for v in list { all.extend(self.any(host, v)?.iter().cloned()); }
                Some(Arc::new(all))
            }
            // An ingredient with rules of its own can't be judged by its id.
            Value::Object(o) if o.contains_key("type") || o.contains_key("neoforge:ingredient_type") => None,
            Value::Object(o) => match (o.get("ingredient"), o.get("item"), o.get("tag")) {
                (Some(v), _, _) | (_, Some(v), _) => self.any(host, v),
                (_, _, Some(Value::String(tag))) => Some(self.tag(host, tag)),
                _ => None,
            },
            _ => None,
        }
    }
    fn need(&mut self, host: &dyn ServerHost, v: &Value) -> Option<Need> {
        Some(Need { any: self.any(host, v)?, n: v.get("count").and_then(Value::as_i64).unwrap_or(1) })
    }
    fn parse(&mut self, host: &dyn ServerHost, json: &Value) -> Option<Make> {
        let kind = json.get("type")?.as_str()?;
        let kind = kind.strip_prefix("minecraft:").unwrap_or(kind);
        let mut result = json.get("result").or_else(|| json.get("output"))?;
        let mut times = 1;
        if let Some(sure) = result.get("percentages").and_then(Value::as_array) {
            // Only what always comes out counts.
            times = sure.iter().filter(|p| p.as_f64() == Some(1.0)).count() as i64;
            result = result.get("result")?;
        }
        let (out, n) = match result {
            Value::String(s) => (s.clone(), 1),
            Value::Object(o) if o.get("components").is_none_or(|c| c.as_object().is_some_and(|c| c.is_empty())) => {
                (o.get("id").or_else(|| o.get("item"))?.as_str()?.to_owned(), o.get("count").and_then(Value::as_i64).unwrap_or(1))
            }
            _ => return None,
        };
        let n = n * times;
        if n < 1 { return None; }
        let (way, needs) = match kind {
            "crafting_shaped" | "extendedcrafting:shaped_table" => {
                let rows: Vec<Vec<char>> = json.get("pattern")?.as_array()?.iter().map(|r| r.as_str().unwrap_or("").chars().collect()).collect();
                let w = rows.iter().map(Vec::len).max()?;
                let (mut slots, mut needs, mut seen) = (vec![], vec![], HashMap::new());
                for row in &rows {
                    for x in 0..w {
                        let c = row.get(x).copied().unwrap_or(' ');
                        if c == ' ' { slots.push(None); continue; }
                        if !seen.contains_key(&c) {
                            let mut need = self.need(host, json.get("key")?.get(c.to_string())?)?;
                            need.n = 0;
                            seen.insert(c, needs.len());
                            needs.push(need);
                        }
                        let at = seen[&c];
                        needs[at].n += 1;
                        slots.push(Some(at));
                    }
                }
                let way = if kind == "crafting_shaped" { Way::Grid { w: w as u32, h: rows.len() as u32, slots } } else { Way::Machine };
                (way, needs)
            }
            "crafting_shapeless" => {
                let mut needs = vec![];
                for v in json.get("ingredients")?.as_array()? { needs.push(self.need(host, v)?); }
                let count = needs.len();
                let w = if count <= 4 { 2 } else { 3 };
                let slots = (0..w * w).map(|i| (i < count).then_some(i)).collect();
                (Way::Grid { w: w as u32, h: w as u32, slots }, needs)
            }
            "smelting" | "stonecutting" | "ae2:transform" | "extendedcrafting:shapeless_table" | "extendedcrafting:combination"
            | "energizedpower:crusher" | "energizedpower:pulverizer" | "energizedpower:compressor" | "energizedpower:metal_press"
            | "energizedpower:sawmill" | "energizedpower:alloy_furnace" | "energizedpower:assembling_machine" => {
                let mut needs = vec![];
                for field in ["input", "ingredient"] { if let Some(v) = json.get(field) { needs.push(self.need(host, v)?); } }
                if let Some(list) = json.get("ingredients") { for v in list.as_array()? { needs.push(self.need(host, v)?); } }
                if needs.is_empty() { return None; }
                (Way::Machine, needs)
            }
            _ => return None,
        };
        Some(Make { out, n, way, needs })
    }
}
