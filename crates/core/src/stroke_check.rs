//! What a finished stroke looks like in the drawing, for the app's «فحص الشطبة» switch: the rows
//! where its ink is cut across, the strips where it is thin, the rows a reference says must be
//! inked and that carry none, and where the drawing was cut or written in pieces — so a stroke that
//! comes out wrong names its own cause instead of needing a picture of it.
//!
//! It reads the canvas the drawing is in (the composite) over the stroke's own bounds, one rectangle
//! and one readback, at the frame after the stroke is put into its layer. The stroke's own texture
//! is no use by then: it has been cleared and given back.

use procraft_engine::stroke::Stamp;

/// The most of a list of y values a line says before it says how many more there were.
const MOST_Y: usize = 40;

/// A stamp's geometry, as the reference needs it: where its middle is, how wide it is, how thin
/// and at what angle, and how strongly it paints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shape {
    pub center_x: f32,
    pub center_y: f32,
    pub radius: f32,
    pub roundness: f32,
    pub angle: f32,
    pub alpha: f32,
}

impl Shape {
    /// The geometry of a stamp the engine laid.
    pub(crate) fn of(stamp: &Stamp) -> Shape {
        Shape {
            center_x: stamp.center.x,
            center_y: stamp.center.y,
            radius: stamp.radius,
            roundness: stamp.roundness,
            angle: stamp.angle,
            alpha: stamp.alpha,
        }
    }
}

/// The part of the canvas a stroke reached, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bounds {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl Bounds {
    /// The bounds of a rect the canvas gives, clamped into a canvas `width` × `height`: none if it
    /// is empty or off the canvas.
    pub(crate) fn of(x0: i32, y0: i32, x1: i32, y1: i32, width: u32, height: u32) -> Option<Bounds> {
        let fit = |v: i32, most: u32| u32::try_from(v.clamp(0, i32::try_from(most).unwrap_or(i32::MAX))).ok();
        let b = Bounds { x0: fit(x0, width)?, y0: fit(y0, height)?, x1: fit(x1, width)?, y1: fit(y1, height)? };
        (b.x1 > b.x0 && b.y1 > b.y0).then_some(b)
    }

    fn rows(&self) -> u32 {
        self.y1.saturating_sub(self.y0)
    }

    fn across(&self) -> u32 {
        self.x1.saturating_sub(self.x0)
    }
}

/// A rectangle of pixels read back from the canvas: the pixels, how wide a row of them is, and
/// where the rectangle's first column and first row sit on the canvas.
pub(crate) struct View<'a> {
    rgba: &'a [u8],
    width: u32,
    left: u32,
    top: u32,
}

impl<'a> View<'a> {
    pub(crate) fn new(rgba: &'a [u8], width: u32, left: u32, top: u32) -> View<'a> {
        View { rgba, width, left, top }
    }

    /// Row `y` of the canvas, from `x0` to `x1`, as pixels.
    fn row(&self, y: u32, x0: u32, x1: u32) -> Option<&'a [u8]> {
        let row = y.checked_sub(self.top)?;
        let from = x0.checked_sub(self.left)?;
        let to = x1.checked_sub(self.left)?;
        let start = (row as usize).checked_mul(self.width as usize)?.checked_add(from as usize)?;
        let end = (row as usize).checked_mul(self.width as usize)?.checked_add(to as usize)?;
        self.rgba.get(start.checked_mul(4)?..end.checked_mul(4)?)
    }
}

/// A run of rows where the ink is cut across: its first and last row (both counted), and the
/// widest gap the ink leaves in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hole {
    pub from: u32,
    pub to: u32,
    pub width: u32,
}

/// What the canvas knows of the stroke that ended, besides its pixels.
#[derive(Clone, Debug, Default)]
pub(crate) struct Facts {
    /// The stamps the path asked for, and those the canvas was given.
    pub stamps_asked: u32,
    pub stamps_laid: u32,
    /// The y of every cut between two pieces the stroke was laid in.
    pub cuts: Vec<f32>,
    /// Stamps whose reach went past the texture they were laid in, and how far past it.
    pub clipped: u32,
    pub worst_clip: f32,
    /// Times the stroke's tip was put back, the stamps those restores met, and where they were.
    pub tip_restores: u32,
    pub tip_at_risk: u32,
    pub tip_rects: Vec<(f32, f32)>,
    /// Stamps still queued when the check ran: not drawn yet, so not missing.
    pub queued: u32,
}

