//! Grid A* over a zone's 1-unit collision grid, for the client's auto-walk (`docs/specs/client.md` §9.6).
//!
//! The path is only a guide: the hero still walks it by stick input, so the server's movement check holds
//! as for held keys. One request is one search; the scratch tables are sized once to the grid and reused.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use rb_sim_math::{len2, sqrt};

use super::grid::CollisionGrid;

/// Most waypoints one path holds; a longer route ends early and the walker asks again from its end.
pub const PATH_MAX_POINTS: usize = 256;
/// Clearance the straightened segments keep from blocked cells: the avatar radius (0.36) and a margin.
pub const PATH_CLEARANCE: f32 = 0.42;
/// Cells one search may close (a sixth of an overworld zone): an unreachable goal costs this, not the zone.
const MAX_EXPANSIONS: u32 = 180_000;
/// Longest straightened segment, so a long open field still bends where the cells do.
const MAX_SEGMENT: f32 = 48.0;
/// Distance between two clearance samples along a segment.
const SAMPLE_STEP: f32 = 0.25;
/// How far (in cells) a blocked start or goal looks for walkable ground.
const NEAR_START: i32 = 4;
const NEAR_GOAL: i32 = 12;
/// How far (in cells) around a point [`PathFinder::reached`] looks for flooded ground: a gate's middle can sit on a
/// prop's collider or the zone's edge.
const NEAR_REACH: i32 = 4;

const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;
const UNSEEN: u32 = u32::MAX;
const CLOSED: u8 = 0x80;
const DIR_MASK: u8 = 0x0F;
const NO_DIR: u8 = 0x0F;
/// The eight steps `(dx, dz, cost)`: the four sides, then the corners.
const DIRS: [(i32, i32, u32); 8] = [
    (1, 0, STRAIGHT),
    (-1, 0, STRAIGHT),
    (0, 1, STRAIGHT),
    (0, -1, STRAIGHT),
    (1, 1, DIAGONAL),
    (1, -1, DIAGONAL),
    (-1, 1, DIAGONAL),
    (-1, -1, DIAGONAL),
];

/// The result flag of [`PathFinder::find`]: the path ends at the goal (else as near as the search got).
pub const PATH_REACHED: u32 = 1 << 31;

/// A* scratch for one grid size and the last path's waypoints (`x, z` pairs, the start left out).
#[derive(Debug, Default)]
pub struct PathFinder {
    width: u32,
    depth: u32,
    g: Vec<u32>,
    /// Low nibble: the step that reached the cell (`NO_DIR` for the start); `CLOSED` once expanded.
    flags: Vec<u8>,
    open: BinaryHeap<Reverse<(u32, u32)>>,
    cells: Vec<u32>,
    points: Vec<f32>,
}

impl PathFinder {
    pub fn new() -> Self {
        Self::default()
    }

    /// The waypoints of the last `find`, `x, z` pairs.
    pub fn points(&self) -> &[f32] {
        &self.points
    }

    /// Sizes the tables for the grid; allocates only when the grid size changes (overworld vs dungeon).
    fn fit(&mut self, grid: &CollisionGrid) {
        let (w, d) = grid.dimensions();
        if w == self.width && d == self.depth && !self.g.is_empty() {
            return;
        }
        let n = (w as usize) * (d as usize);
        self.width = w;
        self.depth = d;
        self.g = vec![UNSEEN; n];
        self.flags = vec![0; n];
        self.open = BinaryHeap::with_capacity(1 << 15);
        self.cells = Vec::with_capacity(4096);
        self.points = Vec::with_capacity(PATH_MAX_POINTS * 2);
    }

