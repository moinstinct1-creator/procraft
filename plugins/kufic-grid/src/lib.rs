//! الكوفي: square Kufic in modules.
//!
//! The canvas is a lattice of modules, not of single cells: a square `S` cells on its side, and
//! between every two squares a band `B` cells thick, in both directions. Where two bands cross
//! there is a small `B` × `B` square, which is the small counter of a letter. A touch fills the
//! module under it whole, and a drag fills every module the finger's path crosses, in order: the
//! module is the pen, and there is no narrower one. `S` of 3 with `B` of 1 is «نسبة الربع», the
//! three-cells-thick bar with a one-cell channel, which is where it starts.
//!
//! The square's side on screen never changes: it is [`BLOCK`] canvas pixels whatever the canvas is
//! and whatever `S` and `B` are, so a bigger canvas is more room to write in, not bigger blocks.
//! `S` and `B` set the rhythm inside that fixed block, the cell and the band following it.
//!
//! Filled modules are kept by their place in the lattice, not by pixel, so raising `S` or `B` draws
//! the same composition larger rather than adding squares to it. The grid and the counts along its
//! edges are in the artwork's own draw list, so they go with the grid's switch: hidden before
//! sharing, they are in neither the picture nor the SVG.

use std::collections::BTreeMap;

use kit::canvas::{Artwork, Brush, DrawList, Phase, Tool};

/// The plugin's controls, by their place in `craft-extension.json`: the square's side in cells, the
/// band's thickness in cells, whether the grid shows.
static CONTROLS: kit::Controls<3> = kit::Controls::new([3.0, 1.0, 1.0]);

kit::controls!(CONTROLS);

const SQUARE: usize = 0;
const BAND: usize = 1;
const GRID: usize = 2;

const MOST_SQUARE: i32 = 12;
const MOST_BAND: i32 = 6;

/// The square's side on screen, canvas pixels: fixed, so the block is the same size on any canvas
/// and a bigger canvas is more blocks rather than bigger ones. A cell is this over `S`.
const BLOCK: f32 = 120.0;

/// The grid's lines, and the counts along its edges: grey, and see-through enough to draw over.
const GRID_INK: u32 = 0x4040404D;
/// The grid's line width, canvas pixels: two, so the lattice still reads at one screen pixel to the
/// canvas pixel, on a tablet as on a phone. Every line is a module's edge, at the one weight.
const GRID_WIDTH: f32 = 2.0;
const COUNT_INK: u32 = 0x3C3C3CE6;
/// The chip a count sits on, so it reads over ink as well as over paper.
const CHIP_INK: u32 = 0xFFFFFFC7;

/// What an artwork's data starts with, so one that doesn't hold up is not taken.
const MAGIC: &[u8; 4] = b"KUG2";

/// The most modules an artwork keeps, and the most it draws in one go: a canvas of 16,384 pixels a
/// side at six-pixel cells is 1,867,000 of them, and the app takes four million words of draw list.
const MOST_MODULES: usize = 1_000_000;
const MOST_SHAPES: usize = 200_000;

/// The digits, five rows of three, the leftmost the 4s bit.
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b001, 0b001],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// The cell's side, canvas pixels: the fixed block over the square's side in cells.
fn cell_pixels() -> f32 {
    let (square, _) = module();
    BLOCK / square.max(1) as f32
}

/// The square's side and the band's thickness, both in cells, as the controls have them.
fn module() -> (i32, i32) {
    let square = CONTROLS.get(SQUARE);
    let band = CONTROLS.get(BAND);
    let square = if square.is_finite() { (square.round() as i32).clamp(1, MOST_SQUARE) } else { 3 };
    let band = if band.is_finite() { (band.round() as i32).clamp(1, MOST_BAND) } else { 1 };
    (square, band)
}

/// Where module `index` starts along one axis, in cells, and how many cells it takes. The modules
/// take turns: the square, the band after it, the next square, and so on.
fn module_span(index: i32, square: i32, band: i32) -> (i32, i32) {
    let period = square + band;
    let turn = index.div_euclid(2);
    let is_band = index.rem_euclid(2) == 1;
    (turn * period + if is_band { square } else { 0 }, if is_band { band } else { square })
}

