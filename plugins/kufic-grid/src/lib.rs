//! الكوفي: square Kufic in the three shapes of its lattice.
//!
//! The canvas is a lattice of shapes, and the shape is the unit: a big square three units on its
//! side, a rectangle three units long and one unit thick between two neighbours in each direction,
//! and a small square one unit across where two rectangles cross. A touch fills the whole shape
//! under it and a drag fills every shape the finger's path crosses, in order.
//!
//! The small squares are not coloured by default: they are the crossing of two gaps, so a touch on
//! one does nothing and a drag passes over it. `crossings` turns them into shapes that take colour
//! too, off by default, for a version of the lattice where the crossings are part of the drawing.
//!
//! The unit never changes: it is [`UNIT`] canvas pixels, so a bigger canvas is more room to write
//! in, not bigger shapes. The grid and the counts along its edges are in the artwork's own draw
//! list, so they go with the grid's switch: hidden before sharing, they are in neither the picture
//! nor the SVG.

use std::collections::BTreeMap;

use kit::canvas::{Artwork, Brush, DrawList, Phase, Tool};

/// The plugin's controls, by their place in `craft-extension.json`: whether the grid shows, and
/// whether the small squares where two rectangles cross take colour.
static CONTROLS: kit::Controls<2> = kit::Controls::new([1.0, 0.0]);

kit::controls!(CONTROLS);

const GRID: usize = 0;
const CROSSINGS: usize = 1;

/// The unit: the small square's side on screen, canvas pixels. The big square is three of these and
/// a rectangle is three by one, so a big square is 120 pixels and a rectangle 120 by 40.
const UNIT: f32 = 40.0;
/// The big square's side in units, and the rectangle's thickness.
const SQUARE_UNITS: i32 = 3;
const BAND_UNITS: i32 = 1;

/// The grid's lines: grey, light enough to work over.
const GRID_INK: u32 = 0x40404066;
/// The grid's line width, canvas pixels: eight, a fifteenth of a big square, which is the weight his
/// own lattice carries. The line is what makes the rhythm read - a big square, the narrow rectangle
/// between it and the next, another big square - so it is drawn at one weight everywhere, and it
/// takes the rectangle down to the tightness his pictures have.
const GRID_WIDTH: f32 = 8.0;
const COUNT_INK: u32 = 0x3C3C3CE6;
/// The chip a count sits on, so it reads over ink as well as over paper.
const CHIP_INK: u32 = 0xFFFFFFC7;

/// What an artwork's data starts with, so one that doesn't hold up is not taken.
const MAGIC: &[u8; 4] = b"KUG3";

/// The most shapes an artwork keeps, and the most it draws in one go: a canvas of 16,384 pixels a
/// side at forty-pixel units is 167,000 shapes, and the app takes four million words of draw list.
const MOST_SHAPES: usize = 1_000_000;
const MOST_DRAWN: usize = 200_000;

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

/// The cell's side, canvas pixels: the unit itself.
fn cell_pixels() -> f32 {
    UNIT
}

/// Where shape `index` starts along one axis, in units, and how many units it takes. The shapes take
/// turns: the big square, the rectangle after it, the next big square, and so on.
fn shape_span(index: i32) -> (i32, i32) {
    let period = SQUARE_UNITS + BAND_UNITS;
    let turn = index.div_euclid(2);
    let is_band = index.rem_euclid(2) == 1;
    (turn * period + if is_band { SQUARE_UNITS } else { 0 }, if is_band { BAND_UNITS } else { SQUARE_UNITS })
}

/// The shape the unit `at` falls in, along one axis.
fn shape_at(at: i32) -> i32 {
    let period = SQUARE_UNITS + BAND_UNITS;
    2 * at.div_euclid(period) + i32::from(at.rem_euclid(period) >= SQUARE_UNITS)
}

/// Whether the shape at (`tx`, `ty`) is a small square: a rectangle along both axes at once.
fn is_crossing(tx: i32, ty: i32) -> bool {
    tx.rem_euclid(2) == 1 && ty.rem_euclid(2) == 1
}

/// The units along one axis that a shape's edge falls on: where a big square meets a rectangle, and
/// where a rectangle meets the next big square.
fn shape_edges(along: i32) -> Vec<i32> {
    let mut edges = Vec::new();
    let mut index = 0;
    while index < 100_000 {
        let (start, _) = shape_span(index);
        if start > along {
            break;
        }
        edges.push(start);
        index += 1;
    }
    edges
}

/// How many big squares the lattice has along an axis of `along` units: one to every period.
fn squares(along: i32) -> i32 {
    let period = SQUARE_UNITS + BAND_UNITS;
    if along <= 0 || period <= 0 {
        return 0;
    }
    (along + period - 1) / period
}

pub struct KuficGrid {
    width: u32,
    height: u32,
    /// The shapes filled, by their place in the lattice, each with the colour it was filled with.
    shapes: BTreeMap<(i32, i32), u32>,
    /// The colour the stroke going on fills with, and whether it erases instead.
    ink: u32,
    erasing: bool,
    smudging: bool,
    /// The unit the stroke last touched, so a drag fills the shapes between.
    from: Option<(i32, i32)>,
    /// Whether the stroke going on changed what is drawn.
    changed: bool,
}

impl KuficGrid {
    fn cell(&self) -> f32 {
        cell_pixels()
    }

