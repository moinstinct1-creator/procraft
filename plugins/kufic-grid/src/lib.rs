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
static CONTROLS: kit::Controls<7> = kit::Controls::new([1.0, 0.0, 3.0, 0.0, 1.0, 0.0, 0.0]);

kit::controls!(CONTROLS);

const GRID: usize = 0;
const CROSSINGS: usize = 1;
const WIDTH: usize = 2;
const INK: usize = 3;
const COUNTS: usize = 4;
const ACROSS: usize = 5;
const DOWN: usize = 6;

/// The most big squares a side the setting may ask for.
const MOST_SQUARES: i32 = 40;

/// How many big squares the setting asks for, `setting` whole and in range: none where it is left
/// at nothing, which keeps the module as it is.
fn squares_asked(setting: usize) -> i32 {
    let told = CONTROLS.get(setting);
    if !told.is_finite() {
        return 0;
    }
    (told.round() as i32).clamp(0, MOST_SQUARES)
}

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

/// What an artwork's data starts with, so one that doesn't hold up is not taken. The lattice's
/// module and origin come with it now; `MAGIC` is what one drawn before that starts with, read as
/// a module of [`MODULE`] at the canvas's corner.
const MAGIC_LATTICE: &[u8; 4] = b"KUG4";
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
/// Every line the canvas shows along one axis, from the shape before its start to the one after its
/// end, in cell coordinates: the lattice carries on at the same pitch past its own corner, so a
/// canvas that grew, or was cropped past that corner, is covered as far as it reaches.
fn edges_over(origin: f32, extent: f32, cell: f32, units: i32) -> Vec<i32> {
    if !(cell > 0.0) || !origin.is_finite() || !extent.is_finite() {
        return Vec::new();
    }
    let left = ((0.0 - origin) / cell).floor() as i32 - 1;
    let right = ((extent - origin) / cell).ceil() as i32 + 1;
    let mut edges = Vec::new();
    let mut shape = shape_at(left, units);
    while edges.len() < 100_000 {
        let (start, _) = shape_span(shape, units);
        if start > right {
            break;
        }
        edges.push(start);
        shape += 1;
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
    /// Where the lattice's first cell starts, canvas pixels: a crop moves the lattice with the
    /// pixels, and its pitch does not change.
    origin: (f32, f32),
    /// A module's size, canvas pixels: the same at every setting, and the same after a resize —
    /// the lattice's reach is what a resize changes, not its squares.
    module: f32,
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
    /// What the app is told of the lattice, packed: the module in canvas pixels (whole), then how
    /// many squares it asks for down, then across. 0 where the setting asks for none.
    fn lattice(&self) -> i32 {
        // a count left at nothing is the canvas's own: the setting says how many squares the canvas
        // should hold, and one drawn before it was set holds as many as it does, so the app is told
        // its counts from the first moment it opens it
        let asked = |setting: usize, of_the_canvas: i32| {
            let told = squares_asked(setting);
            if told > 0 { told } else { of_the_canvas }.clamp(1, 255)
        };
        let (across, down) = (asked(ACROSS, self.columns()), asked(DOWN, self.rows()));
        let module = self.module.round().clamp(0.0, 65_535.0) as i32;
        (module << 16) | (down << 8) | across
    }

    fn cell(&self) -> f32 {
        self.module / (units() + 1) as f32
    }

    /// How many units the canvas is wide, and tall: the last may be cut short by the canvas's edge.
    /// Counted over the canvas itself, not from the lattice's corner: a canvas that grew about its
    /// middle has the lattice's corner inside it, and the squares before that corner are on the
    /// canvas too.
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
        ((((x - self.origin.0) / cell).floor() as i32), (((y - self.origin.1) / cell).floor() as i32))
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
        if wide <= 0 || high <= 0 {
            return;
        }
        // a shape the canvas reaches takes colour, wherever the lattice's corner sits on it
        let cell = self.cell();
        let (left, above) = (self.origin.0 + start as f32 * cell, self.origin.1 + top as f32 * cell);
        if left + wide as f32 * cell <= 0.0
            || above + high as f32 * cell <= 0.0
            || left >= self.width as f32
            || above >= self.height as f32
        {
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
            self.origin.0 + left as f32 * cell,
            self.origin.1 + top as f32 * cell,
            self.origin.0 + (left + wide) as f32 * cell,
            self.origin.1 + (top + high) as f32 * cell,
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
        for edge in edges_over(self.origin.0, width, cell, units) {
            let x = self.origin.0 + edge as f32 * cell;
            if x > width {
                break;
            }
            if x + line < 0.0 {
                continue;
            }
            let (x0, x1) = bar(x, line, width);
            list.move_to(x0, 0.0).line_to(x1, 0.0).line_to(x1, height).line_to(x0, height).close();
        }
        list.guide(ink, 0, 0.0);
        for edge in edges_over(self.origin.1, height, cell, units) {
            let y = self.origin.1 + edge as f32 * cell;
            if y > height {
                break;
            }
            if y + line < 0.0 {
                continue;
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
            origin: (0.0, 0.0),
            module: MODULE,
            shapes: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            from: None,
            changed: false,
        }
    }

    fn reshape(&mut self, _from: (u32, u32), to: (u32, u32), to_old: [f32; 6]) -> bool {
        let [a, b, c, d, e, f] = to_old;
        if ![a, b, c, d, e, f].iter().all(|v| v.is_finite()) {
            return false;
        }
        // the map the app used, the other way: a new canvas pixel, to the one it came from
        let det = a * d - b * c;
        if det.abs() < 1e-9 {
            return false;
        }
        let inverse = |x: f32, y: f32| {
            let (x, y) = (x - e, y - f);
            ((d * x - c * y) / det, (a * y - b * x) / det)
        };
        let scale = (a * a + b * b).sqrt();
        if !(scale > 0.0) {
            return false;
        }
        // the lattice keeps its pitch unless the picture itself was resampled, and its corner moves
        // with the picture; the cells carry on the same spacing out to whatever the canvas is now
        let pitch = self.module / (units() + 1) as f32;
        if !(pitch > 0.0) {
            return false;
        }
        let (ox, oy) = inverse(self.origin.0, self.origin.1);
        let mut turned: BTreeMap<(i32, i32), u32> = BTreeMap::new();
        // a turn about the canvas's middle need not land the lattice's shapes on their own starts,
        // so the corner takes up the difference: every shape keeps its ink's place, and the lattice
        // goes on in line with it
        let (mut phase_x, mut phase_y): (Option<i32>, Option<i32>) = (None, None);
        for (&(tx, ty), &ink) in &self.shapes {
            let (cell, wide) = shape_span(tx, units());
            let (top, high) = shape_span(ty, units());
            let (x0, y0) = (self.origin.0 + cell as f32 * self.cell(), self.origin.1 + top as f32 * self.cell());
            let (x1, y1) = (x0 + wide as f32 * self.cell(), y0 + high as f32 * self.cell());
            let (nx0, ny0) = inverse(x0, y0);
            let (nx1, ny1) = inverse(x1, y1);
            let (left, _right) = (nx0.min(nx1), nx0.max(nx1));
            let (above, _below) = (ny0.min(ny1), ny0.max(ny1));
            let at_x = ((left - ox) / pitch).round() as i32;
            let at_y = ((above - oy) / pitch).round() as i32;
            let period = units() + 1;
            let off_x = shape_span(tx, units()).0.rem_euclid(period);
            let off_y = shape_span(ty, units()).0.rem_euclid(period);
            phase_x.get_or_insert((off_x - at_x).rem_euclid(period));
            phase_y.get_or_insert((off_y - at_y).rem_euclid(period));
            turned.insert((at_x, at_y), ink);
        }
        let (phase_x, phase_y) = (phase_x.unwrap_or(0), phase_y.unwrap_or(0));
        let (ox, oy) = (ox - phase_x as f32 * pitch, oy - phase_y as f32 * pitch);
        let shapes: BTreeMap<(i32, i32), u32> = turned
            .into_iter()
            .map(|((at_x, at_y), ink)| ((shape_at(at_x + phase_x, units()), shape_at(at_y + phase_y, units())), ink))
            .collect();
        self.shapes = shapes;
        self.origin = (ox, oy);
        self.module = pitch * (units() + 1) as f32;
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
        let mut data = Vec::with_capacity(24 + self.shapes.len() * 12);
        data.extend_from_slice(MAGIC_LATTICE);
        data.extend_from_slice(&self.module.to_le_bytes());
        data.extend_from_slice(&self.origin.0.to_le_bytes());
        data.extend_from_slice(&self.origin.1.to_le_bytes());
        data.extend_from_slice(&(self.shapes.len() as u32).to_le_bytes());
        for (&(tx, ty), &ink) in self.shapes.iter() {
            data.extend_from_slice(&tx.to_le_bytes());
            data.extend_from_slice(&ty.to_le_bytes());
            data.extend_from_slice(&ink.to_le_bytes());
        }
        data
    }

    fn load(width: u32, height: u32, data: &[u8]) -> Option<Self> {
        // an artwork drawn before the lattice had a place of its own: its module at the corner
        let (module, origin, at) = if data.get(..4)? == MAGIC_LATTICE {
            let module = f32::from_le_bytes(data.get(4..8)?.try_into().ok()?);
            let x = f32::from_le_bytes(data.get(8..12)?.try_into().ok()?);
            let y = f32::from_le_bytes(data.get(12..16)?.try_into().ok()?);
            if !(module.is_finite() && module > 0.0 && x.is_finite() && y.is_finite()) {
                return None;
            }
            (module, (x, y), 16)
        } else if data.get(..4)? == MAGIC {
            (MODULE, (0.0, 0.0), 4)
        } else {
            return None;
        };
        let count = u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
        if count > MOST_SHAPES || data.len() != at + 4 + count * 12 {
            return None;
        }
        let mut grid = KuficGrid {
            width,
            height,
            origin,
            module,
            shapes: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            from: None,
            changed: false,
        };
        for i in 0..count {
            let at = at + 4 + i * 12;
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

/// What the lattice asks for, for the app to size the canvas by: the module in canvas pixels, and
/// the squares across and down, packed as `module << 16 | down << 8 | across` (0 where it asks for
/// none). The module never changes with them, so a canvas that holds more squares is a bigger
/// canvas, not bigger squares.
#[unsafe(no_mangle)]
pub extern "C" fn procraft_canvas_lattice() -> i32 {
    let held = HELD.artwork.lock().unwrap_or_else(|e| e.into_inner());
    held.as_ref().map_or(0, |(grid, _, _)| grid.lattice())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a shape's ink sits on the canvas, as the plugin draws it.
    fn ink_box(grid: &KuficGrid, at: (i32, i32)) -> (f32, f32, f32, f32) {
        grid.rect(at)
    }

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
    fn drawn(width: u32, height: u32) -> KuficGrid {
        let mut grid = KuficGrid::new(width, height);
        let cell = grid.cell();
        for (x, y) in [(cell * 0.5, cell * 0.5), (cell * 6.5, cell * 0.5)] {
            grid.touch(Phase::Down, x, y, 1.0);
            grid.touch(Phase::Up, x, y, 1.0);
        }
        grid
    }

    #[test]
    fn a_drawing_survives_save_and_load() {
        let grid = drawn(400, 400);
        let before: Vec<_> = grid.shapes.keys().map(|&at| (at, ink_box(&grid, at))).collect();
        assert_eq!(before.len(), 2, "nothing was drawn: {before:?}");
        let back = KuficGrid::load(400, 400, &grid.save()).expect("what it saved loads");
        let after: Vec<_> = back.shapes.keys().map(|&at| (at, ink_box(&back, at))).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn a_cropped_drawing_survives_save_and_load() {
        let mut grid = drawn(400, 400);
        assert!(grid.reshape((400, 400), (300, 340), [1.0, 0.0, 0.0, 1.0, 100.0, 60.0]));
        let before: Vec<_> = grid.shapes.keys().map(|&at| (at, ink_box(&grid, at))).collect();
        assert!(!before.is_empty());
        let back = KuficGrid::load(300, 340, &grid.save()).expect("what it saved after the crop loads");
        let after: Vec<_> = back.shapes.keys().map(|&at| (at, ink_box(&back, at))).collect();
        // the same ink, in the same place in the picture it was cropped to
        assert_eq!(before, after);
    }

    /// The lattice's corner, module, columns and rows, and where each shape's ink sits.
    fn state(grid: &KuficGrid) -> ((f32, f32), f32, i32, i32, Vec<(f32, f32, f32, f32)>) {
        let mut boxes: Vec<_> = grid.shapes.keys().map(|&at| ink_box(grid, at)).collect();
        boxes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        (grid.origin, grid.module, grid.columns(), grid.rows(), boxes)
    }

    #[test]
    fn the_lattice_in_every_state_it_is_carried_through() {
        // a fresh artwork: module 160, its corner at 0,0, a unit of 40 and ten cells each way
        let mut grid = drawn(400, 400);
        let fresh = state(&grid);
        assert_eq!((fresh.0, fresh.1, fresh.2, fresh.3), ((0.0, 0.0), MODULE, 10, 10));

        // drawn: two shapes, at the pixels their cells put them
        assert_eq!(fresh.4.len(), 2, "{:?}", fresh.4);

        // cropped 100 off the left and 60 off the top: the corner goes with the picture, the pitch
        // and the cells stay, and the counts are of the canvas it is now
        assert!(grid.reshape((400, 400), (300, 340), [1.0, 0.0, 0.0, 1.0, 100.0, 60.0]));
        let cropped = state(&grid);
        assert_eq!((cropped.0, cropped.1, cropped.2, cropped.3), ((-100.0, -60.0), MODULE, 8, 9));
        for (was, now) in fresh.4.iter().zip(&cropped.4) {
            assert!((now.0 - (was.0 - 100.0)).abs() < 0.01 && (now.1 - (was.1 - 60.0)).abs() < 0.01, "{was:?} {now:?}");
        }
        // and it is the same after being saved and opened again
        let back = KuficGrid::load(300, 340, &grid.save()).expect("it loads");
        assert_eq!(state(&back), cropped);

        // turned: the sides swap, the pitch stays, the ink turns with the pixels
        let m = [0.0, -1.0, 1.0, 0.0, 0.0, 300.0];
        assert!(grid.reshape((300, 340), (340, 300), m));
        let turned = state(&grid);
        // the sides swapped, the pitch did not
        assert_eq!(turned.1, MODULE);
        assert_eq!((grid.width, grid.height), (340, 300));
        for (was, now) in cropped.4.iter().zip(&turned.4) {
            assert!(carries(m, *now, *was), "turned ink moved: {was:?} -> {now:?}");
        }
        let back = KuficGrid::load(340, 300, &grid.save()).expect("it loads");
        assert_eq!(state(&back), turned);

        // cropped again, then turned back: the ink is where the two maps put it
        let m2 = [1.0, 0.0, 0.0, 1.0, 40.0, 20.0];
        assert!(grid.reshape((340, 300), (300, 280), m2));
        let again = state(&grid);
        assert_eq!(again.1, MODULE);
        for (was, now) in turned.4.iter().zip(&again.4) {
            assert!(carries(m2, *now, *was), "ink moved on the second crop: {was:?} -> {now:?}");
        }
        let back = KuficGrid::load(300, 280, &grid.save()).expect("it loads");
        assert_eq!(state(&back), again);
    }

    /// (The controls are one global: these run one at a time, as the app tells a plugin one value.)
    #[test]
    fn a_lattice_with_no_count_set_of_its_own_reports_the_canvas_s() {
        // eight squares of forty pixels, the counts left at nothing
        let grid = KuficGrid::new(320, 320);
        assert_eq!(grid.lattice(), (160 << 16) | (8 << 8) | 8, "the canvas's own counts, eight each way");
        // and a canvas a square wider says nine across, still eight down
        let wider = KuficGrid::new(360, 320);
        assert_eq!(wider.lattice(), (160 << 16) | (8 << 8) | 9);
    }

    #[test]
    fn a_square_added_at_the_side_keeps_every_shape_through_a_save() {
        let mut grid = drawn(320, 320);
        let before: Vec<_> = grid.shapes.keys().map(|&at| (at, ink_box(&grid, at))).collect();
        assert!(!before.is_empty());
        // one square added at the right: the canvas a square wider, the cells where they were
        assert!(grid.reshape((320, 320), (360, 320), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        let kept: Vec<_> = grid.shapes.keys().map(|&at| (at, ink_box(&grid, at))).collect();
        assert_eq!(before, kept, "every shape is where it was");
        let back = KuficGrid::load(360, 320, &grid.save()).expect("what it saved loads");
        let after: Vec<_> = back.shapes.keys().map(|&at| (at, ink_box(&back, at))).collect();
        assert_eq!(before, after, "and every one is there when it opens again");
    }

    #[test]
    fn a_resized_canvas_keeps_the_lattice_s_squares_and_changes_only_its_reach() {
        let mut grid = drawn(400, 400);
        let cell = grid.cell();
        assert_eq!((cell, grid.columns(), grid.rows()), (40.0, 10, 10), "a unit of forty, ten each way");
        // the picture resampled to twice the size: the squares keep their size, the reach doubles
        assert!(grid.reshape((400, 400), (800, 800), [0.5, 0.0, 0.0, 0.5, 0.0, 0.0]));
        assert_eq!(grid.cell(), cell, "the squares are the size they were");
        assert_eq!((grid.columns(), grid.rows()), (20, 20), "and there are twice as many of them");
        // and halved: fewer of them, the same size
        assert!(grid.reshape((800, 800), (400, 400), [2.0, 0.0, 0.0, 2.0, 0.0, 0.0]));
        assert_eq!(grid.cell(), cell, "the squares are the size they were");
        assert_eq!((grid.columns(), grid.rows()), (10, 10));
    }

    /// The lattice's boundaries along each axis, counted from the lattice itself: every place a
    /// square starts or ends, from the canvas's edge to its other edge. The squares plus one.
    fn boundaries(grid: &KuficGrid) -> (usize, usize) {
        let count = |origin: f32, extent: f32| {
            let module = grid.module;
            if !(module > 0.0) {
                return 0;
            }
            let first = ((0.0 - origin) / module).ceil() as i32;
            let last = ((extent - origin) / module).floor() as i32;
            (last - first + 1).max(0) as usize
        };
        (count(grid.origin.0, grid.width as f32), count(grid.origin.1, grid.height as f32))
    }

    /// (The controls are one global: these run one at a time, as the app tells a plugin one value.)
    #[test]
    fn a_count_change_adds_and_removes_whole_lines_and_the_squares_keep_their_size() {
        // eight squares each way on a canvas of eight modules, as the app sizes it
        let mut grid = KuficGrid::new(1280, 1280);
        CONTROLS.told(GRID as i32, 1.0);
        CONTROLS.told(COUNTS as i32, 0.0);
        CONTROLS.told(ACROSS as i32, 8.0);
        CONTROLS.told(DOWN as i32, 8.0);
        assert_eq!(boundaries(&grid), (9, 9), "eight squares: nine boundaries each way");
        // ten across and seven down: the app makes the canvas ten modules by seven, the same
        // squares centred in it — 320 wider, 160 shorter, so the old canvas sits at (160, -80)
        assert!(grid.reshape((1280, 1280), (1600, 1120), [1.0, 0.0, 0.0, 1.0, -160.0, 160.0]));
        CONTROLS.told(ACROSS as i32, 10.0);
        CONTROLS.told(DOWN as i32, 7.0);
        CONTROLS.told(GRID as i32, 1.0);
        CONTROLS.told(COUNTS as i32, 0.0);
        let (up, across) = boundaries(&grid);
        let (units_wide, units_high) = (grid.columns(), grid.rows());
        assert_eq!(grid.module, MODULE, "the squares are the size they were");
        assert_eq!((squares(units_wide, units()), squares(units_high, units())), (10, 7), "ten squares by seven");
        // ten squares across: eleven boundaries, two more than the eight it had; seven down: eight,
        // one fewer. The squares plus one, as the counts read.
        assert_eq!((up, across), (11, 8), "eleven boundaries up the canvas and eight across it");
        // and the corner moved with the picture, so nothing slid: the lattice is centred as it was
        assert_eq!(grid.origin, (160.0, -160.0));
        // the settings put back as they were found
        CONTROLS.told(ACROSS as i32, 0.0);
        CONTROLS.told(DOWN as i32, 0.0);
        CONTROLS.told(GRID as i32, 1.0);
        CONTROLS.told(COUNTS as i32, 1.0);
    }

    #[test]
    fn the_width_setting_re_lays_the_lattice_where_it_stands() {
        let grid = drawn(400, 400);
        let before = state(&grid);
        let cells: Vec<_> = grid.shapes.keys().copied().collect();
        assert_eq!(grid.cell(), 40.0);
        // five small squares to a big one: the module is the same, the unit is a sixth of it
        CONTROLS.told(WIDTH as i32, 5.0);
        let after = state(&grid);
        let cell = grid.cell();
        CONTROLS.told(WIDTH as i32, 3.0);
        assert!((cell - MODULE / 6.0).abs() < 1e-3, "{cell}");
        // the corner and the module stay, and the ink is in the same cells: the setting re-lays the
        // lattice at a new pitch, which is what changing how many squares a big one counts means
        assert_eq!((after.0, after.1), (before.0, before.1));
        assert_eq!(grid.shapes.keys().copied().collect::<Vec<_>>(), cells);
        assert_eq!(after.4.len(), before.4.len());
    }

    #[test]
    fn a_crop_off_the_left_and_the_top_lands_where_it_should() {
        // a 1000 x 800 canvas, module 40 with its corner at 0, 0: 200 off the left and 100 off the top
        let mut grid = KuficGrid::new(1000, 800);
        assert_eq!(grid.cell(), 40.0);
        assert!(grid.reshape((1000, 800), (800, 700), [1.0, 0.0, 0.0, 1.0, 200.0, 100.0]));
        assert_eq!(grid.origin, (-200.0, -100.0));
        assert_eq!(grid.module, MODULE);
        assert_eq!((grid.width, grid.height), (800, 700));
        assert_eq!((grid.columns(), grid.rows()), (20, 18));
    }

    #[test]
    fn a_crop_carries_every_shape_where_its_ink_was() {
        let mut grid = KuficGrid::new(700, 1000);
        for at in [(0, 0), (3, 5), (7, 11)] {
            grid.shapes.insert(at, 0x000000FF);
        }
        let before: Vec<_> = grid.shapes.keys().map(|&at| (at, ink_box(&grid, at))).collect();
        // cropped from the left and the top, the pixels kept: old = new + (120, 400)
        let m = [1.0, 0.0, 0.0, 1.0, 120.0, 400.0];
        assert!(grid.reshape((700, 1000), (410, 520), m));
        assert_eq!(grid.module, MODULE);
        assert_eq!((grid.width, grid.height), (410, 520));
        assert_eq!(grid.shapes.len(), 3);
        // each shape is drawn where its ink was in the picture
        for (at, old) in before {
            let kept = grid.shapes.keys().map(|&at| ink_box(&grid, at)).any(|drawn| carries(m, drawn, old));
            assert!(kept, "the ink at {at:?} moved: {old:?}");
        }
    }

    #[test]
    fn a_quarter_turn_carries_every_shape_where_its_ink_was() {
        let mut grid = KuficGrid::new(200, 400);
        for at in [(0, 0), (3, 5), (7, 11)] {
            grid.shapes.insert(at, 0x000000FF);
        }
        let before: Vec<_> = grid.shapes.keys().map(|&at| (at, ink_box(&grid, at))).collect();
        // the core's clockwise quarter turn of a 200x400 canvas: old = (new.y, 400 - new.x)
        let m = [0.0, -1.0, 1.0, 0.0, 0.0, 400.0];
        assert!(grid.reshape((200, 400), (400, 200), m));
        assert_eq!(grid.module, MODULE);
        assert_eq!((grid.width, grid.height), (400, 200));
        assert_eq!(grid.shapes.len(), 3);
        for (at, old) in before {
            let kept = grid.shapes.keys().map(|&at| ink_box(&grid, at)).any(|drawn| carries(m, drawn, old));
            assert!(kept, "the ink at {at:?} moved: {old:?}");
        }
    }

    #[test]
    fn the_grid_covers_the_canvas_wherever_its_corner_sits() {
        let cell = 40.0;
        let units = 3;
        // a canvas 410 wide, its lattice's corner past its left edge (a crop that reached past it),
        // at it, and short of it (a crop off the left)
        for origin in [-500.0_f32, -120.0, 0.0, 430.0] {
            let xs: Vec<f32> =
                edges_over(origin, 410.0, cell, units).into_iter().map(|e| origin + e as f32 * cell).collect();
            assert!(xs.iter().any(|x| *x <= 0.0), "no line at the start, corner {origin}: {xs:?}");
            assert!(xs.iter().any(|x| *x >= 410.0 - 4.0 * cell), "no line at the end, corner {origin}: {xs:?}");
        }
    }
}