/// How many pixels of `row` are inked: alpha at or above half.
fn inked(row: &[u8]) -> u32 {
    u32::try_from(row.chunks_exact(4).filter(|p| p.get(3).is_some_and(|&a| a >= 128)).count()).unwrap_or(u32::MAX)
}

/// How wide the gap in row `y` is: the clear pixels between the ink's left and right edges, taken
/// from the rows just above and below it (a row clear from edge to edge still has an edge).
fn gap_width(view: &View<'_>, x0: u32, x1: u32, y: u32, above: u32, below: u32) -> u32 {
    let span = |row: u32| -> Option<(u32, u32)> {
        let row = view.row(row, x0, x1)?;
        let mut first: Option<u32> = None;
        let mut last: Option<u32> = None;
        for (i, p) in row.chunks_exact(4).enumerate() {
            if p.get(3).is_some_and(|&a| a >= 128) {
                let x = x0.saturating_add(u32::try_from(i).unwrap_or(0));
                first.get_or_insert(x);
                last = Some(x);
            }
        }
        Some((first?, last?))
    };
    let Some((lo, hi)) = span(above).or_else(|| span(below)) else { return 0 };
    let Some(row) = view.row(y, lo, hi.saturating_add(1)) else { return 0 };
    let clear = row.chunks_exact(4).filter(|p| !p.get(3).is_some_and(|&a| a >= 128)).count();
    u32::try_from(clear).unwrap_or(u32::MAX)
}

/// The rows of `bounds` where the ink is cut across: a run of rows whose inked pixels fall under a
/// fifth of the fullest row within eight rows of them, where that row has at least eight inked
/// pixels and there is ink both above the run and below it. Rows past the stroke's start or its end
/// are not holes.
pub(crate) fn holes(view: &View<'_>, bounds: Bounds) -> Vec<Hole> {
    let mut counts = Vec::with_capacity(bounds.rows() as usize);
    for y in bounds.y0..bounds.y1 {
        counts.push(view.row(y, bounds.x0, bounds.x1).map_or(0, inked));
    }
    let at = |i: usize| counts.get(i).copied().unwrap_or(0);
    let mut cut = vec![false; counts.len()];
    for i in 0..counts.len() {
        let lo = i.saturating_sub(8);
        let hi = (i + 9).min(counts.len());
        let mut peak = 0;
        for j in lo..hi {
            if j != i {
                peak = peak.max(at(j));
            }
        }
        let own = at(i);
        let above = (lo..i).any(|j| at(j) >= 8);
        let below = (i + 1..hi).any(|j| at(j) >= 8);
        if peak >= 8 && own.saturating_mul(5) < peak && above && below {
            if let Some(slot) = cut.get_mut(i) {
                *slot = true;
            }
        }
    }
    let mut out: Vec<Hole> = Vec::new();
    let mut i = 0usize;
    while i < cut.len() {
        if !cut.get(i).copied().unwrap_or(false) {
            i += 1;
            continue;
        }
        let from = i;
        let mut to = i;
        while cut.get(to + 1).copied().unwrap_or(false) {
            to += 1;
        }
        let y = bounds.y0.saturating_add(u32::try_from(from).unwrap_or(0));
        let above = bounds.y0.saturating_add(u32::try_from(from.saturating_sub(1)).unwrap_or(0));
        let below = bounds.y0.saturating_add(u32::try_from((to + 1).min(cut.len().saturating_sub(1))).unwrap_or(0));
        let width = gap_width(view, bounds.x0, bounds.x1, y, above, below);
        out.push(Hole { from: y, to: bounds.y0.saturating_add(u32::try_from(to).unwrap_or(0)), width });
        i = to + 1;
    }
    out
}

/// The width of one strip of the drawing the check measures on its own: narrow enough that a slit
/// a stamp's width across (a hundred pixels) falls inside one instead of being averaged away by a
/// row counted whole.
const CELL: u32 = 32;

/// How much ink a strip's row must carry for the strip to be read at all: half of it full. Under
/// this it is the stroke's own edge, where every row of it is thin.
const CELL_INKED: u64 = (CELL * 255 / 2) as u64;

/// How many rows either side of one its ink is compared with: the nearest, so a stroke's own edge,
/// thinning as it goes, is never a slit.
const CELL_NEAR: usize = 4;