    /// Finds a route from `(fx, fz)` to `(tx, tz)` (world units). Returns the waypoint count, with
    /// [`PATH_REACHED`] set when the route ends at the goal; 0 when the start has no walkable ground.
    pub fn find(&mut self, grid: &CollisionGrid, fx: f32, fz: f32, tx: f32, tz: f32) -> u32 {
        self.fit(grid);
        self.points.clear();
        self.cells.clear();
        let (ox, oz) = grid.origin();
        let (ox, oz) = (ox as f32, oz as f32);
        let w = self.width as i32;
        let Some(start) = nearest_cell(grid, fx - ox, fz - oz, NEAR_START) else {
            return 0;
        };
        let goal = nearest_cell(grid, tx - ox, tz - oz, NEAR_GOAL);
        let (gx, gz) = goal.unwrap_or(((tx - ox).floor() as i32, (tz - oz).floor() as i32));

        self.g.fill(UNSEEN);
        self.flags.fill(0);
        self.open.clear();
        let si = (start.1 * w + start.0) as u32;
        self.g[si as usize] = 0;
        self.flags[si as usize] = NO_DIR;
        self.open
            .push(Reverse((octile(start.0, start.1, gx, gz), si)));
        let mut best = si;
        let mut best_h = octile(start.0, start.1, gx, gz);
        let mut reached = false;
        let mut expanded = 0u32;
        while let Some(Reverse((_, at))) = self.open.pop() {
            let a = at as usize;
            if self.flags[a] & CLOSED != 0 {
                continue;
            }
            self.flags[a] |= CLOSED;
            let cx = (at % self.width) as i32;
            let cz = (at / self.width) as i32;
            let h = octile(cx, cz, gx, gz);
            if h < best_h {
                best_h = h;
                best = at;
            }
            if cx == gx && cz == gz {
                reached = true;
                best = at;
                break;
            }
            expanded += 1;
            if expanded > MAX_EXPANSIONS {
                break;
            }
            let ga = self.g[a];
            for (dir, &(dx, dz, cost)) in DIRS.iter().enumerate() {
                let nx = cx + dx;
                let nz = cz + dz;
                if !grid.is_cell_walkable(nx, nz) {
                    continue;
                }
                // No corner cutting: a diagonal step needs both sides open.
                if dx != 0
                    && dz != 0
                    && !(grid.is_cell_walkable(cx + dx, cz) && grid.is_cell_walkable(cx, cz + dz))
                {
                    continue;
                }
                let n = (nz * w + nx) as usize;
                let ng = ga + cost;
                if self.flags[n] & CLOSED != 0 || ng >= self.g[n] {
                    continue;
                }
                self.g[n] = ng;
                self.flags[n] = dir as u8;
                self.open
                    .push(Reverse((ng + octile(nx, nz, gx, gz), n as u32)));
            }
        }

        // The cells from the end back to the start, then in walking order.
        let mut at = best;
        loop {
            self.cells.push(at);
            let dir = self.flags[at as usize] & DIR_MASK;
            if dir == NO_DIR {
                break;
            }
            let (dx, dz, _) = DIRS[dir as usize];
            let px = (at % self.width) as i32 - dx;
            let pz = (at / self.width) as i32 - dz;
            at = (pz * w + px) as u32;
        }
        self.cells.reverse();
        let truncated = self.straighten(grid, fx, fz, ox, oz);
        // End on the exact goal when it can be stood on and seen from the last waypoint.
        if reached
            && goal.is_some()
            && !truncated
            && grid.is_circle_walkable(tx, tz, PATH_CLEARANCE)
        {
            let n = self.points.len();
            let (lx, lz) = if n >= 2 {
                (self.points[n - 2], self.points[n - 1])
            } else {
                (fx, fz)
            };
            if n / 2 < PATH_MAX_POINTS && clear(grid, lx, lz, tx, tz) {
                self.points.push(tx);
                self.points.push(tz);
            }
        }
        let count = (self.points.len() / 2) as u32;
        if reached && !truncated {
            count | PATH_REACHED
        } else {
            count
        }
    }

