//! الكوفي: square Kufic in the three shapes of its lattice.
//!
//! The canvas is a lattice of shapes, and the shape is the unit: a big square ؏ units on its side, a
//! rectangle ؏ units long and one unit thick between two neighbours in each direction, and a small
//! square one unit across where two rectangles cross. ؏ is the `width` setting, the small squares a
//! big square counts: three unless the writer says otherwise, so the lattice is 3:1 to begin with,
//! and at one every shape is a single unit and the whole even grid takes colour. A touch fills the
//! whole shape under it and a drag fills every shape the finger's path crosses, in order.
//!
//! The small squares are not coloured by default: they are the crossing of two gaps, so a touch on
//! one does nothing and a drag passes over it. `crossings` turns them into shapes that take colour
//! too, off by default, for a version of the lattice where the crossings are part of the drawing.
//!
//! The lattice and the counts are drawn as guides: they show on the screen and the app leaves them
//! out of a picture or an SVG the artwork is exported to, so a file he shares is his work alone.
//!
//! The module never changes: it is [`MODULE`] canvas pixels, so the block keeps its size on screen
//! and a bigger canvas is more room to write in, not bigger shapes. The grid and the counts along
//! its edges are in the artwork's own draw list, so they go with the grid's switch: hidden before
//! sharing, they are in neither the picture nor the SVG.
//!
//! The lines' colour is the `ink` setting: grey, black, white or one of five colours that stand
//! apart from the work, kept with each artwork. The counts are the `counts` switch's: on until he
//! turns them off, which hides them from the screen alone, as they never reach a file.

use std::collections::BTreeMap;

use kit::canvas::{Artwork, Brush, DrawList, Phase, Tool};

/// The plugin's controls, by their place in `craft-extension.json`: whether the grid shows, whether
/// the small squares where two rectangles cross take colour, and how many small squares a big square
/// counts.
static CONTROLS: kit::Controls<5> = kit::Controls::new([1.0, 0.0, 3.0, 0.0, 1.0]);

kit::controls!(CONTROLS);

const GRID: usize = 0;
const CROSSINGS: usize = 1;
const WIDTH: usize = 2;
const INK: usize = 3;
const COUNTS: usize = 4;

/// One module, a big square and the band after it, in canvas pixels at every setting: the block keeps
/// its size on screen, so changing the setting changes how thick the band is, not how big the square
/// is. A module is [`WIDTH`] + 1 units, so at three the unit is forty pixels and a big square a
/// hundred and twenty, as it was before the setting existed.
const MODULE: f32 = 160.0;
/// The setting's range: one, where every shape is a single unit and the lattice is an even 1:1 grid,
/// to nine, where the band is a ninth of the square.
const LEAST_UNITS: i32 = 1;
const MOST_UNITS: i32 = 9;

/// How many small squares a big square counts: the `width` setting, kept whole and in range.
fn units() -> i32 {
    let told = CONTROLS.get(WIDTH);
    if !told.is_finite() {
        return 3;
    }
    (told.round() as i32).clamp(LEAST_UNITS, MOST_UNITS)
}

/// The grid's lines: grey, light enough to work over.
const GRID_INK: u32 = 0x40404066;
/// The colours the grid's lines can be, in the order the `ink` setting names them: the grey he
/// works in now first, then a dark and a light for paper and for ink, and five that stand apart
/// from both. Each is a little see-through, so the lines read as a guide over the work.
const INKS: [u32; 8] = [
    0x40404066, // grey, as it was
    0x000000B3, // black
    0xFFFFFFB3, // white
    0xC62828B3, // red
    0x1565C0B3, // blue
    0x2E7D32B3, // green
    0xB8860BB3, // gold
    0x00838FB3, // teal
];

/// The grid's colour: the `ink` setting, kept whole and in range, grey until he picks another.
fn grid_ink() -> u32 {
    let told = CONTROLS.get(INK);
    if !told.is_finite() {
        return GRID_INK;
    }
    INKS[(told.round() as i32).clamp(0, INKS.len() as i32 - 1) as usize]
}
/// The grid's line as a share of a big square: a twelfth, the weight his own lattice carries. The
/// line is what makes the rhythm read - a big square, the narrow rectangle between it and the next,
/// another big square - so it is one weight everywhere, and thick enough to stay one unbroken run
/// when the canvas is shown smaller than its pixels.
const GRID_SHARE: f32 = 1.0 / 12.0;
/// The most of a band the line may take: a little under a third. Without it the line would swallow
/// the band at the tight settings, where the band is a ninth of the square.
const GRID_IN_BAND: f32 = 1.0 / 3.2;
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

/// The cell's side, canvas pixels: a module shared out among its units.
fn cell_pixels() -> f32 {
    MODULE / (units() + 1) as f32
}

/// Where shape `index` starts along one axis, in units, and how many units it takes. The shapes take
/// turns: the big square, the rectangle after it, the next big square, and so on.
fn shape_span(index: i32, units: i32) -> (i32, i32) {
    let period = units + 1;
    let turn = index.div_euclid(2);
    let is_band = index.rem_euclid(2) == 1;
    (turn * period + if is_band { units } else { 0 }, if is_band { 1 } else { units })
}