/// The module the cell `at` falls in, along one axis.
fn module_at(at: i32, square: i32, band: i32) -> i32 {
    let period = square + band;
    2 * at.div_euclid(period) + i32::from(at.rem_euclid(period) >= square)
}

/// The cells along one axis that a module's edge falls on: where a square meets a band, and where
/// a band meets the next square.
fn module_edges(along: i32, square: i32, band: i32) -> Vec<i32> {
    let mut edges = Vec::new();
    let mut index = 0;
    while index < 100_000 {
        let (start, _) = module_span(index, square, band);
        if start > along {
            break;
        }
        edges.push(start);
        index += 1;
    }
    edges
}

/// How many squares the lattice has along an axis of `along` cells: one to every period.
fn squares(along: i32, square: i32, band: i32) -> i32 {
    let period = square + band;
    if along <= 0 || period <= 0 {
        return 0;
    }
    (along + period - 1) / period
}

pub struct KuficGrid {
    width: u32,
    height: u32,
    /// The modules filled, by their place in the lattice, each with the colour it was filled with.
    modules: BTreeMap<(i32, i32), u32>,
    /// The colour the stroke going on fills with, and whether it erases instead.
    ink: u32,
    erasing: bool,
    smudging: bool,
    /// The cell the stroke last touched, so a drag fills the modules between.
    from: Option<(i32, i32)>,
    /// Whether the stroke going on changed what is drawn.
    changed: bool,
}

impl KuficGrid {
    fn cell(&self) -> f32 {
        cell_pixels()
    }

    /// How many cells the canvas is wide, and tall: the last may be cut short by the canvas's edge.
    fn columns(&self) -> i32 {
        let columns = (self.width as f32 / self.cell()).ceil();
        if columns.is_finite() { (columns as i32).max(0) } else { 0 }
    }

    fn rows(&self) -> i32 {
        let rows = (self.height as f32 / self.cell()).ceil();
        if rows.is_finite() { (rows as i32).max(0) } else { 0 }
    }

    /// The cell (`x`, `y`) falls in.
    fn cell_at(&self, x: f32, y: f32) -> (i32, i32) {
        let cell = self.cell();
        if !x.is_finite() || !y.is_finite() || cell <= 0.0 {
            return (0, 0);
        }
        (((x / cell).floor() as i32), ((y / cell).floor() as i32))
    }

    /// The module the cell (`col`, `row`) falls in.
    fn module_of(&self, col: i32, row: i32) -> (i32, i32) {
        let (square, band) = module();
        (module_at(col, square, band), module_at(row, square, band))
    }

    /// Fills (or clears) the module `at` whole. A module past the canvas's edge is not one the
    /// finger reached, so nothing is kept for it.
    fn paint(&mut self, at: (i32, i32)) {
        if self.smudging {
            return;
        }
        let (tx, ty) = at;
        let (square, band) = module();
        let (start, wide) = module_span(tx, square, band);
        let (top, high) = module_span(ty, square, band);
        if start >= self.columns() || top >= self.rows() || wide <= 0 || high <= 0 {
            return;
        }
        if self.erasing {
            if self.modules.remove(&at).is_some() {
                self.changed = true;
            }
        } else if self.modules.insert(at, self.ink) != Some(self.ink) {
            self.changed = true;
        }
    }

    /// The module `at` in canvas pixels: its left, top, right and bottom.
    fn rect(&self, at: (i32, i32)) -> (f32, f32, f32, f32) {
        let (square, band) = module();
        let cell = self.cell();
        let (left, wide) = module_span(at.0, square, band);
        let (top, high) = module_span(at.1, square, band);
        (
            left as f32 * cell,
            top as f32 * cell,
            (left + wide) as f32 * cell,
            (top + high) as f32 * cell,
        )
    }

