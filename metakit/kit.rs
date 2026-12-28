//! Drawing helpers for the mod's own screens: shapes, panels, text and one list of clickable places.
use mod_api::{ClientHost, CursorShape, DrawContext, FocusKind, GuiVertex, Identifier, ItemKey, ItemStack, SoundPlay};
use std::collections::HashMap;

pub type Rect = [f32; 4];
pub const INK: u32 = 0xFFEE_F2F6;
pub const SOFT: u32 = 0xFFB9_C3CE;
pub const DIM: u32 = 0xFF92_9EAB;
pub const BACK: u32 = 0xFF0E_1217;
pub const PANEL: u32 = 0xFF17_1D24;
pub const RAISED: u32 = 0xFF20_2832;
pub const LINE: u32 = 0xFF31_3C49;
pub const GOLD: u32 = 0xFFFF_C94D;
pub const GREEN: u32 = 0xFF72_DB6A;
pub const RED: u32 = 0xFFFF_7B72;

pub fn inside([x, y, w, h]: Rect, [px, py]: [f32; 2]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

/// `a` towards `b` by `t` (0 to 1), channel by channel.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    (0..4).fold(0, |out, i| {
        let (p, q) = ((a >> (8 * i)) & 255, (b >> (8 * i)) & 255);
        out | (((p as f32 + (q as f32 - p as f32) * t).round() as u32) << (8 * i))
    })
}
pub fn alpha(color: u32, a: f32) -> u32 {
    (color & 0x00FF_FFFF) | (((color >> 24) as f32 * a.clamp(0.0, 1.0)) as u32) << 24
}
/// How far a smooth movement gets in `dt` seconds.
pub fn ease(dt: f32, speed: f32) -> f32 {
    1.0 - (-dt * speed).exp()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Circle,
    Square,
    Hexagon,
    Diamond,
    Star,
}

fn corners(shape: Shape, [cx, cy]: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let turn = std::f32::consts::TAU;
    let ring = |n: usize, start: f32, radius: &dyn Fn(usize) -> f32| {
        (0..n).map(|i| {
            let a = start + turn * i as f32 / n as f32;
            [cx + a.cos() * radius(i), cy + a.sin() * radius(i)]
        }).collect::<Vec<_>>()
    };
    match shape {
        Shape::Circle => ring(28, 0.0, &|_| r),
        Shape::Hexagon => ring(6, turn / 12.0, &|_| r * 1.12),
        Shape::Diamond => ring(4, 0.0, &|_| r * 1.3),
        Shape::Star => ring(16, turn / 32.0, &|i| if i % 2 == 0 { r * 1.22 } else { r * 1.02 }),
        Shape::Square => {
            let (o, i) = (r * 0.95, r * 0.7);
            [[-i, -o], [i, -o], [o, -i], [o, i], [i, o], [-i, o], [-o, i], [-o, -i]]
                .iter().map(|p| [cx + p[0], cy + p[1]]).collect()
        }
    }
}

/// A filled shape around `at`, `top` blending into `bottom`.
pub fn shape(d: &mut dyn DrawContext, kind: Shape, at: [f32; 2], r: f32, top: u32, bottom: u32) {
    let points = corners(kind, at, r);
    let tone = |p: [f32; 2]| GuiVertex { pos: p, argb: mix(top, bottom, (p[1] - at[1] + r) / (2.0 * r)) };
    let fan: Vec<[GuiVertex; 3]> = (0..points.len())
        .map(|i| [tone(at), tone(points[i]), tone(points[(i + 1) % points.len()])])
        .collect();
    d.triangles(&fan);
}

/// A soft light around `at`.
pub fn glow(d: &mut dyn DrawContext, at: [f32; 2], r: f32, color: u32) {
    let points = corners(Shape::Circle, at, r);
    let edge = color & 0x00FF_FFFF;
    let fan: Vec<[GuiVertex; 3]> = (0..points.len())
        .map(|i| [
            GuiVertex { pos: at, argb: color },
            GuiVertex { pos: points[i], argb: edge },
            GuiVertex { pos: points[(i + 1) % points.len()], argb: edge },
        ])
        .collect();
    d.triangles(&fan);
}

/// A straight line of any angle, `w` thick, from colour `ca` to `cb`.
pub fn line(d: &mut dyn DrawContext, a: [f32; 2], b: [f32; 2], w: f32, ca: u32, cb: u32) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.01 {
        return;
    }
    let (nx, ny) = (-dy / len * w / 2.0, dx / len * w / 2.0);
    let v = |p: [f32; 2], s: f32, argb: u32| GuiVertex { pos: [p[0] + nx * s, p[1] + ny * s], argb };
    d.triangles(&[
        [v(a, 1.0, ca), v(a, -1.0, ca), v(b, -1.0, cb)],
        [v(a, 1.0, ca), v(b, -1.0, cb), v(b, 1.0, cb)],
    ]);
}

