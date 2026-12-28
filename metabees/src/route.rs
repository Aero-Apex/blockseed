//! The way of a working bee: from the door through free air to the nectar, never through a block.
use crate::base::Pos;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub const SIDES: [Pos; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
/// No bee looks at more places than this for its way.
const MOST: usize = 420;
pub fn plus(a: Pos, b: Pos) -> Pos { std::array::from_fn(|i| a[i] + b[i]) }
fn noise(c: Pos, seed: u32) -> i32 {
    let x = c.iter().fold(seed ^ 0x9E37, |h, v| (h ^ *v as u32).wrapping_mul(0x85EB_CA6B).rotate_left(13));
    (x >> 20 & 7) as i32
}
/// From `start` to the first place of `goals`, side by side through places that are `free`.
/// `seed` makes every trip a little different.
pub fn find(start: Pos, goals: &[Pos], seed: u32, mut free: impl FnMut(Pos) -> bool) -> Option<Vec<Pos>> {
    if !free(start) { return None; }
    let guess = |c: Pos| goals.iter().map(|g| (0..3).map(|i| (g[i] - c[i]).abs()).sum::<i32>()).min().unwrap_or(0) * 8;
    let mut from: HashMap<Pos, (i32, Pos)> = HashMap::from([(start, (0, start))]);
    let mut open = BinaryHeap::from([Reverse((guess(start), 0, start))]);
    let mut looked = 0;
    while let Some(Reverse((_, cost, at))) = open.pop() {
        if from[&at].0 < cost { continue; }
        if goals.contains(&at) {
            let mut way = vec![at];
            while way[way.len() - 1] != start { way.push(from[&way[way.len() - 1]].1); }
            way.reverse();
            return Some(way);
        }
        looked += 1;
        if looked > MOST { return None; }
        for side in SIDES {
            let next = plus(at, side);
            if next[0].abs() > 8 || next[2].abs() > 8 || !(-5..=7).contains(&next[1]) { continue; }
            let cost = cost + 8 + noise(next, seed);
            if from.get(&next).is_some_and(|(c, _)| *c <= cost) || !free(next) { continue; }
            from.insert(next, (cost, at));
            open.push(Reverse((cost + guess(next), cost, next)));
        }
    }
    None
}
/// Where on the way: 0 is the middle of the first place, 1 the middle of the last. Each bend stays inside its place.
pub fn along(way: &[Pos], u: f32) -> [f32; 3] {
    let mid = |i: usize| way[i].map(|v| v as f32 + 0.5);
    let last = way.len() - 1;
    let s = u.clamp(0.0, 1.0) * last as f32 + 0.5;
    let i = (s.floor() as usize).min(last);
    let t = (s - i as f32).clamp(0.0, 1.0);
    let half = |a: usize, b: usize| -> [f32; 3] { let (a, b) = (mid(a), mid(b)); std::array::from_fn(|k| (a[k] + b[k]) / 2.0) };
    let (m, a, b) = (mid(i), if i == 0 { mid(0) } else { half(i - 1, i) }, if i == last { mid(last) } else { half(i, i + 1) });
    std::array::from_fn(|k| (1.0 - t) * (1.0 - t) * a[k] + 2.0 * t * (1.0 - t) * m[k] + t * t * b[k])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bees_fly_around_a_wall() {
        // A wall five wide and four high between the door and the flower.
        let wall = |c: Pos| c[0] == 2 && c[2].abs() <= 2 && (-1..=2).contains(&c[1]);
        for seed in 0..40 {
            let way = find([1, 0, 0], &[[4, 0, 0]], seed, |c| !wall(c)).unwrap();
            assert!(way.len() > 7 && way.iter().all(|c| !wall(*c)));
            for k in 0..=400 { let p = along(&way, k as f32 / 400.0); assert!(!wall(p.map(|v| v.floor() as i32)), "{p:?}"); }
        }
    }
    #[test]
    fn no_way_no_bee() {
        assert_eq!(find([1, 0, 0], &[[4, 0, 0]], 1, |c| c == [1, 0, 0]), None);
        assert_eq!(find([1, 0, 0], &[[1, 0, 0]], 1, |c| c == [1, 0, 0]), Some(vec![[1, 0, 0]]));
        assert_eq!(along(&[[1, 0, 0]], 0.7), [1.5, 0.5, 0.5]);
    }
}