    /// The lattice's lines, drawn where a module ends and the next begins: one path for the upright
    /// ones and one for the across ones, so a square and the band between it and the next read as
    /// two shapes rather than as one even grid.
    fn grid(&self, list: &mut DrawList, cell: f32) {
        let (square, band) = module();
        let (width, height) = (self.width as f32, self.height as f32);
        list.path(0, GRID_INK, GRID_WIDTH, false);
        for edge in module_edges(self.columns(), square, band) {
            let x = edge as f32 * cell;
            if x > width {
                break;
            }
            list.move_to(x, 0.0).line_to(x, height);
        }
        list.path(0, GRID_INK, GRID_WIDTH, false);
        for edge in module_edges(self.rows(), square, band) {
            let y = edge as f32 * cell;
            if y > height {
                break;
            }
            list.move_to(0.0, y).line_to(width, y);
        }
    }

    /// How many squares the canvas holds across and down, along its top edge and its left one, each
    /// on a chip of its own so a stroke under it does not swallow it.
    fn counts(&self, list: &mut DrawList, cell: f32) {
        let (square, band) = module();
        let across = digits(squares(self.columns(), square, band));
        let down = digits(squares(self.rows(), square, band));
        let unit = (cell / 5.0).max(1.0);
        let wide = across.len() as f32 * 4.0 * unit - unit;
        let high = 5.0 * unit;
        let pad = (unit * 0.5).max(1.0);
        let x = ((self.width as f32 - wide) / 2.0).max(pad);
        chip(list, x - pad, pad, x + wide + pad, high + pad);
        number(list, &across, x, pad, unit);
        let y = ((self.height as f32 - high) / 2.0).max(pad);
        chip(list, pad, y - pad, wide + pad, y + high + pad);
        number(list, &down, pad, y, unit);
    }
}

/// `from` to `to`, every cell the line between them covers: each step one cell across, down or
/// both, so a fast drag leaves no module out.
fn between(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = from;
    let (to_x, to_y) = to;
    let (across, down) = ((to_x - x).abs(), -(to_y - y).abs());
    let step_x = if x < to_x { 1 } else { -1 };
    let step_y = if y < to_y { 1 } else { -1 };
    let mut error = across + down;
    let mut cells = Vec::new();
    loop {
        cells.push((x, y));
        if x == to_x && y == to_y {
            break;
        }
        let twice = 2 * error;
        if twice >= down {
            error += down;
            x += step_x;
        }
        if twice <= across {
            error += across;
            y += step_y;
        }
        if cells.len() > 65_536 {
            break;
        }
    }
    cells
}

/// A box from (`x0`, `y0`) to (`x1`, `y1`) filled with `ink`.
fn boxed(list: &mut DrawList, ink: u32, x0: f32, y0: f32, x1: f32, y1: f32) {
    list.path(ink, 0, 0.0, false).move_to(x0, y0).line_to(x1, y0).line_to(x1, y1).line_to(x0, y1).close();
}

/// A box from (`x0`, `y0`) to (`x1`, `y1`) behind a count.
fn chip(list: &mut DrawList, x0: f32, y0: f32, x1: f32, y1: f32) {
    boxed(list, CHIP_INK, x0, y0, x1, y1);
}

/// `count`'s digits, most significant first.
fn digits(count: i32) -> Vec<u8> {
    let mut digits = Vec::new();
    let mut left = count.max(0) as u32;
    loop {
        digits.push((left % 10) as u8);
        left /= 10;
        if left == 0 {
            break;
        }
    }
    digits.reverse();
    digits
}