/// The share of its neighbours' ink (in hundredths) a row may carry and still be called weak: a
/// slit that is lighter rather than empty shows here, where a row counted whole hides it.
const WEAK_SHARE: u64 = 70;

/// A run of rows in one strip of the drawing where the ink is far thinner than the ink the same
/// strip carries just above and just below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Weak {
    /// The strip's first column on the canvas.
    pub x: u32,
    pub from: u32,
    pub to: u32,
}

/// How much ink a row of a strip carries: its pixels' alpha added up, so a band that is lighter
/// rather than empty shows as plainly as one that is empty, where counting the pixels at or above
/// half sees only the second.
fn ink(row: &[u8]) -> u64 {
    row.chunks_exact(4).map(|p| u64::from(p.get(3).copied().unwrap_or(0))).sum()
}

/// The rows of each strip of `bounds` whose ink falls under [`WEAK_SHARE`] of the ink the same
/// strip carries in the [`CELL_NEAR`] rows above and below it, where both sides carry at least
/// [`CELL_INKED`]. A slit narrower than the stroke loses a few pixels of a whole row, and one that
/// is lighter rather than empty loses none of them, so [`holes`] sees neither: this names them
/// both, with the column they are in.
pub(crate) fn weak_strips(view: &View<'_>, bounds: Bounds) -> Vec<Weak> {
    let mut out = Vec::new();
    let mut x0 = bounds.x0;
    while x0 < bounds.x1 {
        let x1 = x0.saturating_add(CELL).min(bounds.x1);
        let counts: Vec<u64> = (bounds.y0..bounds.y1).map(|y| view.row(y, x0, x1).map_or(0, ink)).collect();
        let at = |i: usize| counts.get(i).copied().unwrap_or(0);
        let mut from: Option<usize> = None;
        let mut to = 0usize;
        for i in 0..counts.len() {
            let above = (i.saturating_sub(CELL_NEAR)..i).map(at).max().unwrap_or(0);
            let below = (i + 1..(i + 1 + CELL_NEAR).min(counts.len())).map(at).max().unwrap_or(0);
            let weak = above >= CELL_INKED
                && below >= CELL_INKED
                && at(i).saturating_mul(100) < above.min(below).saturating_mul(WEAK_SHARE);
            if weak {
                if from.is_none() {
                    from = Some(i);
                }
                to = i;
            } else if let Some(start) = from.take() {
                out.push(Weak {
                    x: x0,
                    from: bounds.y0.saturating_add(u32::try_from(start).unwrap_or(u32::MAX)),
                    to: bounds.y0.saturating_add(u32::try_from(to).unwrap_or(u32::MAX)),
                });
            }
        }
        if let Some(start) = from {
            out.push(Weak {
                x: x0,
                from: bounds.y0.saturating_add(u32::try_from(start).unwrap_or(u32::MAX)),
                to: bounds.y0.saturating_add(u32::try_from(to).unwrap_or(u32::MAX)),
            });
        }
        x0 = x1;
    }
    out
}

/// The rows of `bounds` that a stamp must ink: its drawn ellipse (half its width one way, half its
/// width times its roundness the other, turned by its angle) covers the middle half of the row.
/// A reference that cannot drop rows, to compare the drawing's against.
pub(crate) fn must_ink(stamps: &[Shape], bounds: Bounds) -> Vec<u32> {
    let mut out = Vec::new();
    for y in bounds.y0..bounds.y1 {
        let at = y as f32 + 0.5;
        let reached = stamps.iter().any(|s| {
            if !(s.alpha > 0.2) || !s.radius.is_finite() || s.radius <= 0.0 {
                return false;
            }
            let (a, b) = (s.radius, s.radius * s.roundness.clamp(0.01, 4.0));
            let (sin, cos) = s.angle.sin_cos();
            let down = ((a * sin) * (a * sin) + (b * cos) * (b * cos)).sqrt();
            let middle = if s.center_y.is_finite() { s.center_y } else { 0.0 };
            let half = down * 0.5;
            (at - middle).abs() <= half && half > 0.0
        });
        if reached {
            out.push(y);
        }
    }
    out
}