/// A panel with a thin edge and cut corners.
pub fn panel(d: &mut dyn DrawContext, [x, y, w, h]: Rect, fill: u32, edge: u32) {
    d.fill([x + 1.0, y, w - 2.0, h], edge);
    d.fill([x, y + 1.0, w, h - 2.0], edge);
    d.fill([x + 1.0, y + 1.0, w - 2.0, h - 2.0], fill);
}
pub fn bar(d: &mut dyn DrawContext, [x, y, w, h]: Rect, part: f32, color: u32) {
    d.fill([x, y, w, h], 0xFF0A_0D11);
    let full = (w * part.clamp(0.0, 1.0)).round();
    if full > 0.0 {
        d.fill_gradient([x, y, full, h], mix(color, 0xFFFF_FFFF, 0.25), color);
    }
}
pub fn text_mid(d: &mut dyn DrawContext, text: &str, [x, y, w, h]: Rect, color: u32) {
    let at = [(x + (w - d.text_width(text)) / 2.0).floor(), (y + (h - 8.0) / 2.0).floor()];
    d.text(text, at, color, false);
}
/// `text`, cut with dots to fit `w`.
pub fn fit(d: &dyn DrawContext, text: &str, w: f32) -> String {
    if d.text_width(text) <= w {
        return text.to_owned();
    }
    let mut out: String = text.to_owned();
    while out.pop().is_some() {
        if d.text_width(&out) + 6.0 <= w {
            break;
        }
    }
    format!("{}...", out.trim_end())
}
/// The lines `text` takes in a column `w` wide.
pub fn wrap(d: &dyn DrawContext, text: &str, w: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    let space = d.text_width(" ");
    let mut used = 0.0;
    for word in text.split_whitespace() {
        let size = d.text_width(word);
        if used > 0.0 && used + space + size > w {
            lines.push(String::new());
            used = 0.0;
        }
        let Some(last) = lines.last_mut() else { continue };
        if used > 0.0 {
            last.push(' ');
            used += space;
        }
        last.push_str(word);
        used += size;
    }
    lines
}
/// 12345 as 12.3k: numbers that must fit a slot.
pub fn short(n: u64) -> String {
    let (div, unit) = match n {
        0..=9_999 => return n.to_string(),
        10_000..=999_999 => (1e3, "k"),
        1_000_000..=999_999_999 => (1e6, "M"),
        1_000_000_000..=999_999_999_999 => (1e9, "B"),
        _ => (1e12, "T"),
    };
    let v = n as f64 / div;
    if v < 100.0 { format!("{:.1}{unit}", (v * 10.0).floor() / 10.0) } else { format!("{:.0}{unit}", v.floor()) }
}

pub fn sound(host: &dyn ClientHost, id: &str, volume: f32, pitch: f32) {
    let _ = host.play_local_sound(&SoundPlay::ui(id).with_volume(volume).with_pitch(pitch), 0);
}

/// Items and their names, looked up once.
#[derive(Default)]
pub struct Items {
    keys: HashMap<String, Option<ItemKey>>,
    names: HashMap<String, String>,
}
impl Items {
    pub fn key(&mut self, host: &dyn ClientHost, id: &str) -> Option<ItemKey> {
        if let Some(key) = self.keys.get(id) {
            return *key;
        }
        let key = Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
        self.keys.insert(id.to_owned(), key);
        key
    }
    pub fn name(&mut self, host: &dyn ClientHost, id: &str) -> String {
        if let Some(name) = self.names.get(id) {
            return name.clone();
        }
        let name = match self.key(host, id) {
            Some(key) => host.hover_name(&ItemStack::of(key)),
            None => id.split(':').next_back().unwrap_or(id).replace('_', " "),
        };
        self.names.insert(id.to_owned(), name.clone());
        name
    }
    pub fn draw(&mut self, d: &mut dyn DrawContext, host: &dyn ClientHost, id: &str, at: [f32; 2], size: f32) {
        if let Some(key) = self.key(host, id) {
            d.item(key, at, size);
        }
    }
}

/// The places a frame drew that take a click. What the pointer is over is worked out from the
/// frame before, so a panel drawn on top keeps the clicks of what it covers.
pub struct Spots<H> {
    list: Vec<(Rect, H)>,
    pub mouse: [f32; 2],
    pub hot: Option<H>,
}
impl<H: Copy + PartialEq> Default for Spots<H> {
    fn default() -> Self {
        Self { list: Vec::new(), mouse: [-1.0; 2], hot: None }
    }
}
impl<H: Copy + PartialEq> Spots<H> {
    pub fn at(&self, at: [f32; 2]) -> Option<H> {
        self.list.iter().rev().find(|(rect, _)| inside(*rect, at)).map(|(_, hit)| *hit)
    }
    pub fn begin(&mut self, mouse: [f32; 2]) {
        self.mouse = mouse;
        self.hot = self.at(mouse);
        self.list.clear();
    }
    /// Marks `rect` as `hit` and says whether the pointer is over it.
    pub fn add(&mut self, d: &mut dyn DrawContext, rect: Rect, hit: H) -> bool {
        self.list.push((rect, hit));
        let hot = self.hot == Some(hit);
        if hot {
            d.request_cursor(CursorShape::PointingHand);
        }
        d.focus_target(rect, FocusKind::Row);
        hot
    }
    /// Takes the clicks in `rect` without being anything itself.
    pub fn cover(&mut self, rect: Rect, hit: H) {
        self.list.push((rect, hit));
    }
}