/// `digits` drawn from (`x`, `y`), each five of `unit` high.
fn number(list: &mut DrawList, digits: &[u8], x: f32, y: f32, unit: f32) {
    for (place, digit) in digits.iter().enumerate() {
        let Some(rows) = DIGITS.get(*digit as usize) else { continue };
        let left = x + place as f32 * 4.0 * unit;
        for (row, bits) in rows.iter().enumerate() {
            // a row's lit cells, side by side, as one bar
            let mut col = 0;
            while col < 3 {
                if bits & (0b100 >> col) == 0 {
                    col += 1;
                    continue;
                }
                let mut end = col;
                while end + 1 < 3 && bits & (0b100 >> (end + 1)) != 0 {
                    end += 1;
                }
                let (x0, x1) = (left + col as f32 * unit, left + (end + 1) as f32 * unit);
                let (y0, y1) = (y + row as f32 * unit, y + (row + 1) as f32 * unit);
                boxed(list, COUNT_INK, x0, y0, x1, y1);
                col = end + 1;
            }
        }
    }
}

impl Artwork for KuficGrid {
    fn new(width: u32, height: u32) -> Self {
        KuficGrid {
            width,
            height,
            modules: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            from: None,
            changed: false,
        }
    }

    fn brush(&mut self, brush: Brush) {
        self.ink = brush.colour;
        self.erasing = brush.tool == Tool::Erase;
        self.smudging = brush.tool == Tool::Smudge;
    }

    fn touch(&mut self, phase: Phase, x: f32, y: f32, _pressure: f32) -> bool {
        match phase {
            Phase::Down => {
                self.changed = false;
                let at = self.cell_at(x, y);
                self.from = Some(at);
                self.paint(self.module_of(at.0, at.1));
                self.changed
            }
            Phase::Moved => {
                let Some(from) = self.from else { return false };
                let to = self.cell_at(x, y);
                if to != from {
                    for cell in between(from, to) {
                        self.paint(self.module_of(cell.0, cell.1));
                    }
                    self.from = Some(to);
                }
                self.changed
            }
            Phase::Up => {
                self.from = None;
                self.changed
            }
            Phase::Off => {
                self.from = None;
                false
            }
        }
    }

    fn draw(&self, list: &mut DrawList) {
        let cell = self.cell();
        if !(cell > 0.0) {
            return;
        }
        let grid = CONTROLS.on(GRID);
        let (width, height) = (self.width as f32, self.height as f32);
        let mut drawn = 0;
        for (&at, &ink) in self.modules.iter() {
            let (x0, y0, x1, y1) = self.rect(at);
            if x0 >= width || y0 >= height || x1 <= 0.0 || y1 <= 0.0 {
                continue;
            }
            if drawn >= MOST_SHAPES {
                break;
            }
            boxed(list, ink, x0, y0, x1.min(width), y1.min(height));
            drawn += 1;
        }
        // over the modules, not under them: the edges of a filled block are still the edges to tap
        // on, and a count a stroke has covered says nothing
        if grid {
            self.grid(list, cell);
            self.counts(list, cell);
        }
    }

    fn save(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(8 + self.modules.len() * 12);
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&(self.modules.len() as u32).to_le_bytes());
        for (&(tx, ty), &ink) in self.modules.iter() {
            data.extend_from_slice(&tx.to_le_bytes());
            data.extend_from_slice(&ty.to_le_bytes());
            data.extend_from_slice(&ink.to_le_bytes());
        }
        data
    }

    fn load(width: u32, height: u32, data: &[u8]) -> Option<Self> {
        if data.get(..4)? != MAGIC {
            return None;
        }
        let count = u32::from_le_bytes(data.get(4..8)?.try_into().ok()?) as usize;
        if count > MOST_MODULES || data.len() != 8 + count * 12 {
            return None;
        }
        let mut grid = KuficGrid {
            width,
            height,
            modules: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            from: None,
            changed: false,
        };
        for i in 0..count {
            let at = 8 + i * 12;
            let tx = i32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?);
            let ty = i32::from_le_bytes(data.get(at + 4..at + 8)?.try_into().ok()?);
            let ink = u32::from_le_bytes(data.get(at + 8..at + 12)?.try_into().ok()?);
            // a module the canvas no longer has is kept: the square's side may come back down
            if tx < 0 || ty < 0 || tx > 1_000_000 || ty > 1_000_000 {
                continue;
            }
            grid.modules.insert((tx, ty), ink);
        }
        Some(grid)
    }
}

kit::canvas!(KuficGrid);