/// The rows of `must` that carry no ink in the drawing: what the stamps asked for and what came out.
pub(crate) fn unlaid(view: &View<'_>, bounds: Bounds, must: &[u32]) -> Vec<u32> {
    must.iter().copied().filter(|&y| view.row(y, bounds.x0, bounds.x1).is_some_and(|row| inked(row) == 0)).collect()
}

/// The cuts a stroke was laid in that fall on a hole: within four rows of one. The cuts matter only
/// there, and a stroke is cut many times a frame while its queue waits, so the whole list says
/// nothing.
pub(crate) fn cuts_on(facts: &Facts, holes: &[Hole]) -> Vec<f32> {
    facts
        .cuts
        .iter()
        .copied()
        .filter(|cut| {
            holes.iter().any(|h| {
                let from = h.from as f32 - 4.0;
                let to = h.to as f32 + 4.0;
                *cut >= from && *cut <= to
            })
        })
        .collect()
}

/// The tip restores that fall on a hole: within four rows of one.
pub(crate) fn tips_on(facts: &Facts, holes: &[Hole]) -> Vec<(f32, f32)> {
    facts
        .tip_rects
        .iter()
        .copied()
        .filter(|(from, to)| {
            holes.iter().any(|h| {
                let (hole_from, hole_to) = (h.from as f32 - 4.0, h.to as f32 + 4.0);
                *from <= hole_to && *to >= hole_from
            })
        })
        .collect()
}

/// A list of y values as `a`, `a-b`, and how many more there were past [`MOST_Y`].
fn list(values: &[f32]) -> String {
    let mut sorted: Vec<f32> = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let shown: Vec<String> = sorted.iter().take(MOST_Y).map(|v| format!("{v:.0}")).collect();
    let more = sorted.len().saturating_sub(shown.len());
    if more > 0 { format!("{} (+{more} more)", shown.join(",")) } else { shown.join(",") }
}

/// A list of weak strips as `x@from-to`, and how many more there were past [`MOST_Y`].
fn weak_list(weak: &[Weak]) -> String {
    let shown: Vec<String> = weak
        .iter()
        .take(MOST_Y)
        .map(|w| if w.from == w.to { format!("{}@{}", w.x, w.from) } else { format!("{}@{}-{}", w.x, w.from, w.to) })
        .collect();
    let more = weak.len().saturating_sub(shown.len());
    if more > 0 { format!("{} (+{more} more)", shown.join(" ")) } else { shown.join(" ") }
}

/// A list of rows as runs: `a-b` for a run of them, `a` for one.
fn runs(rows: &[u32]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < rows.len() {
        let from = rows.get(i).copied().unwrap_or(0);
        let mut to = from;
        let mut j = i;
        while rows.get(j + 1).copied().is_some_and(|y| y == to + 1) {
            to = rows.get(j + 1).copied().unwrap_or(to);
            j += 1;
        }
        parts.push(if from == to { format!("{from}") } else { format!("{from}-{to}") });
        i = j + 1;
    }
    if parts.len() > MOST_Y {
        let more = parts.len() - MOST_Y;
        parts.truncate(MOST_Y);
        parts.push(format!("(+{more} more)"));
    }
    parts.join(",")
}

/// The one line a stroke writes: its stamps, its holes and where they are, the rows the stamps
/// asked for and the drawing left empty, and the y of everything that could have cut it.
pub(crate) fn report(view: &View<'_>, bounds: Bounds, stamps: &[Shape], facts: &Facts, number: u64) -> String {
    let found = holes(view, bounds);
    let weak = weak_strips(view, bounds);
    let must = must_ink(stamps, bounds);
    let missing = unlaid(view, bounds, &must);
    let on_holes = cuts_on(facts, &found);
    let tips = tips_on(facts, &found);
    let widths: Vec<String> = found.iter().map(|h| format!("{}-{}@{}", h.from, h.to, h.width)).collect();
    format!(
        "stroke check: stroke {number} bounds {}x{} at {},{}; stamps asked {} given {}; queued {}; \
         holes {} [{}]; must ink {} rows, uninked {} [{}]; cuts {} (on a hole {} [{}]); \
         tip {} restores, {} stamp overlaps (on a hole {}); clipped {} stamps worst {:.1} px; \
         commit y {}-{}; hole rows [{}]; weak {} strips [{}]",
        bounds.across(),
        bounds.rows(),
        bounds.x0,
        bounds.y0,
        facts.stamps_asked,
        facts.stamps_laid,
        facts.queued,
        found.len(),
        widths.join(" "),
        must.len(),
        missing.len(),
        runs(&missing),
        facts.cuts.len(),
        on_holes.len(),
        list(&on_holes),
        facts.tip_restores,
        facts.tip_at_risk,
        tips.len(),
        facts.clipped,
        facts.worst_clip,
        bounds.y0,
        bounds.y1,
        found.iter().map(|h| format!("{}-{}", h.from, h.to)).collect::<Vec<_>>().join(","),
        weak.len(),
        weak_list(&weak),
    )
}

