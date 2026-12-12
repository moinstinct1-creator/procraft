//! الكوفي: square Kufic on a lattice of whole cells.
//!
//! A cell is what the writer counts in: a big square ؏ small squares on its side and the band of one
//! after it, so a cell is ؏+1 small squares each way and the shapes take turns, big square, band,
//! big square, and so on, with a small square where two bands cross. ؏ is the `width` setting, three
//! unless the writer says otherwise; at one every shape is a single small square and the lattice is
//! an even grid.
//!
//! The canvas owns the lattice, never the other way round. The lattice's corner is the canvas's top
//! left corner, a cell is [`MODULE`] canvas pixels at every setting and on every canvas, and the
//! cells are the whole ones the canvas has room for, counted down from that corner. What is left
//! over when the canvas is not a whole number of cells is left empty: no line, no cell, and a touch
//! there fills nothing. The app is told the cell's size and the counts
//! (`procraft_canvas_lattice`), and it may make the canvas whole cells when the writer asks it to,
//! but the plugin never changes the canvas itself.
//!
//! What the writer fills is the plugin's own and all it saves: a touch fills the shape under it
//! whole, and a drag fills every shape its path crosses, in order. The lattice's lines and the
//! counts along its edges are guides: they show on the screen and are in neither the picture nor the
//! SVG the artwork is exported to, so a file he shares is his work alone.

use std::collections::BTreeMap;

use kit::canvas::{Artwork, Brush, DrawList, Phase, Tool};

/// The plugin's controls, by their place in `craft-extension.json`: whether the grid shows, whether
/// the small squares where two bands cross take colour, how many small squares a big square counts,
/// the lines' colour, and whether the counts show along the edges.
static CONTROLS: kit::Controls<5> = kit::Controls::new([1.0, 0.0, 3.0, 0.0, 1.0]);

kit::controls!(CONTROLS);

const GRID: usize = 0;
const CROSSINGS: usize = 1;
const WIDTH: usize = 2;
const INK: usize = 3;
const COUNTS: usize = 4;

/// One cell of the lattice, canvas pixels: the period of its shapes. It never changes, so a canvas
/// that holds more cells is a bigger canvas and never bigger squares.
const MODULE: f32 = 160.0;
/// The setting's range: one, where every shape is a single small square, to nine.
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

/// The colours the grid's lines can be, in the order the `ink` setting names them: the grey he works
/// in now first, then a dark and a light for paper and for ink, and five that stand apart from both.
/// Each is a little see-through, so the lines read as a guide over the work.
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
        return INKS[0];
    }
    INKS[(told.round() as i32).clamp(0, INKS.len() as i32 - 1) as usize]
}

const COUNT_INK: u32 = 0x3C3C3CE6;
/// The chip a count sits on, so it reads over ink as well as over paper.
const CHIP_INK: u32 = 0xFFFFFFC7;

/// What an artwork's data starts with, so one that doesn't hold up is not taken. The version before
/// this one wrote `KUG3` and `KUG4`, whose cells could sit anywhere on the canvas and whose counts
/// came with them: a different shape of artwork, refused whole rather than guessed at, so a drawing
/// of that version opens as the pixels it last drew and nothing is written over it.
const MAGIC: &[u8; 4] = b"KUF7";

/// The most shapes an artwork keeps, and the most it draws in one go: a canvas of 16,384 pixels a
/// side at forty-pixel small squares is 167,000 shapes, and the app takes four million words of
/// draw list.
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

/// Where shape `index` starts along one axis, in small squares, and how many of them it takes. The
/// shapes take turns: the big square, the band after it, the next big square, and so on.
fn shape_span(index: i32, units: i32) -> (i32, i32) {
    let period = units + 1;
    let turn = index.div_euclid(2);
    let is_band = index.rem_euclid(2) == 1;
    (turn * period + if is_band { units } else { 0 }, if is_band { 1 } else { units })
}

/// The shape the small square `at` falls in, along one axis.
fn shape_at(at: i32, units: i32) -> i32 {
    let period = units + 1;
    2 * at.div_euclid(period) + i32::from(at.rem_euclid(period) >= units)
}

/// Whether the shape at (`tx`, `ty`) is a small square: a band along both axes at once.
fn is_crossing(tx: i32, ty: i32, units: i32) -> bool {
    // at one every shape is a single small square, so there is no crossing to leave open
    units > 1 && tx.rem_euclid(2) == 1 && ty.rem_euclid(2) == 1
}