    /// Floods the ground a walker at `(fx, fz)` (world units) can reach, for [`Self::reached`]: the cells A* could
    /// ever close from there (four-way steps reach the same cells as its eight without corner cutting). False when
    /// the start has no walkable ground. One flood per call, over the scratch `find` uses: a later `find` clears it.
    /// It fills row by row, so the stack holds one cell per stretch of a row, not per cell, and stays small.
    pub fn flood(&mut self, grid: &CollisionGrid, fx: f32, fz: f32) -> bool {
        self.fit(grid);
        self.flags.fill(0);
        self.cells.clear();
        let (ox, oz) = grid.origin();
        let Some((sx, sz)) = nearest_cell(grid, fx - ox as f32, fz - oz as f32, NEAR_START) else {
            return false;
        };
        let w = self.width as i32;
        self.cells.push((sz * w + sx) as u32);
        while let Some(at) = self.cells.pop() {
            let cx = (at % self.width) as i32;
            let cz = (at / self.width) as i32;
            if self.flags[at as usize] & CLOSED != 0 {
                continue;
            }
            let (mut lo, mut hi) = (cx, cx);
            while self.unflooded(grid, lo - 1, cz) {
                lo -= 1;
            }
            while self.unflooded(grid, hi + 1, cz) {
                hi += 1;
            }
            let row = (cz * w) as usize;
            self.flags[row + lo as usize..=row + hi as usize].fill(CLOSED);
            for nz in [cz - 1, cz + 1] {
                let mut open = false;
                for nx in lo..=hi {
                    let next = self.unflooded(grid, nx, nz);
                    if next && !open {
                        self.cells.push((nz * w + nx) as u32);
                    }
                    open = next;
                }
            }
        }
        true
    }

    #[inline]
    fn unflooded(&self, grid: &CollisionGrid, lx: i32, lz: i32) -> bool {
        grid.is_cell_walkable(lx, lz)
            && self.flags[(lz * self.width as i32 + lx) as usize] & CLOSED == 0
    }

    /// After [`Self::flood`]: whether flooded ground lies within [`NEAR_REACH`] cells of `(x, z)` (world units).
    pub fn reached(&self, grid: &CollisionGrid, x: f32, z: f32) -> bool {
        let (ox, oz) = grid.origin();
        let cx = (x - ox as f32).floor() as i32;
        let cz = (z - oz as f32).floor() as i32;
        let (w, d) = (self.width as i32, self.depth as i32);
        for lz in (cz - NEAR_REACH).max(0)..=(cz + NEAR_REACH).min(d - 1) {
            for lx in (cx - NEAR_REACH).max(0)..=(cx + NEAR_REACH).min(w - 1) {
                if self
                    .flags
                    .get((lz * w + lx) as usize)
                    .is_some_and(|f| f & CLOSED != 0)
                {
                    return true;
                }
            }
        }
        false
    }

    /// String-pulls `cells` into straight segments that keep [`PATH_CLEARANCE`] from every blocked cell.
    /// True when the waypoints ran out before the last cell.
    fn straighten(&mut self, grid: &CollisionGrid, fx: f32, fz: f32, ox: f32, oz: f32) -> bool {
        let n = self.cells.len();
        let w = self.width;
        let centre =
            |c: u32| -> (f32, f32) { (ox + (c % w) as f32 + 0.5, oz + (c / w) as f32 + 0.5) };
        let (mut ax, mut az) = (fx, fz);
        let mut anchor = 0usize;
        let mut k = 1usize;
        while k < n && self.points.len() / 2 < PATH_MAX_POINTS {
            let mut last = anchor;
            while k < n {
                let (cx, cz) = centre(self.cells[k]);
                if len2(cx - ax, cz - az) > MAX_SEGMENT * MAX_SEGMENT
                    || !clear(grid, ax, az, cx, cz)
                {
                    break;
                }
                last = k;
                k += 1;
            }
            // The next cell is always one step on: take it when nothing farther is clear.
            if last == anchor {
                last = k.min(n - 1);
                k = last + 1;
            }
            let (px, pz) = centre(self.cells[last]);
            self.points.push(px);
            self.points.push(pz);
            ax = px;
            az = pz;
            anchor = last;
        }
        k < n
    }
}

/// Octile distance in cost units.
#[inline]
fn octile(ax: i32, az: i32, bx: i32, bz: i32) -> u32 {
    let dx = (ax - bx).unsigned_abs();
    let dz = (az - bz).unsigned_abs();
    let (lo, hi) = if dx < dz { (dx, dz) } else { (dz, dx) };
    STRAIGHT * hi + (DIAGONAL - STRAIGHT) * lo
}