/// How far past the canvas a stamp's reach goes, if it does: the widest side of it outside.
fn past_the_canvas(s: &Shape, width: u32, height: u32) -> f32 {
    let (a, b) = (s.radius, s.radius * s.roundness.clamp(0.01, 4.0));
    let (sin, cos) = s.angle.sin_cos();
    let across = ((a * cos) * (a * cos) + (b * sin) * (b * sin)).sqrt();
    let down = ((a * sin) * (a * sin) + (b * cos) * (b * cos)).sqrt();
    let (w, h) = (width as f32, height as f32);
    let past = [across - s.center_x, across - (w - s.center_x), down - s.center_y, down - (h - s.center_y)];
    past.iter().copied().filter(|p| p.is_finite()).fold(f32::MIN, f32::max).max(0.0)
}

/// The stroke that ended, kept until the frame after it is put into its layer: what the check needs
/// of it then, and what the canvas can no longer be asked once the stroke is over.
struct Pending {
    number: u64,
    shapes: Vec<Shape>,
    asked: u32,
    given: u32,
    cuts: Vec<f32>,
    clipped: u32,
    worst_clip: f32,
    tip_restores: u32,
    tip_at_risk: u32,
    tip_rects: Vec<(f32, f32)>,
    /// Set when the stroke is in its layer: the readback is due at the next frame.
    ready: bool,
}

