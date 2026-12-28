//! The bee: its boxes, and how it flies. The game keeps the two trees, so that a bee is two calls.
use crate::bees::*;
use mod_api::*;
use std::sync::Mutex;

static KEPT: Mutex<Option<(KeptModel, KeptModel)>> = Mutex::new(None);
fn body() -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let at = PartPose::offset;
    let b = CubeListBuilder::create;
    mesh.add_or_replace_child(root, "body", b().tex_offs(0, 0).add_box([-4.0, -3.5, -4.0], [8.0, 7.0, 9.0]), at(0.0, 0.0, 0.0));
    mesh.add_or_replace_child(root, "collar", b().tex_offs(0, 36).add_box([-4.5, -4.0, -1.0], [9.0, 8.0, 2.0]), at(0.0, 0.0, -3.6));
    mesh.add_or_replace_child(root, "head", b().tex_offs(0, 20).add_box([-3.0, -2.5, -3.0], [6.0, 5.0, 3.0]), at(0.0, 0.6, -4.4));
    mesh.add_or_replace_child(root, "feeler_l", b().tex_offs(24, 20).add_box([-0.5, -2.0, -0.5], [1.0, 2.0, 1.0]), PartPose::offset_and_rotation(1.6, -1.7, -6.6, 0.5, 0.0, 0.25));
    mesh.add_or_replace_child(root, "feeler_r", b().tex_offs(24, 20).add_box([-0.5, -2.0, -0.5], [1.0, 2.0, 1.0]), PartPose::offset_and_rotation(-1.6, -1.7, -6.6, 0.5, 0.0, -0.25));
    mesh.add_or_replace_child(root, "sting", b().tex_offs(36, 20).add_box([-0.5, -0.5, 0.0], [1.0, 1.0, 2.0]), at(0.0, 0.4, 5.0));
    let mut legs = b().tex_offs(24, 20);
    for z in [-2.4, 0.2, 2.8] { for x in [-2.6, 1.6] { legs = legs.add_box([x, 0.0, z], [1.0, 1.6, 1.0]); } }
    mesh.add_or_replace_child(root, "legs", legs, at(0.0, 3.5, 0.0));
    mesh.add_or_replace_child(root, "pouch_l", b().tex_offs(0, 30).add_box([-1.0, 0.0, -1.0], [2.0, 2.0, 2.0]), at(3.0, 3.8, 0.8));
    mesh.add_or_replace_child(root, "pouch_r", b().tex_offs(0, 30).add_box([-1.0, 0.0, -1.0], [2.0, 2.0, 2.0]), at(-3.0, 3.8, 0.8));
    LayerDefinition::create(mesh, 64, 64).bake_root()
}
fn wings() -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let b = CubeListBuilder::create;
    let flat = [Direction::Up, Direction::Down];
    mesh.add_or_replace_child(root, "front_l", b().tex_offs(-6, 0).add_box_faces([0.0, 0.0, -2.0], [8.0, 0.0, 6.0], &flat), PartPose::offset(1.2, -3.6, -1.6));
    mesh.add_or_replace_child(root, "front_r", b().tex_offs(-6, 0).mirror().add_box_faces([-8.0, 0.0, -2.0], [8.0, 0.0, 6.0], &flat), PartPose::offset(-1.2, -3.6, -1.6));
    mesh.add_or_replace_child(root, "back_l", b().tex_offs(-6, 0).add_box_faces([0.0, 0.0, -2.0], [8.0, 0.0, 6.0], &flat), PartPose::offset(1.0, -3.5, 1.8));
    mesh.add_or_replace_child(root, "back_r", b().tex_offs(-6, 0).mirror().add_box_faces([-8.0, 0.0, -2.0], [8.0, 0.0, 6.0], &flat), PartPose::offset(-1.0, -3.5, 1.8));
    mesh.add_or_replace_child(root, "crystal", b().tex_offs(0, 8).add_box([-1.0, -1.5, -1.0], [2.0, 3.0, 2.0]), PartPose::offset(0.0, -4.4, 2.4));
    LayerDefinition::create(mesh, 32, 32).bake_root()
}
/// Gives the game the two trees, once.
pub fn prepare(host: &mut dyn ClientHost) {
    let mut kept = KEPT.lock().unwrap();
    if kept.is_some() { return; }
    let (Ok(a), Ok(b)) = (Identifier::parse("metabees:bee"), Identifier::parse("metabees:wings")) else { return };
    if let (Ok(a), Ok(b)) = (host.keep_model(&a, &body()), host.keep_model(&b, &wings())) { *kept = Some((a, b)); }
}