    /// How many units the canvas is wide, and tall: the last may be cut short by the canvas's edge.
    fn columns(&self) -> i32 {
        let columns = (self.width as f32 / self.cell()).ceil();
        if columns.is_finite() { (columns as i32).max(0) } else { 0 }
    }

    fn rows(&self) -> i32 {
        let rows = (self.height as f32 / self.cell()).ceil();
        if rows.is_finite() { (rows as i32).max(0) } else { 0 }
    }

    /// The unit (`x`, `y`) falls in.
    fn cell_at(&self, x: f32, y: f32) -> (i32, i32) {
        let cell = self.cell();
        if !x.is_finite() || !y.is_finite() || cell <= 0.0 {
            return (0, 0);
        }
        (((x / cell).floor() as i32), ((y / cell).floor() as i32))
    }

    /// The shape the unit (`col`, `row`) falls in.
    fn shape_of(&self, col: i32, row: i32) -> (i32, i32) {
        (shape_at(col), shape_at(row))
    }

    /// Fills (or clears) the shape `at` whole. A small square takes no colour unless the crossings
    /// are turned on, and a shape past the canvas's edge is not one the finger reached.
    fn paint(&mut self, at: (i32, i32)) {
        if self.smudging {
            return;
        }
        let (tx, ty) = at;
        if is_crossing(tx, ty) && !CONTROLS.on(CROSSINGS) {
            return;
        }
        let (start, wide) = shape_span(tx);
        let (top, high) = shape_span(ty);
        if start >= self.columns() || top >= self.rows() || wide <= 0 || high <= 0 {
            return;
        }
        if self.erasing {
            if self.shapes.remove(&at).is_some() {
                self.changed = true;
            }
        } else if self.shapes.insert(at, self.ink) != Some(self.ink) {
            self.changed = true;
        }
    }

    /// The shape `at` in canvas pixels: its left, top, right and bottom.
    fn rect(&self, at: (i32, i32)) -> (f32, f32, f32, f32) {
        let cell = self.cell();
        let (left, wide) = shape_span(at.0);
        let (top, high) = shape_span(at.1);
        (
            left as f32 * cell,
            top as f32 * cell,
            (left + wide) as f32 * cell,
            (top + high) as f32 * cell,
        )
    }

    /// The lattice's lines, drawn where a shape ends and the next begins: one path for the upright
    /// ones and one for the across ones, so a big square and the rectangle between it and the next
    /// read as two shapes rather than as one even grid.
    fn grid(&self, list: &mut DrawList, cell: f32) {
        let (width, height) = (self.width as f32, self.height as f32);
        list.path(0, GRID_INK, GRID_WIDTH, false);
        for edge in shape_edges(self.columns()) {
            let x = edge as f32 * cell;
            if x > width {
                break;
            }
            list.move_to(x, 0.0).line_to(x, height);
        }
        list.path(0, GRID_INK, GRID_WIDTH, false);
        for edge in shape_edges(self.rows()) {
            let y = edge as f32 * cell;
            if y > height {
                break;
            }
            list.move_to(0.0, y).line_to(width, y);
        }
    }

    /// How many big squares the canvas holds across and down, along its top edge and its left one,
    /// each on a chip of its own so a stroke under it does not swallow it.
    fn counts(&self, list: &mut DrawList, cell: f32) {
        let across = digits(squares(self.columns()));
        let down = digits(squares(self.rows()));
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

/// `from` to `to`, every unit the line between them covers: each step one unit across, down or
/// both, so a fast drag leaves no shape out.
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
            // a row's lit units, side by side, as one bar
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
            shapes: BTreeMap::new(),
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
                self.paint(self.shape_of(at.0, at.1));
                self.changed
            }
            Phase::Moved => {
                let Some(from) = self.from else { return false };
                let to = self.cell_at(x, y);
                if to != from {
                    for cell in between(from, to) {
                        self.paint(self.shape_of(cell.0, cell.1));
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
        // under the shapes, not over them: the grid is the guide, and two filled shapes side by side
        // are one stroke in Kufic, so nothing may draw a line through the work
        if grid {
            self.grid(list, cell);
        }
        let mut drawn = 0;
        for (&at, &ink) in self.shapes.iter() {
            let (x0, y0, x1, y1) = self.rect(at);
            if x0 >= width || y0 >= height || x1 <= 0.0 || y1 <= 0.0 {
                continue;
            }
            if drawn >= MOST_DRAWN {
                break;
            }
            boxed(list, ink, x0, y0, x1.min(width), y1.min(height));
            drawn += 1;
        }
        // the counts stay on top: a chip a stroke has covered says nothing
        if grid {
            self.counts(list, cell);
        }
    }

    fn save(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(8 + self.shapes.len() * 12);
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&(self.shapes.len() as u32).to_le_bytes());
        for (&(tx, ty), &ink) in self.shapes.iter() {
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
        if count > MOST_SHAPES || data.len() != 8 + count * 12 {
            return None;
        }
        let mut grid = KuficGrid {
            width,
            height,
            shapes: BTreeMap::new(),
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
            // a shape the canvas no longer has is kept: the canvas may come back to it
            if tx < 0 || ty < 0 || tx > 1_000_000 || ty > 1_000_000 {
                continue;
            }
            grid.shapes.insert((tx, ty), ink);
        }
        Some(grid)
    }
}

kit::canvas!(KuficGrid);