/// The shapes a drawing is made of, and the lattice it is drawn on.
pub struct KufiGrid {
    width: u32,
    height: u32,
    /// A cell's size, canvas pixels: the same at every setting, and the same after the canvas is
    /// cropped or resized. Kept with the artwork so one drawn at another size comes back as it was.
    module: f32,
    /// The shapes filled, by their place in the lattice, each with the colour it was filled with.
    shapes: BTreeMap<(i32, i32), u32>,
    /// The colour the stroke going on fills with, and whether it erases instead.
    ink: u32,
    erasing: bool,
    smudging: bool,
    /// The small square the stroke last touched, so a drag fills the shapes between.
    from: Option<(i32, i32)>,
    /// Whether the stroke going on changed what is drawn.
    changed: bool,
}

impl KufiGrid {
    /// One small square, canvas pixels.
    fn unit_px(&self) -> f32 {
        self.module / (units() + 1) as f32
    }

    /// How many whole cells the canvas holds across, and down: counted from its top left corner,
    /// which is where the lattice starts, and never part of a cell.
    fn cells_across(&self) -> i32 {
        if !(self.module > 0.0) {
            return 0;
        }
        let cells = (self.width as f32 / self.module).floor();
        if cells.is_finite() { (cells as i32).max(0) } else { 0 }
    }

    fn cells_down(&self) -> i32 {
        if !(self.module > 0.0) {
            return 0;
        }
        let cells = (self.height as f32 / self.module).floor();
        if cells.is_finite() { (cells as i32).max(0) } else { 0 }
    }

    /// The canvas the lattice covers: whole cells from its corner. What the canvas has over is left
    /// empty.
    fn reach(&self) -> (f32, f32) {
        (self.cells_across() as f32 * self.module, self.cells_down() as f32 * self.module)
    }

    /// What the app is told of the lattice, packed: the cell's size in canvas pixels, then the cells
    /// down, then across, `module << 16 | down << 8 | across`. It is read from the canvas each time,
    /// so it is the same before a save and after an open.
    fn lattice(&self) -> i32 {
        let module = self.module.round().clamp(0.0, 65_535.0) as i32;
        let across = self.cells_across().clamp(0, 255);
        let down = self.cells_down().clamp(0, 255);
        (module << 16) | (down << 8) | across
    }

    /// The small square (`x`, `y`) falls in.
    fn square_at(&self, x: f32, y: f32) -> (i32, i32) {
        let unit = self.unit_px();
        if !x.is_finite() || !y.is_finite() || !(unit > 0.0) {
            return (0, 0);
        }
        ((x / unit).floor() as i32, (y / unit).floor() as i32)
    }

    /// The shape the small square (`col`, `row`) falls in.
    fn shape_of(&self, col: i32, row: i32) -> (i32, i32) {
        let units = units();
        (shape_at(col, units), shape_at(row, units))
    }

    /// The shape `at` in canvas pixels: its left, top, right and bottom.
    fn rect(&self, at: (i32, i32)) -> (f32, f32, f32, f32) {
        let unit = self.unit_px();
        let units = units();
        let (left, wide) = shape_span(at.0, units);
        let (top, high) = shape_span(at.1, units);
        (
            left as f32 * unit,
            top as f32 * unit,
            (left + wide) as f32 * unit,
            (top + high) as f32 * unit,
        )
    }

    /// Whether the shape `at` is one the lattice holds whole: a shape the canvas has only part of,
    /// in the strip it was not counted in, is not one the finger reached.
    fn inside(&self, at: (i32, i32)) -> bool {
        let (ex, ey) = self.reach();
        let (x0, y0, x1, y1) = self.rect(at);
        x0 >= -0.001 && y0 >= -0.001 && x1 <= ex + 0.001 && y1 <= ey + 0.001
    }