/// The walkable cell nearest local point `(lx, lz)` within `reach` cells, ring by ring.
fn nearest_cell(grid: &CollisionGrid, lx: f32, lz: f32, reach: i32) -> Option<(i32, i32)> {
    let cx = lx.floor() as i32;
    let cz = lz.floor() as i32;
    if grid.is_cell_walkable(cx, cz) {
        return Some((cx, cz));
    }
    for r in 1..=reach {
        let mut found: Option<(i32, i32)> = None;
        let mut found_d = f32::MAX;
        for dz in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dz.abs() != r {
                    continue;
                }
                if !grid.is_cell_walkable(cx + dx, cz + dz) {
                    continue;
                }
                let d = len2((cx + dx) as f32 + 0.5 - lx, (cz + dz) as f32 + 0.5 - lz);
                if d < found_d {
                    found_d = d;
                    found = Some((cx + dx, cz + dz));
                }
            }
        }
        if found.is_some() {
            return found;
        }
    }
    None
}

/// True when a circle of [`PATH_CLEARANCE`] slides from `a` to `b` without touching a blocked cell.
fn clear(grid: &CollisionGrid, ax: f32, az: f32, bx: f32, bz: f32) -> bool {
    let dx = bx - ax;
    let dz = bz - az;
    let len = sqrt(len2(dx, dz));
    let steps = (len / SAMPLE_STEP).ceil() as u32;
    for i in 1..=steps.max(1) {
        let t = i as f32 / steps.max(1) as f32;
        if !grid.is_circle_walkable(ax + dx * t, az + dz * t, PATH_CLEARANCE) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walled() -> CollisionGrid {
        // A 40×40 field with a wall at x = 20 from z = 0 to z = 34: the way round is by the top.
        let mut g = CollisionGrid::new(0, 0, 40, 40, true);
        for z in 0..35 {
            g.set_cell_walkable(20, z, false);
        }
        g
    }

    #[test]
    fn goes_round_a_wall() {
        let g = walled();
        let mut p = PathFinder::new();
        let r = p.find(&g, 5.5, 5.5, 35.5, 5.5);
        assert!(r & PATH_REACHED != 0);
        let n = (r & !PATH_REACHED) as usize;
        assert!(n >= 2);
        let pts = p.points();
        // Some waypoint passes above the wall's end.
        assert!((0..n).any(|i| pts[i * 2 + 1] > 34.0));
        assert_eq!((pts[n * 2 - 2], pts[n * 2 - 1]), (35.5, 5.5));
        // Every segment is clear.
        let (mut ax, mut az) = (5.5, 5.5);
        for i in 0..n {
            assert!(clear(&g, ax, az, pts[i * 2], pts[i * 2 + 1]));
            ax = pts[i * 2];
            az = pts[i * 2 + 1];
        }
    }

    #[test]
    fn flood_stops_at_a_wall() {
        let mut g = CollisionGrid::new(0, 0, 40, 40, true);
        for z in 0..40 {
            g.set_cell_walkable(20, z, false);
        }
        let mut p = PathFinder::new();
        assert!(p.flood(&g, 5.5, 5.5));
        assert!(p.reached(&g, 15.5, 30.5));
        assert!(!p.reached(&g, 35.5, 5.5));
        // Open the wall at its end: the far side joins.
        g.set_cell_walkable(20, 39, true);
        assert!(p.flood(&g, 5.5, 5.5));
        assert!(p.reached(&g, 35.5, 5.5));
    }

    #[test]
    fn unreachable_goal_ends_near() {
        let mut g = CollisionGrid::new(0, 0, 40, 40, true);
        for z in 0..40 {
            g.set_cell_walkable(20, z, false);
        }
        let mut p = PathFinder::new();
        let r = p.find(&g, 5.5, 5.5, 35.5, 5.5);
        assert_eq!(r & PATH_REACHED, 0);
        let n = (r & !PATH_REACHED) as usize;
        assert!(n >= 1);
        assert!(p.points()[n * 2 - 2] < 20.0);
    }
}