pub fn index(id: &str) -> Option<usize> { BEES.iter().position(|b| b.id == id) }
/// A colour that runs round the wheel, for the Prism Bee.
pub fn rainbow(t: f32) -> u32 {
    let part = |o: f32| (150.0 + 105.0 * (t * 0.06 + o).sin()) as u32;
    part(0.0) << 16 | part(2.09) << 8 | part(4.19)
}
/// A bee around the pose's origin, its head towards +z. `t` is in ticks, `full` shows its pouches.
pub fn draw(d: &mut dyn BlockEntityDrawContext, bee: usize, t: f32, full: bool, size: f32) {
    let Some((body, wings)) = *KEPT.lock().unwrap() else { return };
    let look = &BEES[bee];
    d.push();
    d.scale([size, -size, -size]);
    // The rear sways, the feelers and legs with it.
    let sway = (t * 0.35).sin();
    let pose = PartPose::offset_and_rotation;
    let parts = [
        PartOverride::new(4, pose(1.6, -1.7, -6.6, 0.5 + 0.12 * sway, 0.0, 0.25), true),
        PartOverride::new(5, pose(-1.6, -1.7, -6.6, 0.5 - 0.12 * sway, 0.0, -0.25), true),
        PartOverride::new(7, pose(0.0, 3.5, 0.0, 0.18 * sway, 0.0, 0.0), true),
        PartOverride::new(8, pose(3.0, 3.8, 0.8, 0.0, 0.0, 0.0), full),
        PartOverride::new(9, pose(-3.0, 3.8, 0.8, 0.0, 0.0, 0.0), full),
    ];
    d.kept_model(body, &parts, &format!("metabees:entity/bee_{}", look.id), 0xFF_FFFF);
    let beat = (t * 2.1).sin();
    let (a, b) = (0.55 * beat - 0.35, 0.5 * (t * 2.1 - 0.9).sin() - 0.25);
    let meta = look.group > 0;
    let tint = match look.group { 0 => 0xF4_FAFF, 1 => light(look.body), _ => rainbow(t) };
    let flaps = [
        PartOverride::new(1, pose(1.2, -3.6, -1.6, 0.0, 0.25, a), true),
        PartOverride::new(2, pose(-1.2, -3.6, -1.6, 0.0, -0.25, -a), true),
        PartOverride::new(3, pose(1.0, -3.5, 1.8, 0.0, -0.45, b), true),
        PartOverride::new(4, pose(-1.0, -3.5, 1.8, 0.0, 0.45, -b), true),
        PartOverride::new(5, pose(0.0, -4.4 + 0.2 * (t * 0.12).sin(), 2.4, 0.0, t * 0.08, 0.0), meta),
    ];
    if meta { d.unlit(true); }
    d.kept_model(wings, &flaps, "metabees:entity/bee_wings", tint);
    if meta { d.unlit(false); }
    d.pop();
}
fn light(c: u32) -> u32 { [16, 8, 0].iter().fold(0, |o, s| { let v = c >> s & 255; o | (v + (255 - v) * 2 / 5) << s }) }

// --- how a working bee flies ---
use crate::{base::Pos, route::along};
type P = [f32; 3];
fn mix(a: P, b: P, t: f32) -> P { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }
fn chance(seed: u32) -> f32 { let x = seed.wrapping_mul(0x9E37_79B1) ^ (seed >> 13).wrapping_mul(0x85EB_CA6B); (x >> 8 & 0xFFFF) as f32 / 65535.0 }
pub struct Fly { pub at: P, pub yaw: f32, pub tilt: f32, pub size: f32, pub full: bool }
/// Which trip bee number `n` is on at time `t`, and how far: 0 to 1. None while it is at home.
pub fn trip(t: f32, n: u32, seed: u32) -> Option<(u32, f32)> {
    let long = 190.0 + 60.0 * chance(seed ^ n * 31);
    let whole = t + long * (n as f32 * 0.29 + chance(seed + n));
    let u = (whole / long).fract();
    (u <= 0.9).then_some(((whole / long).floor() as u32, u / 0.9))
}
/// Where it is then: out of the door, a little dance, along its `way` to the nectar, and home.
/// `lean` is where it leans to while it drinks.
pub fn fly(u: f32, door: P, out: P, way: &[Pos], lean: P) -> Fly {
    let ease = |k: f32| { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) * 0.5 + k * 0.5 };
    let front = along(way, 0.0);
    let place = |u: f32| -> P {
        let u = u.clamp(0.0, 1.0);
        let mut p = match u {
            ..0.05 => mix(door, front, ease(u / 0.05)),
            0.05..0.17 => {
                // The dance: a figure of eight in front of the door.
                let v = (u - 0.05) / 0.12;
                let s = (v * std::f32::consts::PI).sin();
                [front[0] + out[2] * 0.2 * (v * 12.6).sin() * s, front[1] + 0.12 * (v * 25.1).sin() * s, front[2] + out[0] * 0.2 * (v * 12.6).sin() * s]
            }
            0.17..0.42 => along(way, ease((u - 0.17) / 0.25)),
            0.42..0.55 => {
                let v = (u - 0.42) / 0.13;
                let (s, m) = ((v * std::f32::consts::PI).sin(), along(way, 1.0));
                [m[0] + s * (lean[0] + 0.08 * (v * 8.0).sin()), m[1] + s * (lean[1] + 0.05 * (v * 13.0).sin()), m[2] + s * (lean[2] + 0.08 * (v * 8.0).cos())]
            }
            0.55..0.90 => along(way, 1.0 - ease((u - 0.55) / 0.35)),
            _ => mix(front, door, ease((u - 0.90) / 0.10)),
        };
        p[1] += 0.04 * (u * 60.0).sin();
        p
    };
    let (a, b) = (place(u - 0.006), place(u + 0.006));
    let turn = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let flat = (turn[0] * turn[0] + turn[2] * turn[2]).sqrt();
    Fly { at: place(u), yaw: turn[0].atan2(turn[2]).to_degrees(), tilt: -turn[1].atan2(flat.max(0.02)).to_degrees() * 0.5, size: (u / 0.06).min((1.0 - u) / 0.06).clamp(0.25, 1.0), full: u > 0.5 }
}
pub fn show(d: &mut dyn BlockEntityDrawContext, bee: usize, t: f32, f: &Fly, size: f32) {
    d.push();
    d.translate(f.at);
    d.rotate_about([0.0, 1.0, 0.0], f.yaw, [0.0; 3]);
    d.rotate_about([1.0, 0.0, 0.0], f.tilt, [0.0; 3]);
    draw(d, bee, t, f.full, size * f.size);
    d.pop();
}
