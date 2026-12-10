//! الكوفي: square Kufic a cell at a time.
//!
//! The artwork is a grid of cells over the whole canvas. A touch fills the pen's block of cells at
//! the cell under it; a drag fills every cell the finger's path covers, in order, with no gap and
//! nothing past where it stopped. The pen's width is counted in cells, so a pen of 3 draws the
//! three-cells-thick bars and one-cell channels of «نسبة الربع». The grid and the counts along its
//! two edges are drawn in the artwork's own draw list, so they go with the grid's switch: hidden
//! before sharing, they are in neither the picture nor the SVG.

use std::collections::BTreeMap;

use kit::canvas::{Artwork, Brush, DrawList, Phase, Tool};

/// The plugin's controls, by their place in `craft-extension.json`: the cell's size in canvas
/// pixels, the pen's width in cells, whether the grid shows, and whether it is dashed.
static CONTROLS: kit::Controls<4> = kit::Controls::new([24.0, 3.0, 1.0, 0.0]);

kit::controls!(CONTROLS);

const CELL: usize = 0;
const PEN: usize = 1;
const GRID: usize = 2;
const DASH: usize = 3;

const LEAST_CELL: f32 = 6.0;
const MOST_CELL: f32 = 120.0;
const MOST_PEN: i32 = 12;

/// The grid's lines, and the counts along its edges: grey, and see-through enough to draw over.
const GRID_INK: u32 = 0x4040404D;
const COUNT_INK: u32 = 0x3C3C3CE6;
/// The chip a count sits on, so it reads over ink as well as over paper.
const CHIP_INK: u32 = 0xFFFFFFC7;

/// What an artwork's data starts with, so one that doesn't hold up is not taken.
const MAGIC: &[u8; 4] = b"KUG1";

/// The most cells an artwork keeps: a canvas of 16,384 pixels a side, six-pixel cells.
const MOST_CELLS: usize = 7_500_000;

/// The most words a dashed grid is drawn in: a quarter of the app's, so the cells still fit.
const MOST_DASH_WORDS: f32 = 1_000_000.0;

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

/// The cell's side, canvas pixels, as the control has it.
fn cell_pixels() -> f32 {
    let size = CONTROLS.get(CELL);
    if size.is_finite() { size.clamp(LEAST_CELL, MOST_CELL).round() } else { LEAST_CELL }
}

/// The pen's width, in cells, as the control has it.
fn pen_cells() -> i32 {
    let width = CONTROLS.get(PEN);
    if width.is_finite() { (width.round() as i32).clamp(1, MOST_PEN) } else { 1 }
}

pub struct KuficGrid {
    width: u32,
    height: u32,
    /// The cells filled, each with the colour it was filled with.
    cells: BTreeMap<(i32, i32), u32>,
    /// The colour the stroke going on fills with, whether it erases instead, and how wide its pen.
    ink: u32,
    erasing: bool,
    smudging: bool,
    pen: i32,
    /// The cell the stroke last touched, so a drag fills the cells between.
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

    /// Fills (or clears) the pen's block of cells, the cell `at` in the middle of it, and the block
    /// kept to the canvas.
    fn paint(&mut self, at: (i32, i32)) {
        if self.smudging {
            return;
        }
        let pen = self.pen.clamp(1, MOST_PEN);
        // a pen of one is the cell itself; a pen of two reaches the cell after it; of three, one
        // either side: the block is centred on the cell as nearly as whole cells allow
        let before = pen / 2;
        let (columns, rows) = (self.columns(), self.rows());
        for row in (at.1 - before)..(at.1 - before + pen) {
            if row < 0 || row >= rows {
                continue;
            }
            for col in (at.0 - before)..(at.0 - before + pen) {
                if col < 0 || col >= columns {
                    continue;
                }
                if self.erasing {
                    if self.cells.remove(&(col, row)).is_some() {
                        self.changed = true;
                    }
                } else if self.cells.insert((col, row), self.ink) != Some(self.ink) {
                    self.changed = true;
                }
            }
        }
    }

    /// The grid's lines, one path for the upright ones and one for the across ones.
    fn grid(&self, list: &mut DrawList, cell: f32) {
        let (width, height) = (self.width as f32, self.height as f32);
        let dashed = CONTROLS.on(DASH);
        let (mut dash, mut gap) = ((cell / 3.0).max(2.0), (cell / 4.0).max(2.0));
        // a dash for every few pixels of a big grid is more of a draw list than the app takes: the
        // dashes are made longer rather than the grid left out
        let lines = (self.columns() + self.rows() + 2) as f32;
        let longest = width.max(height);
        while lines * (longest / (dash + gap)) * 6.0 > MOST_DASH_WORDS {
            dash *= 2.0;
            gap *= 2.0;
        }
        list.path(0, GRID_INK, 1.0, false);
        for col in 0..=self.columns() {
            let x = col as f32 * cell;
            if x > width {
                break;
            }
            if dashed {
                dashed_line(list, x, 0.0, x, height, dash, gap);
            } else {
                list.move_to(x, 0.0).line_to(x, height);
            }
        }
        list.path(0, GRID_INK, 1.0, false);
        for row in 0..=self.rows() {
            let y = row as f32 * cell;
            if y > height {
                break;
            }
            if dashed {
                dashed_line(list, 0.0, y, width, y, dash, gap);
            } else {
                list.move_to(0.0, y).line_to(width, y);
            }
        }
    }

