//! What Jade would say about a bee at work. Those are drawn by their hive, so the game doesn't
//! know them as creatures, and Jade can't see them.
use crate::base::Pos;
use crate::bees::BEES;
use crate::kit::Items;
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

pub const JADE: &str = "jade_horizon:overlay";
/// How far a player can look at a bee, and how close to it is close enough, in blocks.
const REACH: f64 = 6.0;
const ROUND: f64 = 0.34;

struct Seen { t: f32, at: [f64; 3], bee: usize, item: String }
static SEEN: Mutex<Option<HashMap<(Pos, usize), Seen>>> = Mutex::new(None);
static ITEMS: Mutex<Option<Items>> = Mutex::new(None);

/// A hive has just drawn this bee.
pub fn saw(key: (Pos, usize), t: f32, at: [f64; 3], bee: usize, item: &str) {
    let mut seen = SEEN.lock().unwrap();
    let seen = seen.get_or_insert_default();
    if seen.len() > 400 { seen.retain(|_, s| (t - s.t).abs() < 2.0); }
    seen.insert(key, Seen { t, at, bee, item: item.into() });
}
/// How far along a look from `eye` in direction `way` something at `at` is, if the look meets it.
fn meets(eye: [f64; 3], way: [f64; 3], at: [f64; 3], round: f64) -> Option<f64> {
    let to: [f64; 3] = std::array::from_fn(|i| at[i] - eye[i]);
    let along: f64 = (0..3).map(|i| to[i] * way[i]).sum();
    let off: f64 = (0..3).map(|i| (to[i] - way[i] * along).powi(2)).sum::<f64>().sqrt();
    (along > 0.2 && along < REACH && off < round).then_some(along)
}
fn looked_at(host: &dyn ClientHost) -> Option<(usize, String)> {
    let camera = host.camera()?;
    let (yaw, pitch) = (f64::from(camera.yaw).to_radians(), f64::from(camera.pitch).to_radians());
    let way = [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()];
    let eye = camera.position;
    // Nothing behind a wall.
    let wall = match host.crosshair_target() {
        Some(CrosshairTarget::Block { hit, .. }) => (0..3).map(|i| (hit.point[i] - eye[i]).powi(2)).sum::<f64>().sqrt(),
        Some(CrosshairTarget::Entity { .. }) => return None,
        _ => REACH,
    };
    let mut seen = SEEN.lock().unwrap();
    let seen = seen.as_mut()?;
    let last = seen.values().map(|s| s.t).fold(f32::MIN, f32::max);
    seen.retain(|_, s| last - s.t < 1.5);
    let best = seen.values().filter_map(|s| Some((meets(eye, way, s.at, ROUND)?, s))).filter(|(d, _)| *d < wall + 0.2).min_by(|a, b| a.0.total_cmp(&b.0))?.1;
    Some((best.bee, best.item.clone()))
}
/// Draws the panel in Jade's place and look, if the player looks at such a bee.
pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext) -> bool {
    let Some((bee, item)) = looked_at(host) else { return false };
    let mut items = ITEMS.lock().unwrap();
    let items = items.get_or_insert_default();
    let id = format!("metabees:{}_bee", BEES[bee].id);
    let say = |key: &str, word: &str| host.translate(&format!("metabees.{key}")).unwrap_or_default().replace("%s", word);
    let mut lines = vec![(items.name(host, &id), 0xFFF0_F0F0)];
    if !item.is_empty() { let what = items.name(host, &item); lines.push((say("bee.likes", &what), 0xFFA0_A0A0)); }
    lines.push((say("bee.works", ""), 0xFFA0_A0A0));
    lines.push(("Metabees".into(), 0xFF7A_9CFF));
    let wide = lines.iter().map(|(l, _)| d.text_width(l)).fold(0.0, f32::max) + 28.0;
    let high = lines.len() as f32 * 10.0 + 7.0;
    let (x0, y0, x1, y1) = (4, 4, 4 + wide.round() as i32, 4 + high as i32);
    let box_ = |x0, y0, x1, y1, color| GuiDraw::Fill { x0, y0, x1, y1, color };
    let mut ops = vec![
        box_(x0 + 1, y0, x1 - 1, y1, 0xE01A_1A1A), box_(x0, y0 + 1, x0 + 1, y1 - 1, 0xE01A_1A1A), box_(x1 - 1, y0 + 1, x1, y1 - 1, 0xE01A_1A1A),
        box_(x0 + 1, y0 + 1, x1 - 1, y0 + 2, 0xFF3A_3A3A), box_(x0 + 1, y1 - 2, x1 - 1, y1 - 1, 0xFF2A_2A2A),
        GuiDraw::FillGradient { x0: x0 + 1, y0: y0 + 1, x1: x0 + 2, y1: y1 - 1, top: 0xFF3A_3A3A, bottom: 0xFF2A_2A2A },
        GuiDraw::FillGradient { x0: x1 - 2, y0: y0 + 1, x1: x1 - 1, y1: y1 - 1, top: 0xFF3A_3A3A, bottom: 0xFF2A_2A2A },
    ];
    for (i, (line, color)) in lines.iter().enumerate() { ops.push(GuiDraw::Text { text: Text::literal(line), x: x0 + 24, y: y0 + 4 + i as i32 * 10, color: *color, shadow: false }); }
    let _ = d.gui_paint(&ops);
    items.draw(d, host, &id, [8.0, 4.0 + (high - 16.0) / 2.0], 16.0);
    true
}

#[cfg(test)]
mod tests {
    use super::meets;
    #[test]
    fn a_look_meets_what_is_before_it() {
        assert_eq!(meets([0.0; 3], [0.0, 0.0, 1.0], [0.1, 0.0, 3.0], 0.3), Some(3.0));
        assert_eq!(meets([0.0; 3], [0.0, 0.0, 1.0], [0.6, 0.0, 3.0], 0.3), None);
        assert_eq!(meets([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, -3.0], 0.3), None);
    }
}