static PENDING: std::sync::Mutex<Option<Pending>> = std::sync::Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<Pending>> {
    PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The stroke that just ended: what the check will need when the stroke is in its layer. Nothing is
/// read here, so this costs a list of stamps and nothing else.
pub(crate) fn record(canvas: &procraft_gpu::Canvas, builder: &mut procraft_engine::stroke::StrokeBuilder) {
    let mut kept = lock();
    *kept = None;
    if !canvas.stroke_check_on() {
        return;
    }
    let stamps = builder.finish();
    let shapes: Vec<Shape> = stamps.iter().map(Shape::of).collect();
    let (width, height) = canvas.size();
    let clipped: Vec<f32> = shapes.iter().map(|s| past_the_canvas(s, width, height)).filter(|p| *p > 0.0).collect();
    let (tip_restores, tip_at_risk) = canvas.tip_facts();
    *kept = Some(Pending {
        number: canvas.strokes_ended(),
        asked: u32::try_from(shapes.len()).unwrap_or(u32::MAX),
        given: canvas.stroke_stamps(),
        cuts: canvas.stroke_cuts().iter().map(|(last, next)| (last + next) * 0.5).collect(),
        clipped: u32::try_from(clipped.len()).unwrap_or(u32::MAX),
        worst_clip: clipped.iter().copied().fold(0.0, f32::max),
        tip_restores,
        tip_at_risk,
        tip_rects: canvas.tip_rects().to_vec(),
        shapes,
        ready: false,
    });
}

/// The stroke is in its layer now (the canvas's committed count changed): the readback is due at
/// the next frame, when the drawing is whole and the frame that committed it is behind us.
pub(crate) fn at_commit(_canvas: &procraft_gpu::Canvas) {
    if let Some(pending) = lock().as_mut() {
        pending.ready = true;
    }
}

/// A frame is about to be drawn: if a stroke is waiting to be checked, read the drawing over its
/// bounds and write the line. Never silent: a stroke kept and not checked says why.
pub(crate) fn next_frame(canvas: &procraft_gpu::Canvas) {
    let ready = lock().as_ref().is_some_and(|p| p.ready);
    if !ready {
        return;
    }
    let Some(pending) = lock().take() else { return };
    let number = pending.number;
    if !canvas.stroke_check_on() {
        log::info!(
            "stroke check: nothing measured for stroke {number} - its switch was turned off before it was put into its layer"
        );
        return;
    }
    let Some((x0, y0, x1, y1)) = canvas.last_stroke_bounds() else {
        log::info!("stroke check: nothing measured for stroke {number} - the canvas has no bounds for it");
        return;
    };
    let (width, height) = canvas.size();
    let Some(bounds) = Bounds::of(x0, y0, x1, y1, width, height) else {
        log::info!(
            "stroke check: nothing measured for stroke {number} - it reached {x0},{y0} to {x1},{y1}, which is empty on a {width}x{height} canvas"
        );
        return;
    };
    let Ok(pixels) = canvas.read_composite_rect(bounds.x0 as i32, bounds.y0 as i32, bounds.x1 as i32, bounds.y1 as i32)
    else {
        log::info!("stroke check: nothing measured for stroke {number} - the drawing could not be read back");
        return;
    };
    let view = View::new(&pixels, bounds.across(), bounds.x0, bounds.y0);
    let facts = Facts {
        stamps_asked: pending.asked,
        stamps_laid: pending.given,
        cuts: pending.cuts,
        clipped: pending.clipped,
        worst_clip: pending.worst_clip,
        tip_restores: pending.tip_restores,
        tip_at_risk: pending.tip_at_risk,
        tip_rects: pending.tip_rects,
        queued: canvas.queued_stamps(),
    };
    log::info!("{}", report(&view, bounds, &pending.shapes, &facts, number));
    // what the stroke's last render cut its work into, and the budget it cut them by: a stroke that
    // bands names its pieces, and what made them
    let (pieces, budget) = canvas.stroke_pieces();
    log::info!(
        "stroke pieces: {pieces} in the stroke's last render, cut by a budget of {budget} (queued {})",
        facts.queued
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 64;
    const H: u32 = 64;

    /// A canvas with a band of ink from rows 10 to 49, x 8 to 55, and `clear` rows left empty.
    fn band(clear: &[u32]) -> Vec<u8> {
        let mut rgba = vec![0u8; (W * H * 4) as usize];
        for y in 10..50 {
            if clear.contains(&y) {
                continue;
            }
            for x in 8..56 {
                let at = ((y * W + x) * 4) as usize;
                if let Some(px) = rgba.get_mut(at..at + 4) {
                    px.copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
        rgba
    }

    fn bounds() -> Bounds {
        Bounds { x0: 4, y0: 4, x1: 60, y1: 60 }
    }

    fn view_of(pixels: &[u8]) -> View<'_> {
        View::new(pixels, W, 0, 0)
    }

    /// A stamp across the band, as the Chisel Nib lays one: wide, thin, turned.
    fn chisel(center_y: f32) -> Shape {
        Shape { center_x: 32.0, center_y, radius: 26.0, roundness: 0.18, angle: 0.785, alpha: 1.0 }
    }

    #[test]
    fn a_known_hole_is_found_at_its_own_rows() {
        let pixels = band(&[30, 31]);
        assert_eq!(holes(&view_of(&pixels), bounds()), vec![Hole { from: 30, to: 31, width: 48 }]);
    }

    #[test]
    fn a_whole_stroke_has_no_holes() {
        let pixels = band(&[]);
        assert!(holes(&view_of(&pixels), bounds()).is_empty());
    }

    #[test]
    fn a_wide_hole_is_one_run_of_its_own_rows() {
        let pixels = band(&[30, 31, 32, 33]);
        assert_eq!(holes(&view_of(&pixels), bounds()), vec![Hole { from: 30, to: 33, width: 48 }]);
    }

    #[test]
    fn the_reference_names_the_rows_the_drawing_left_empty() {
        let stamps = [chisel(30.0)];
        let must = must_ink(&stamps, bounds());
        assert!(!must.is_empty());
        let whole = band(&[]);
        assert!(unlaid(&view_of(&whole), bounds(), &must).is_empty());
        let holed = band(&[30, 31]);
        assert_eq!(unlaid(&view_of(&holed), bounds(), &must), vec![30, 31]);
    }

    #[test]
    fn a_slit_a_whole_row_hides_is_named_by_its_strip() {
        // a gap 28 wide and 2 rows tall inside a band 48 wide: the row keeps 20 of its 48, which is
        // far too much for `holes` to call a hole, and all of one strip
        let mut pixels = band(&[]);
        for y in 30..32 {
            for x in 8..36 {
                let at = ((y * W + x) * 4) as usize;
                if let Some(px) = pixels.get_mut(at..at + 4) {
                    px.copy_from_slice(&[0, 0, 0, 0]);
                }
            }
        }
        let view = view_of(&pixels);
        assert!(holes(&view, bounds()).is_empty(), "the row's own count hides it");
        assert_eq!(weak_strips(&view, bounds()), vec![Weak { x: 4, from: 30, to: 31 }]);
    }

    #[test]
    fn a_lighter_band_is_weak_where_the_whole_band_is_not() {
        // the same two rows left at half the ink: every pixel of them still counts as inked, so no
        // count of pixels at or above half can see them, and the eye plainly does
        let mut pixels = band(&[]);
        for y in 30..32 {
            for x in 8..56 {
                let at = ((y * W + x) * 4) as usize;
                if let Some(px) = pixels.get_mut(at..at + 4) {
                    px.copy_from_slice(&[0, 0, 0, 128]);
                }
            }
        }
        let view = view_of(&pixels);
        assert!(holes(&view, bounds()).is_empty());
        assert_eq!(
            weak_strips(&view, bounds()),
            vec![Weak { x: 4, from: 30, to: 31 }, Weak { x: 36, from: 30, to: 31 }]
        );
        assert!(weak_strips(&view_of(&band(&[])), bounds()).is_empty());
    }

    #[test]
    fn a_band_at_four_fifths_of_the_ink_is_no_slit_and_one_at_half_is() {
        let mut pixels = band(&[]);
        for y in 30..32 {
            for x in 8..56 {
                let at = ((y * W + x) * 4) as usize;
                if let Some(px) = pixels.get_mut(at..at + 4) {
                    px.copy_from_slice(&[0, 0, 0, 204]);
                }
            }
        }
        assert!(weak_strips(&view_of(&pixels), bounds()).is_empty(), "four fifths of the ink is no slit");
        for y in 30..32 {
            for x in 8..56 {
                let at = ((y * W + x) * 4) as usize;
                if let Some(px) = pixels.get_mut(at..at + 4) {
                    px.copy_from_slice(&[0, 0, 0, 128]);
                }
            }
        }
        assert_eq!(weak_strips(&view_of(&pixels), bounds()).len(), 2, "half the ink is a slit");
    }

    #[test]
    fn an_edge_that_thins_as_it_goes_is_no_slit() {
        // the band's left edge steps in half a pixel a row: every strip it crosses carries less ink
        // row by row, and none of that is a slit
        let mut pixels = vec![0u8; (W * H * 4) as usize];
        for y in 10..50 {
            for x in (8 + (y - 10) / 2)..56 {
                let at = ((y * W + x) * 4) as usize;
                if let Some(px) = pixels.get_mut(at..at + 4) {
                    px.copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
        assert!(weak_strips(&view_of(&pixels), bounds()).is_empty());
    }

    #[test]
    fn a_cut_or_a_tip_on_a_hole_is_named_and_one_elsewhere_is_not() {
        let pixels = band(&[30, 31]);
        let found = holes(&view_of(&pixels), bounds());
        let facts = Facts { cuts: vec![31.0, 12.0], tip_rects: vec![(28.0, 40.0), (2.0, 8.0)], ..Facts::default() };
        assert_eq!(cuts_on(&facts, &found), vec![31.0]);
        assert_eq!(tips_on(&facts, &found), vec![(28.0, 40.0)]);
    }

    #[test]
    fn the_line_reads_as_the_log_will() {
        let pixels = band(&[30, 31]);
        let stamps = [chisel(30.0)];
        let facts = Facts {
            stamps_asked: 2670,
            stamps_laid: 2670,
            cuts: vec![31.0, 12.0, 44.0],
            clipped: 0,
            worst_clip: 0.0,
            tip_restores: 86,
            tip_at_risk: 58122,
            tip_rects: vec![(30.0, 33.0)],
            queued: 0,
        };
        let line = report(&view_of(&pixels), bounds(), &stamps, &facts, 7);
        println!("{line}");
        assert!(line.contains("stroke check: stroke 7 bounds"));
        assert!(line.contains("holes 1 [30-31@48]"));
        assert!(line.contains("uninked 2 [30-31]"));
        assert!(line.contains("on a hole 1 [31]"));
        assert!(line.contains("weak 2 strips"), "{line}");
    }
}