    /// How many cells the canvas is across and down, along its top edge and its left one, each on a
    /// chip of its own so a stroke under it does not swallow it.
    fn counts(&self, list: &mut DrawList, cell: f32) {
        let unit = (cell / 5.0).max(1.0);
        let across = digits(self.columns());
        let down = digits(self.rows());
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
/// both, so a fast drag leaves no gap.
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

/// Cells `from` to `to` down in column `col`, as one shape.
fn bar(list: &mut DrawList, col: i32, from: i32, to: i32, cell: f32, ink: u32) {
    let (x, y) = (col as f32 * cell, from as f32 * cell);
    let (right, bottom) = (x + cell, (to + 1) as f32 * cell);
    list.path(ink, 0, 0.0, false).move_to(x, y).line_to(right, y).line_to(right, bottom).line_to(x, bottom).close();
}

/// A line in dashes, each a part of the path already started.
fn dashed_line(list: &mut DrawList, x0: f32, y0: f32, x1: f32, y1: f32, dash: f32, gap: f32) {
    let length = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
    if !length.is_finite() || length <= 0.0 {
        return;
    }
    let (step_x, step_y) = ((x1 - x0) / length, (y1 - y0) / length);
    let mut at = 0.0;
    while at < length {
        let end = (at + dash).min(length);
        list.move_to(x0 + step_x * at, y0 + step_y * at).line_to(x0 + step_x * end, y0 + step_y * end);
        at = end + gap;
    }
}

/// A box from (`x0`, `y0`) to (`x1`, `y1`) behind a count.
fn chip(list: &mut DrawList, x0: f32, y0: f32, x1: f32, y1: f32) {
    list.path(CHIP_INK, 0, 0.0, false).move_to(x0, y0).line_to(x1, y0).line_to(x1, y1).line_to(x0, y1).close();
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
                list.path(COUNT_INK, 0, 0.0, false)
                    .move_to(x0, y0)
                    .line_to(x1, y0)
                    .line_to(x1, y1)
                    .line_to(x0, y1)
                    .close();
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
            cells: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            pen: pen_cells(),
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
                self.pen = pen_cells();
                let at = self.cell_at(x, y);
                self.from = Some(at);
                self.paint(at);
                self.changed
            }
            Phase::Moved => {
                let Some(from) = self.from else { return false };
                let to = self.cell_at(x, y);
                if to != from {
                    for cell in between(from, to) {
                        self.paint(cell);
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
        if CONTROLS.on(GRID) {
            self.grid(list, cell);
        }
        // cells of one colour one above the other are one shape: a bar of three cells is a bar,
        // not three squares, in the SVG as on the canvas
        let mut run: Option<(i32, i32, i32, u32)> = None;
        for (&(col, row), &ink) in self.cells.iter() {
            match run {
                Some((at_col, from, to, colour)) if at_col == col && to + 1 == row && colour == ink => {
                    run = Some((at_col, from, row, colour));
                }
                _ => {
                    if let Some((at_col, from, to, colour)) = run.take() {
                        bar(list, at_col, from, to, cell, colour);
                    }
                    run = Some((col, row, row, ink));
                }
            }
        }
        if let Some((at_col, from, to, colour)) = run {
            bar(list, at_col, from, to, cell, colour);
        }
        // over the cells, not under them: a count a stroke has covered says nothing
        if CONTROLS.on(GRID) {
            self.counts(list, cell);
        }
    }

    fn save(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(8 + self.cells.len() * 12);
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&(self.cells.len() as u32).to_le_bytes());
        for (&(col, row), &ink) in self.cells.iter() {
            data.extend_from_slice(&col.to_le_bytes());
            data.extend_from_slice(&row.to_le_bytes());
            data.extend_from_slice(&ink.to_le_bytes());
        }
        data
    }

    fn load(width: u32, height: u32, data: &[u8]) -> Option<Self> {
        if data.get(..4)? != MAGIC {
            return None;
        }
        let count = u32::from_le_bytes(data.get(4..8)?.try_into().ok()?) as usize;
        if count > MOST_CELLS || data.len() != 8 + count * 12 {
            return None;
        }
        let mut grid = KuficGrid {
            width,
            height,
            cells: BTreeMap::new(),
            ink: 0x000000FF,
            erasing: false,
            smudging: false,
            pen: pen_cells(),
            from: None,
            changed: false,
        };
        let (columns, rows) = (grid.columns(), grid.rows());
        for i in 0..count {
            let at = 8 + i * 12;
            let col = i32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?);
            let row = i32::from_le_bytes(data.get(at + 4..at + 8)?.try_into().ok()?);
            let ink = u32::from_le_bytes(data.get(at + 8..at + 12)?.try_into().ok()?);
            // a cell the canvas no longer has, after its cell's size changed, is let go
            if col < 0 || row < 0 || col >= columns || row >= rows {
                continue;
            }
            grid.cells.insert((col, row), ink);
        }
        Some(grid)
    }
}

kit::canvas!(KuficGrid);