    /// Fills (or clears) the shape `at` whole. A small square takes no colour unless the crossings
    /// are turned on.
    fn paint(&mut self, at: (i32, i32)) {
        if self.smudging {
            return;
        }
        let units = units();
        if is_crossing(at.0, at.1, units) && !CONTROLS.on(CROSSINGS) {
            return;
        }
        if !self.inside(at) {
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

    /// The lattice's lines, drawn where a shape ends and the next begins, with a heavier one where a
    /// cell ends: the cells the counts are of can be counted on the canvas itself.
    fn grid(&self, list: &mut DrawList) {
        let (across, down) = (self.cells_across(), self.cells_down());
        if across <= 0 || down <= 0 {
            return;
        }
        let unit = self.unit_px();
        let units = units();
        let (ex, ey) = self.reach();
        let ink = grid_ink();
        let cell_line = (self.module / 16.0).max(1.0);
        let shape_line = (self.module / 64.0).max(1.0);
        // bars, not strokes: whole canvas pixels, so a line is one solid run at any zoom rather than
        // a stroke whose ends and joins leave it looking dashed when the canvas is shown small
        for i in 0..=(across * (units + 1)) {
            let line = if i % (units + 1) == 0 { cell_line } else { shape_line };
            let (x0, x1) = bar(i as f32 * unit, line, ex);
            list.guide(ink, 0, 0.0).move_to(x0, 0.0).line_to(x1, 0.0).line_to(x1, ey).line_to(x0, ey).close();
        }
        for j in 0..=(down * (units + 1)) {
            let line = if j % (units + 1) == 0 { cell_line } else { shape_line };
            let (y0, y1) = bar(j as f32 * unit, line, ey);
            list.guide(ink, 0, 0.0).move_to(0.0, y0).line_to(ex, y0).line_to(ex, y1).line_to(0.0, y1).close();
        }
    }

    /// The cells the canvas holds, along its top edge and its left one, each on a chip of its own so
    /// a stroke under it does not swallow it.
    fn counts(&self, list: &mut DrawList) {
        let across = digits(self.cells_across());
        let down = digits(self.cells_down());
        // a digit's unit is a twentieth of a cell, the same at every setting: counted off a small
        // square they would shrink to nothing at nine
        let unit = (self.module / 20.0).max(1.0);
        let wide = across.len() as f32 * 4.0 * unit - unit;
        let high = 5.0 * unit;
        let pad = (unit * 0.5).max(1.0);
        let (ex, _) = self.reach();
        let x = ((ex - wide) / 2.0).max(pad);
        chip(list, x - pad, pad, x + wide + pad, high + pad);
        number(list, &across, x, pad, unit);
        let y = ((self.height as f32 - high) / 2.0).max(pad);
        chip(list, pad, y - pad, wide + pad, y + high + pad);
        number(list, &down, pad, y, unit);
    }
}

/// `from` to `to`, every small square the line between them covers: each step one across, down or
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

/// A box from (`x0`, `y0`) to (`x1`, `y1`) filled with `ink`, marked as a guide: the counts along the
/// edges are for the screen, and are in neither the picture nor the SVG the artwork is exported to.
fn guide_boxed(list: &mut DrawList, ink: u32, x0: f32, y0: f32, x1: f32, y1: f32) {
    list.guide(ink, 0, 0.0).move_to(x0, y0).line_to(x1, y0).line_to(x1, y1).line_to(x0, y1).close();
}

/// A box from (`x0`, `y0`) to (`x1`, `y1`) behind a count.
fn chip(list: &mut DrawList, x0: f32, y0: f32, x1: f32, y1: f32) {
    guide_boxed(list, CHIP_INK, x0, y0, x1, y1);
}

/// The bar a line of `width` centred on `at` takes, in whole canvas pixels and at least one of them,
/// inside `0`..`most`: the lattice is drawn in pixels the canvas really has, so it never thins to a
/// smudge when the canvas is shown smaller than it is.
fn bar(at: f32, width: f32, most: f32) -> (f32, f32) {
    let half = (width / 2.0).max(0.5);
    let start = (at - half).round().max(0.0).min(most);
    let end = (at + half).round().max(start + 1.0).min(most);
    (start, end)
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

impl Artwork for KufiGrid {
    fn new(width: u32, height: u32) -> Self {
        KufiGrid {
            width,
            height,
            module: MODULE,
            shapes: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            from: None,
            changed: false,
        }
    }

    /// The canvas changed shape under the drawing: a crop moved its corner, a resize changed how
    /// much of it there is, a quarter turn swapped its sides.
    ///
    /// The lattice is the canvas's own, so what is drawn is the canvas as it is now. A crop or a
    /// resize moves each shape to the cell the map puts its ink in, which is the cell it was in when
    /// the canvas moved by whole cells, and the nearest one otherwise. A quarter turn turns the
    /// cells themselves, each keeping the shape it had: the lattice's big square is at its cell's
    /// start and its band at its end, so a turn that moved the ink by the pixels would put a big
    /// square where a band goes. Turning the cells keeps every shape the shape it was and loses
    /// none, which is what turning a drawing of them means.
    fn reshape(&mut self, _from: (u32, u32), to: (u32, u32), to_old: [f32; 6]) -> bool {
        let [a, b, c, d, e, f] = to_old;
        if ![a, b, c, d, e, f].iter().all(|v| v.is_finite()) {
            return false;
        }
        let det = a * d - b * c;
        if det.abs() < 1e-9 {
            return false;
        }
        let unit = self.unit_px();
        if !(unit > 0.0) || !(self.module > 0.0) {
            return false;
        }
        let units = units();
        // the map the app used, the other way: a pixel of the canvas now, to the one it came from
        let back = |x: f32, y: f32| {
            let (x, y) = (x - e, y - f);
            ((d * x - c * y) / det, (a * y - b * x) / det)
        };
        // a quarter turn, and no other map, is the cells' to turn
        let turned = a.abs() < 1e-6 && d.abs() < 1e-6 && (b.abs() - 1.0).abs() < 1e-6 && (c.abs() - 1.0).abs() < 1e-6;
        let mut moved: BTreeMap<(i32, i32), u32> = BTreeMap::new();
        for (&at, &ink) in &self.shapes {
            if turned {
                // the cell it was in, by its middle, and the shape it had inside it: the cell turns
                // and the shape stays the shape it was
                let (cell_x, cell_y) = (at.0.div_euclid(2), at.1.div_euclid(2));
                let (middle_x, middle_y) =
                    ((cell_x as f32 + 0.5) * self.module, (cell_y as f32 + 0.5) * self.module);
                let (nx, ny) = back(middle_x, middle_y);
                let (at_x, at_y) = ((nx / self.module).floor() as i32, (ny / self.module).floor() as i32);
                moved.insert((2 * at_x + at.0.rem_euclid(2), 2 * at_y + at.1.rem_euclid(2)), ink);
            } else {
                let (x0, y0, x1, y1) = self.rect(at);
                let (nx0, ny0) = back(x0, y0);
                let (nx1, ny1) = back(x1, y1);
                let at_x = (nx0.min(nx1) / unit).round() as i32;
                let at_y = (ny0.min(ny1) / unit).round() as i32;
                moved.insert((shape_at(at_x, units), shape_at(at_y, units)), ink);
            }
        }
        // a shape the canvas no longer holds is kept, for a canvas that grows back to it; one off
        // the lattice's corner is not one the lattice can ever hold again
        moved.retain(|&(tx, ty), _| tx >= 0 && ty >= 0);
        self.shapes = moved;
        self.width = to.0;
        self.height = to.1;
        true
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
                let at = self.square_at(x, y);
                self.from = Some(at);
                self.paint(self.shape_of(at.0, at.1));
                self.changed
            }
            Phase::Moved => {
                let Some(from) = self.from else { return false };
                let to = self.square_at(x, y);
                if to != from {
                    for square in between(from, to) {
                        self.paint(self.shape_of(square.0, square.1));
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
        let (ex, ey) = self.reach();
        if !(ex > 0.0) || !(ey > 0.0) {
            return;
        }
        // under the shapes, not over them: the grid is the guide, and two filled shapes side by side
        // are one stroke in Kufic, so nothing may draw a line through the work
        let grid = CONTROLS.on(GRID);
        if grid {
            self.grid(list);
        }
        let mut drawn = 0;
        for (&at, &ink) in self.shapes.iter() {
            if !self.inside(at) {
                continue;
            }
            if drawn >= MOST_DRAWN {
                break;
            }
            let (x0, y0, x1, y1) = self.rect(at);
            boxed(list, ink, x0, y0, x1, y1);
            drawn += 1;
        }
        // the counts stay on top: a chip a stroke has covered says nothing, and they are the
        // reader's to hide when they crowd the work
        if grid && CONTROLS.on(COUNTS) {
            self.counts(list);
        }
    }

    /// All the artwork is: the cells' size it was drawn at, and the shapes filled. The counts are not
    /// here: they are read from the canvas the artwork is on, which is kept with it, so the two can
    /// never disagree.
    fn save(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(12 + self.shapes.len() * 12);
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&self.module.to_le_bytes());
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
        let module = f32::from_le_bytes(data.get(4..8)?.try_into().ok()?);
        if !(module.is_finite() && module > 0.0) {
            return None;
        }
        let count = u32::from_le_bytes(data.get(8..12)?.try_into().ok()?) as usize;
        if count > MOST_SHAPES || data.len() != 12 + count * 12 {
            return None;
        }
        let mut grid = KufiGrid {
            width,
            height,
            module,
            shapes: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            from: None,
            changed: false,
        };
        for i in 0..count {
            let at = 12 + i * 12;
            let tx = i32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?);
            let ty = i32::from_le_bytes(data.get(at + 4..at + 8)?.try_into().ok()?);
            let ink = u32::from_le_bytes(data.get(at + 8..at + 12)?.try_into().ok()?);
            // a shape the canvas no longer holds is kept: the canvas may come back to it
            if tx < -1_000_000 || ty < -1_000_000 || tx > 1_000_000 || ty > 1_000_000 {
                continue;
            }
            grid.shapes.insert((tx, ty), ink);
        }
        Some(grid)
    }
}

kit::canvas!(KufiGrid);

/// What the lattice is, for the app to count and size by: a cell's size in canvas pixels, and the
/// cells the canvas holds down and across, packed as `module << 16 | down << 8 | across`. The cell
/// never changes with them, so a canvas that holds more cells is a bigger canvas, not bigger cells.
#[unsafe(no_mangle)]
pub extern "C" fn procraft_canvas_lattice() -> i32 {
    let held = HELD.artwork.lock().unwrap_or_else(|e| e.into_inner());
    held.as_ref().map_or(0, |(grid, _, _)| grid.lattice())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `to_old` applied to a point: the canvas pixel a new one came from.
    fn to_old(m: [f32; 6], x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, e, f] = m;
        (a * x + c * y + e, b * x + d * y + f)
    }

    /// Whether a box drawn now is the box the ink had before, carried back through the map.
    fn carries(m: [f32; 6], drawn: (f32, f32, f32, f32), old: (f32, f32, f32, f32)) -> bool {
        let (x0, y0) = to_old(m, drawn.0, drawn.1);
        let (x1, y1) = to_old(m, drawn.2, drawn.3);
        let (left, right) = (x0.min(x1), x0.max(x1));
        let (above, below) = (y0.min(y1), y0.max(y1));
        (left - old.0).abs() < 0.51
            && (above - old.1).abs() < 0.51
            && (right - old.2).abs() < 0.51
            && (below - old.3).abs() < 0.51
    }

    /// A drawing made by touching the lattice: two shapes filled where the finger went.
    fn drawn(width: u32, height: u32) -> KufiGrid {
        let mut grid = KufiGrid::new(width, height);
        let unit = grid.unit_px();
        for (x, y) in [(unit * 0.5, unit * 0.5), (unit * 6.5, unit * 0.5)] {
            grid.touch(Phase::Down, x, y, 1.0);
            grid.touch(Phase::Up, x, y, 1.0);
        }
        grid
    }

    /// Everything the artwork is, as a comparison: its shapes, where each one's ink sits, and the
    /// lattice it is drawn on.
    fn state(grid: &KufiGrid) -> (u32, u32, f32, i32, i32, Vec<((i32, i32), (f32, f32, f32, f32))>) {
        let shapes: Vec<_> = grid.shapes.keys().map(|&at| (at, grid.rect(at))).collect();
        (grid.width, grid.height, grid.module, grid.cells_across(), grid.cells_down(), shapes)
    }

    /// The lines the grid draws, by the axis they run along, and how many of them are cell
    /// boundaries: the heavier ones, which is what the counts are of.
    fn lines(grid: &KufiGrid) -> (usize, usize, usize, usize) {
        let (across, down) = (grid.cells_across(), grid.cells_down());
        let units = units() as usize;
        (
            across as usize * (units + 1) + 1,
            down as usize * (units + 1) + 1,
            across as usize + 1,
            down as usize + 1,
        )
    }

    #[test]
    fn the_lattice_is_the_canvas_s_own() {
        // eight cells of 160 each way: a canvas of eight modules, and the app told so
        let grid = KufiGrid::new(1280, 1280);
        assert_eq!(grid.module, MODULE, "a cell is the module");
        assert_eq!((grid.cells_across(), grid.cells_down()), (8, 8));
        assert_eq!(grid.lattice(), (160 << 16) | (8 << 8) | 8);
        assert_eq!(grid.reach(), (1280.0, 1280.0), "the lattice covers the canvas exactly");

        // the same canvas with one more cell's room: nine across, eight down, the cell unchanged
        let wider = KufiGrid::new(1440, 1280);
        assert_eq!((wider.cells_across(), wider.cells_down()), (9, 8));
        assert_eq!(wider.lattice(), (160 << 16) | (8 << 8) | 9);
    }

    #[test]
    fn what_the_canvas_has_over_a_whole_cell_is_left_empty() {
        // a canvas half a cell over four: four whole cells across, 80 pixels left over
        let grid = KufiGrid::new(720, 640);
        assert_eq!((grid.cells_across(), grid.cells_down()), (4, 4));
        assert_eq!(grid.reach(), (640.0, 640.0), "the lattice stops at the last whole cell");
        // a touch in the strip is no shape's: nothing is filled
        let mut over = KufiGrid::new(720, 640);
        assert!(!over.touch(Phase::Down, 700.0, 80.0, 1.0), "the strip took a touch");
        assert!(over.shapes.is_empty());
        // and one inside the last whole cell is
        assert!(over.touch(Phase::Down, 620.0, 80.0, 1.0), "the last cell took no touch");
        assert_eq!(over.shapes.len(), 1);
        // nothing is drawn in the strip either: every shape drawn is inside the reach
        let mut list = DrawList::default();
        over.draw(&mut list);
        for (&at, _) in over.shapes.iter() {
            assert!(over.inside(at));
        }
    }

    #[test]
    fn a_touch_fills_the_shape_under_it_and_a_small_square_only_when_asked() {
        let mut grid = KufiGrid::new(1280, 1280);
        let unit = grid.unit_px();
        // the big square of the first cell: three by three small squares, from the corner
        assert!(grid.touch(Phase::Down, unit * 0.5, unit * 0.5, 1.0));
        let big = grid.shapes.keys().copied().collect::<Vec<_>>();
        assert_eq!(big, vec![(0, 0)]);
        assert_eq!(grid.rect((0, 0)), (0.0, 0.0, unit * 3.0, unit * 3.0));
        // the band after it, one small square wide
        assert!(grid.touch(Phase::Down, unit * 3.5, unit * 0.5, 1.0));
        assert_eq!(grid.shapes.len(), 2);
        assert_eq!(grid.rect((1, 0)), (unit * 3.0, 0.0, unit * 4.0, unit * 3.0));
        // the crossing: a small square along both axes, left open until he asks for it
        assert!(!grid.touch(Phase::Down, unit * 3.5, unit * 3.5, 1.0), "the crossing took colour");
        assert_eq!(grid.shapes.len(), 2);
        CONTROLS.told(CROSSINGS as i32, 1.0);
        assert!(grid.touch(Phase::Down, unit * 3.5, unit * 3.5, 1.0));
        assert_eq!(grid.shapes.len(), 3);
        CONTROLS.told(CROSSINGS as i32, 0.0);
    }

    #[test]
    fn a_drawing_comes_back_exactly_as_it_was_saved() {
        let grid = drawn(1280, 1280);
        let before = state(&grid);
        assert_eq!(before.5.len(), 2, "nothing was drawn: {before:?}");
        let data = grid.save();
        let back = KufiGrid::load(1280, 1280, &data).expect("what it saved loads");
        assert_eq!(state(&back), before, "the artwork came back as it was");
        assert_eq!(back.save(), data, "and saves to the same bytes");
    }

    #[test]
    fn a_cell_added_at_the_side_keeps_every_shape_through_a_save_and_an_open() {
        // drawn on four cells each way, then a cell added at the right and the bottom: the canvas
        // the app makes when the writer asks for five by five
        let mut grid = drawn(640, 640);
        let before = state(&grid);
        assert!(grid.reshape((640, 640), (800, 800), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        let after = state(&grid);
        assert_eq!((after.3, after.4), (5, 5), "five cells each way");
        assert_eq!(after.5, before.5, "every shape is where it was, in the same cell");
        assert_eq!(after.2, before.2, "and a cell is the size it was");
        // saved and opened again: the same artwork, byte for byte
        let data = grid.save();
        let back = KufiGrid::load(800, 800, &data).expect("what it saved loads");
        assert_eq!(state(&back), after, "every shape came back where it was");
        assert_eq!(back.save(), data);
    }

    #[test]
    fn a_cell_taken_away_keeps_the_shapes_it_has_for_when_it_comes_back() {
        let mut grid = drawn(800, 800);
        let before = state(&grid);
        // two cells narrower: the shapes past the edge are kept in the artwork, though not drawn
        assert!(grid.reshape((800, 800), (480, 800), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        assert_eq!((grid.cells_across(), grid.cells_down()), (3, 5));
        assert_eq!(grid.shapes.len(), before.5.len(), "a shape was lost on the way in");
        let data = grid.save();
        let back = KufiGrid::load(480, 800, &data).expect("what it saved loads");
        assert_eq!(state(&back).5, before.5, "nothing was lost through the save");
        // and the canvas back as it was: every shape is drawn again
        let mut again = back;
        assert!(again.reshape((480, 800), (800, 800), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        assert_eq!(state(&again).5, before.5, "the shapes did not come back");
    }

    #[test]
    fn a_crop_by_whole_cells_lands_every_shape_on_the_cell_it_was_in() {
        // five cells each way, two of them filled: the big square of the fifth cell across and the
        // third down, and the band of the fourth across and the fourth down
        let mut grid = KufiGrid::new(800, 800);
        grid.shapes.insert((8, 4), 0x000000FF);
        grid.shapes.insert((7, 6), 0x1565C0FF);
        let before = state(&grid);
        // two cells off the left and one off the top: the pixels kept are the ones from (320, 160)
        let m = [1.0, 0.0, 0.0, 1.0, 320.0, 160.0];
        assert!(grid.reshape((800, 800), (480, 640), m));
        let after = state(&grid);
        assert_eq!((after.0, after.1), (480, 640));
        assert_eq!((after.3, after.4), (3, 4), "three cells across and four down");
        // the same two shapes, two cells left and one up, at the same place in the picture
        assert_eq!(after.5, vec![((3, 4), (280.0, 320.0, 320.0, 440.0)), ((4, 2), (320.0, 160.0, 440.0, 280.0))]);
        for ((_, drawn), (_, old)) in after.5.iter().zip(&before.5) {
            assert!(carries(m, *drawn, *old), "the ink moved: {old:?} -> {drawn:?}");
        }
        // and it is the same artwork after a save and an open
        let data = grid.save();
        let back = KufiGrid::load(480, 640, &data).expect("what it saved loads");
        assert_eq!(state(&back), after);
    }

    #[test]
    fn a_quarter_turn_turns_the_cells_and_keeps_every_shape_the_shape_it_was() {
        // five cells across and four down, four of them filled: a big square, a band each way, and
        // the small square where two bands cross
        let mut grid = KufiGrid::new(800, 640);
        for at in [(8, 6), (9, 2), (2, 7), (5, 5)] {
            grid.shapes.insert(at, 0x000000FF);
        }
        let before = grid.shapes.clone();
        // the app's clockwise quarter turn of an 800x640 canvas: old = (new.y, 640 - new.x)
        let m = [0.0, -1.0, 1.0, 0.0, 0.0, 640.0];
        assert!(grid.reshape((800, 640), (640, 800), m));
        assert_eq!((grid.width, grid.height), (640, 800), "the sides swapped");
        assert_eq!((grid.cells_across(), grid.cells_down()), (4, 5), "four cells across and five down");
        assert_eq!(grid.module, MODULE, "a cell is the size it was");
        assert_eq!(grid.shapes.len(), 4, "a shape was lost in the turn");
        // every cell went where the turn took it, (i, j) to (four - 1 - j, i), and the shape inside
        // it stayed the shape it was
        for (&(tx, ty), &ink) in before.iter() {
            let (cell, inside) = ((tx.div_euclid(2), ty.div_euclid(2)), (tx.rem_euclid(2), ty.rem_euclid(2)));
            let want = (2 * (3 - cell.1) + inside.0, 2 * cell.0 + inside.1);
            assert_eq!(grid.shapes.get(&want), Some(&ink), "{tx:?},{ty:?} is not at {want:?}");
        }
        // and it is the same artwork after a save and an open
        let data = grid.save();
        let back = KufiGrid::load(640, 800, &data).expect("what it saved loads");
        assert_eq!(state(&back), state(&grid));
        assert_eq!(back.save(), data);
        // turned back: the cells where they started
        let mut back = back;
        let m = [0.0, 1.0, -1.0, 0.0, 640.0, 0.0];
        assert!(back.reshape((640, 800), (800, 640), m));
        assert_eq!(back.shapes, before, "the turn back did not put every shape where it was");
    }

    #[test]
    fn a_canvas_resized_keeps_the_cells_their_size_and_changes_only_how_many_there_are() {
        let mut grid = KufiGrid::new(640, 640);
        assert_eq!(grid.unit_px(), 40.0);
        assert_eq!((grid.cells_across(), grid.cells_down()), (4, 4));
        // resampled to twice the size: the cells keep their size, and there are twice as many
        assert!(grid.reshape((640, 640), (1280, 1280), [0.5, 0.0, 0.0, 0.5, 0.0, 0.0]));
        assert_eq!(grid.unit_px(), 40.0, "the cells are the size they were");
        assert_eq!((grid.cells_across(), grid.cells_down()), (8, 8));
        // and halved: fewer of them, the same size
        assert!(grid.reshape((1280, 1280), (640, 640), [2.0, 0.0, 0.0, 2.0, 0.0, 0.0]));
        assert_eq!(grid.unit_px(), 40.0);
        assert_eq!((grid.cells_across(), grid.cells_down()), (4, 4));
    }

    #[test]
    fn the_counts_are_the_whole_cells_and_their_boundaries_are_the_cells_plus_one() {
        // ten cells across and seven down, as the app makes a canvas for those counts
        let grid = KufiGrid::new(1600, 1120);
        assert_eq!((grid.cells_across(), grid.cells_down()), (10, 7));
        let (upright, across, cell_upright, cell_across) = lines(&grid);
        assert_eq!((cell_upright, cell_across), (11, 8), "eleven boundaries up the canvas and eight across it");
        // and every one of those is drawn, among the small squares' lines
        assert_eq!(upright, 10 * 4 + 1, "the small squares' lines across, plus one");
        assert_eq!(across, 7 * 4 + 1);
        // the numbers along the edges are the counts themselves
        assert_eq!(digits(grid.cells_across()), vec![1, 0]);
        assert_eq!(digits(grid.cells_down()), vec![7]);
    }

    #[test]
    fn the_width_setting_re_lays_the_lattice_and_keeps_the_drawing() {
        let grid = drawn(640, 640);
        let before = state(&grid);
        let cells: Vec<_> = grid.shapes.keys().copied().collect();
        assert_eq!(grid.unit_px(), 40.0);
        // five small squares to a big one: a cell is still the module, a small square a sixth of it
        CONTROLS.told(WIDTH as i32, 5.0);
        let unit = grid.unit_px();
        CONTROLS.told(WIDTH as i32, 3.0);
        assert!((unit - MODULE / 6.0).abs() < 1e-3, "{unit}");
        // the cell and the counts stay, and the ink is in the same shapes
        assert_eq!(state(&grid).2, before.2);
        assert_eq!((state(&grid).3, state(&grid).4), (4, 4));
        assert_eq!(grid.shapes.keys().copied().collect::<Vec<_>>(), cells);
    }

    #[test]
    fn an_artwork_from_the_version_before_is_not_taken() {
        // the version before wrote its module and corner into the data: refused whole, so the
        // artwork opens as the pixels it last drew rather than as something guessed at
        let mut old = Vec::new();
        old.extend_from_slice(b"KUG4");
        old.extend_from_slice(&MODULE.to_le_bytes());
        old.extend_from_slice(&0.0_f32.to_le_bytes());
        old.extend_from_slice(&0.0_f32.to_le_bytes());
        old.extend_from_slice(&0_u32.to_le_bytes());
        assert!(KufiGrid::load(640, 640, &old).is_none(), "an artwork of 0.6.x was taken");
        let mut older = Vec::new();
        older.extend_from_slice(b"KUG3");
        older.extend_from_slice(&0_u32.to_le_bytes());
        assert!(KufiGrid::load(640, 640, &older).is_none(), "an artwork of 0.5.x was taken");
        // and what it does not know at all
        assert!(KufiGrid::load(640, 640, b"").is_none());
        assert!(KufiGrid::load(640, 640, b"KUF7").is_none(), "a header with nothing after it was taken");
    }

    #[test]
    fn a_drag_fills_every_shape_between_the_finger_and_the_shape_it_stopped_on() {
        let mut grid = KufiGrid::new(1280, 1280);
        let unit = grid.unit_px();
        grid.touch(Phase::Down, unit * 0.5, unit * 0.5, 1.0);
        grid.touch(Phase::Moved, unit * 7.5, unit * 0.5, 1.0);
        grid.touch(Phase::Moved, unit * 7.5, unit * 3.5, 1.0);
        grid.touch(Phase::Up, unit * 7.5, unit * 3.5, 1.0);
        // the first cell's big square and the band after it, the second cell's big square and its
        // band: every shape the finger's path crossed, and nothing in the strip below them
        let filled: Vec<_> = grid.shapes.keys().copied().collect();
        assert_eq!(filled, vec![(0, 0), (1, 0), (2, 0), (3, 0)], "{filled:?}");
        // and a drag that comes back over a shape already filled changes nothing more
        assert!(!grid.touch(Phase::Down, unit * 0.5, unit * 0.5, 1.0), "filling a filled shape said it changed");
    }

    #[test]
    fn an_erased_shape_is_gone_from_the_artwork_and_stays_gone() {
        let mut grid = drawn(640, 640);
        assert_eq!(grid.shapes.len(), 2);
        grid.brush(Brush { tool: Tool::Erase, colour: 0x000000FF, size: 20.0, opacity: 1.0 });
        let unit = grid.unit_px();
        assert!(grid.touch(Phase::Down, unit * 0.5, unit * 0.5, 1.0), "the erase changed nothing");
        grid.touch(Phase::Up, unit * 0.5, unit * 0.5, 1.0);
        assert_eq!(grid.shapes.len(), 1);
        let data = grid.save();
        let back = KufiGrid::load(640, 640, &data).expect("what it saved loads");
        assert_eq!(back.shapes.len(), 1, "the erased shape came back");
    }
}