/// The shape the unit `at` falls in, along one axis.
fn shape_at(at: i32, units: i32) -> i32 {
    let period = units + 1;
    2 * at.div_euclid(period) + i32::from(at.rem_euclid(period) >= units)
}

/// Whether the shape at (`tx`, `ty`) is a small square: a rectangle along both axes at once.
fn is_crossing(tx: i32, ty: i32, units: i32) -> bool {
    // at one every shape is a single unit, so there is no crossing to leave open
    units > 1 && tx.rem_euclid(2) == 1 && ty.rem_euclid(2) == 1
}

/// The units along one axis that a shape's edge falls on: where a big square meets a rectangle, and
/// where a rectangle meets the next big square.
fn shape_edges(along: i32, units: i32) -> Vec<i32> {
    let mut edges = Vec::new();
    let mut index = 0;
    while index < 100_000 {
        let (start, _) = shape_span(index, units);
        if start > along {
            break;
        }
        edges.push(start);
        index += 1;
    }
    edges
}

/// How many big squares the lattice has along an axis of `along` units: one to every period.
fn squares(along: i32, units: i32) -> i32 {
    let period = units + 1;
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
        let units = units();
        (shape_at(col, units), shape_at(row, units))
    }

    /// Fills (or clears) the shape `at` whole. A small square takes no colour unless the crossings
    /// are turned on, and a shape past the canvas's edge is not one the finger reached.
    fn paint(&mut self, at: (i32, i32)) {
        if self.smudging {
            return;
        }
        let (tx, ty) = at;
        let units = units();
        if is_crossing(tx, ty, units) && !CONTROLS.on(CROSSINGS) {
            return;
        }
        let (start, wide) = shape_span(tx, units);
        let (top, high) = shape_span(ty, units);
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
        let units = units();
        let (left, wide) = shape_span(at.0, units);
        let (top, high) = shape_span(at.1, units);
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
        let units = units();
        let line = self.grid_width(cell).max(1.0);
        let ink = grid_ink();
        // bars, not strokes: whole canvas pixels, so a line is one solid run at any zoom rather than
        // a stroke whose ends and joins leave it looking dashed when the canvas is shown small
        list.guide(ink, 0, 0.0);
        for edge in shape_edges(self.columns(), units) {
            let x = edge as f32 * cell;
            if x > width {
                break;
            }
            let (x0, x1) = bar(x, line, width);
            list.move_to(x0, 0.0).line_to(x1, 0.0).line_to(x1, height).line_to(x0, height).close();
        }
        list.guide(ink, 0, 0.0);
        for edge in shape_edges(self.rows(), units) {
            let y = edge as f32 * cell;
            if y > height {
                break;
            }
            let (y0, y1) = bar(y, line, height);
            list.move_to(0.0, y0).line_to(width, y0).line_to(width, y1).line_to(0.0, y1).close();
        }
    }

    /// The grid's line width, canvas pixels: a fifteenth of a big square, but never more than a
    /// little under a third of the band it runs beside, so it stays a line at every setting.
    fn grid_width(&self, cell: f32) -> f32 {
        let block = cell * units() as f32;
        (block * GRID_SHARE).min(cell * GRID_IN_BAND).max(0.5)
    }

    /// How many big squares the canvas holds across and down, along its top edge and its left one,
    /// each on a chip of its own so a stroke under it does not swallow it.
    fn counts(&self, list: &mut DrawList) {
        let units = units();
        let across = digits(squares(self.columns(), units));
        let down = digits(squares(self.rows(), units));
        // a digit's unit is a twentieth of a module, the same at every setting: counted off the cell
        // they would shrink to nothing at nine, where the cell is a ninth of a square
        let unit = (MODULE / 20.0).max(1.0);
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
    guide_boxed(list, CHIP_INK, x0, y0, x1, y1);
}

/// The bar a line of `width` centred on `at` takes, in whole canvas pixels and at least one of them,
/// inside `least`..`most`: the lattice is drawn in pixels the canvas really has, so it never thins to
/// a smudge when the canvas is shown smaller than it is.
fn bar(at: f32, width: f32, most: f32) -> (f32, f32) {
    let half = (width / 2.0).max(0.5);
    let start = (at - half).round().max(0.0).min(most);
    let end = (at + half).round().max(start + 1.0).min(most);
    (start, end)
}

/// A box from (`x0`, `y0`) to (`x1`, `y1`) filled with `ink`, marked as a guide: the counts along the
/// edges are for the screen, and are in neither the picture nor the SVG the artwork is exported to.
fn guide_boxed(list: &mut DrawList, ink: u32, x0: f32, y0: f32, x1: f32, y1: f32) {
    list.guide(ink, 0, 0.0).move_to(x0, y0).line_to(x1, y0).line_to(x1, y1).line_to(x0, y1).close();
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
                guide_boxed(list, COUNT_INK, x0, y0, x1, y1);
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
        // the counts stay on top: a chip a stroke has covered says nothing, and they are the
        // reader's to hide when they crowd the work
        if grid && CONTROLS.on(COUNTS) {
            self.counts(list);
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
