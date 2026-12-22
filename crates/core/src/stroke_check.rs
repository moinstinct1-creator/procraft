//! What a stroke's own ink looks like when it ends, for the measurement switch: the rows where
//! the ink is cut across, the rows the layer did not keep, and the rows the stamps say must be
//! inked. One line a stroke, in the log, and nothing to the Gallery.
//!
//! Every question a stroke that bands raises is answered here, so that a stroke which comes out
//! wrong names its own cause instead of needing a picture of it: whether rows are missing at all
//! (and where), whether they sit on a cut between pieces, whether a stamp's reach went past the
//! texture it was laid in, whether the layer kept what the stroke texture had, and whether the
//! stamps themselves asked for those rows.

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
    pub(crate) fn of(stamp: &procraft_engine::stroke::Stamp) -> Shape {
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

/// A run of rows where the ink is cut across: its first and last row (both counted), and the
/// widest gap the ink leaves in a row of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hole {
    pub from: u32,
    pub to: u32,
    pub width: u32,
}

/// What the canvas knows of the stroke that just ended, besides its pixels.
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
    /// Times the stroke's tip was put back, and stamps laid for real that the putting back met.
    pub tip_restores: u32,
    pub tip_at_risk: u32,
    /// Stamps still queued when the check ran: not drawn yet, so not missing.
    pub queued: u32,
}

/// The pixels of row `y` of `rgba` (`width` pixels wide, premultiplied RGBA), between `x0` and `x1`.
fn row_of(rgba: &[u8], width: u32, x0: u32, x1: u32, y: u32) -> Option<&[u8]> {
    let start = (y as usize).checked_mul(width as usize)?.checked_add(x0 as usize)?;
    let end = (y as usize).checked_mul(width as usize)?.checked_add(x1 as usize)?;
    rgba.get(start.checked_mul(4)?..end.checked_mul(4)?)
}

/// How many pixels of `row` are inked: alpha at or above half.
fn inked(row: &[u8]) -> u32 {
    u32::try_from(row.chunks_exact(4).filter(|p| p.get(3).is_some_and(|&a| a >= 128)).count()).unwrap_or(u32::MAX)
}

/// How wide the gap in row `y` is: the clear pixels between the ink's left and right edges, taken
/// from the rows just above and below it (a row that is clear from edge to edge still has an edge).
fn gap_width(rgba: &[u8], width: u32, bounds: Bounds, y: u32, above: u32, below: u32) -> u32 {
    let span = |row: u32| -> Option<(u32, u32)> {
        let row = row_of(rgba, width, bounds.x0, bounds.x1, row)?;
        let mut first: Option<u32> = None;
        let mut last: Option<u32> = None;
        for (i, p) in row.chunks_exact(4).enumerate() {
            if p.get(3).is_some_and(|&a| a >= 128) {
                let x = bounds.x0.saturating_add(u32::try_from(i).unwrap_or(0));
                first.get_or_insert(x);
                last = Some(x);
            }
        }
        Some((first?, last?))
    };
    let Some((lo, hi)) = span(above).or_else(|| span(below)) else { return 0 };
    let Some(row) = row_of(rgba, width, bounds.x0, bounds.x1, y) else { return 0 };
    let clear = row
        .chunks_exact(4)
        .enumerate()
        .filter(|(i, p)| {
            let x = bounds.x0.saturating_add(u32::try_from(*i).unwrap_or(0));
            x >= lo && x <= hi && !p.get(3).is_some_and(|&a| a >= 128)
        })
        .count();
    u32::try_from(clear).unwrap_or(u32::MAX)
}

/// The rows of `rgba` inside `bounds` where the ink is cut across: a run of rows whose inked
/// pixels fall under a fifth of the fullest row within eight rows of them, where that row has at
/// least eight inked pixels. Rows outside the ink (before it starts, after it ends) are not holes.
pub(crate) fn holes(rgba: &[u8], width: u32, bounds: Bounds) -> Vec<Hole> {
    let mut counts = Vec::with_capacity(bounds.rows() as usize);
    for y in bounds.y0..bounds.y1 {
        match row_of(rgba, width, bounds.x0, bounds.x1, y) {
            Some(row) => counts.push(inked(row)),
            None => counts.push(0),
        }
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
        // ink above it and below it: rows past the stroke's start or its end are not holes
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
        let below = bounds.y0
            .saturating_add(u32::try_from((to + 1).min(cut.len().saturating_sub(1))).unwrap_or(0));
        let width_of = gap_width(rgba, width, bounds, y, above, below);
        out.push(Hole {
            from: bounds.y0.saturating_add(u32::try_from(from).unwrap_or(0)),
            to: bounds.y0.saturating_add(u32::try_from(to).unwrap_or(0)),
            width: width_of,
        });
        i = to + 1;
    }
    out
}

/// The rows of `bounds` where `rgba` has ink and `kept` has none: what a stroke texture had and
/// the canvas it went into did not keep.
pub(crate) fn dropped_rows(rgba: &[u8], kept: &[u8], width: u32, bounds: Bounds) -> Vec<u32> {
    let mut out = Vec::new();
    for y in bounds.y0..bounds.y1 {
        let (Some(had), Some(has)) = (
            row_of(rgba, width, bounds.x0, bounds.x1, y),
            row_of(kept, width, bounds.x0, bounds.x1, y),
        ) else {
            continue;
        };
        if inked(had) >= 8 && inked(has) == 0 {
            out.push(y);
        }
    }
    out
}

/// The rows of `bounds` that a stamp must ink: its drawn ellipse (half its width one way, half its
/// width times its roundness the other, turned by its angle) covers the middle half of the row.
/// A reference that cannot drop rows, to compare the renderer's against.
pub(crate) fn must_ink(stamps: &[Shape], bounds: Bounds) -> Vec<u32> {
    let mut out = Vec::new();
    for y in bounds.y0..bounds.y1 {
        let at = f32::from(i16::try_from(y).unwrap_or(i16::MAX)) + 0.5;
        let reached = stamps.iter().any(|s| {
            if !(s.alpha > 0.2) || !s.radius.is_finite() || s.radius <= 0.0 {
                return false;
            }
            let (a, b) = (s.radius, s.radius * s.roundness.clamp(0.01, 4.0));
            let (sin, cos) = s.angle.sin_cos();
            // how far the ellipse reaches up and down the canvas from its middle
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

/// The rows of `must_ink` that have no ink in `rgba`: what the stamps asked for and the renderer
/// did not lay.
pub(crate) fn unlaid(rgba: &[u8], width: u32, bounds: Bounds, must: &[u32]) -> Vec<u32> {
    must.iter()
        .copied()
        .filter(|&y| row_of(rgba, width, bounds.x0, bounds.x1, y).is_some_and(|row| inked(row) == 0))
        .collect()
}

/// The cuts a stroke was laid in that fall on a hole: within four rows of one. The cuts are the
/// ones that matter only there, and a stroke is cut many times a frame while its queue waits, so
/// the whole list would say nothing.
pub(crate) fn cuts_on(facts: &Facts, holes: &[Hole]) -> Vec<f32> {
    facts
        .cuts
        .iter()
        .copied()
        .filter(|cut| {
            holes.iter().any(|h| {
                let from = f32::from(i16::try_from(h.from).unwrap_or(0)) - 4.0;
                let to = f32::from(i16::try_from(h.to).unwrap_or(0)) + 4.0;
                *cut >= from && *cut <= to
            })
        })
        .collect()
}

/// The list of numbers a hole's rows are, as `a-b` (one row says `a`).
fn runs(rows: &[u32]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < rows.len() {
        let from = rows.get(i).copied().unwrap_or(0);
        let mut to = from;
        let mut j = i;
        while rows.get(j + 1).copied().is_some_and(|y| y == to + 1) {
            to = y_of(rows, j + 1);
            j += 1;
        }
        parts.push(if from == to { format!("{from}") } else { format!("{from}-{to}") });
        i = j + 1;
    }
    parts.join(",")
}

fn y_of(rows: &[u32], at: usize) -> u32 {
    rows.get(at).copied().unwrap_or(0)
}

/// The one line a stroke writes: its stamps and samples, its holes and where they are, the rows
/// the layer dropped, the rows the stamps asked for, the cuts that fall on a hole, and the tip.
pub(crate) fn report(
    rgba: &[u8],
    kept: &[u8],
    width: u32,
    bounds: Bounds,
    stamps: &[Shape],
    facts: &Facts,
    canvas_number: u64,
) -> String {
    let found = holes(rgba, width, bounds);
    let dropped = dropped_rows(rgba, kept, width, bounds);
    let must = must_ink(stamps, bounds);
    let missing = unlaid(rgba, width, bounds, &must);
    let on_holes = cuts_on(facts, &found);
    let hole_rows: Vec<u32> = found.iter().flat_map(|h| [h.from, h.to]).collect();
    let widths: Vec<String> = found.iter().map(|h| format!("{}-{}@{}", h.from, h.to, h.width)).collect();
    format!(
        "stroke check: stroke {} bounds {}x{} at {},{}; stamps asked {} given {}; queued {}; holes {} [{}]; \
         dropped rows {} [{}]; must ink {} rows, unlaid {} [{}]; cuts {} (on a hole {} [{}]); \
         clipped {} stamps worst {:.1} px; tip {} restores, {} stamp overlaps; holes {}",
        canvas_number,
        bounds.across(),
        bounds.rows(),
        bounds.x0,
        bounds.y0,
        facts.stamps_asked,
        facts.stamps_laid,
        facts.queued,
        found.len(),
        widths.join(" "),
        dropped.len(),
        runs(&dropped),
        must.len(),
        missing.len(),
        runs(&missing),
        facts.cuts.len(),
        on_holes.len(),
        on_holes.iter().map(|c| format!("{c:.1}")).collect::<Vec<_>>().join(","),
        facts.clipped,
        facts.worst_clip,
        facts.tip_restores,
        facts.tip_at_risk,
        runs(&hole_rows),
    )
}

/// How far past the canvas a stamp's reach goes, if it does: the widest side of it outside.
fn past_the_canvas(s: &Shape, width: u32, height: u32) -> f32 {
    let (a, b) = (s.radius, s.radius * s.roundness.clamp(0.01, 4.0));
    let (sin, cos) = s.angle.sin_cos();
    let across = ((a * cos) * (a * cos) + (b * sin) * (b * sin)).sqrt();
    let down = ((a * sin) * (a * sin) + (b * cos) * (b * cos)).sqrt();
    let (w, h) = (width as f32, height as f32);
    let past = [
        across - s.center_x,
        across - (w - s.center_x),
        down - s.center_y,
        down - (h - s.center_y),
    ];
    past.iter().copied().filter(|p| p.is_finite()).fold(f32::MIN, f32::max).max(0.0)
}

/// The stroke that just ended, checked and written to the log: one readback of its own ink and of
/// the canvas it went into, and the canvas's account of how it was laid (the measurement switch's).
/// The stroke that ended, kept until the frame that puts it into its layer: what the check needs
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
}

static PENDING: std::sync::Mutex<Option<Pending>> = std::sync::Mutex::new(None);

/// The stroke that just ended: what the check will need when the stroke is in its layer. Nothing is
/// read here, so this costs a list of stamps and nothing else.
pub(crate) fn record(canvas: &procraft_gpu::Canvas, builder: &mut procraft_engine::stroke::StrokeBuilder) {
    let mut kept = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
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
        shapes,
    });
}

/// The stroke is in its layer now (the canvas's committed count changed): read its own ink back and
/// write the line. Never silent: a stroke kept and not checked says why.
pub(crate) fn at_commit(canvas: &procraft_gpu::Canvas) {
    let Some(pending) = PENDING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() else {
        return;
    };
    let number = pending.number;
    if !canvas.stroke_check_on() {
        log::info!("stroke check: nothing measured for stroke {number} - its switch was turned off before it was put into its layer");
        return;
    }
    let Some((x0, y0, x1, y1)) = canvas.last_stroke_bounds() else {
        log::info!("stroke check: nothing measured for stroke {number} - the canvas has no bounds for it");
        return;
    };
    let (width, height) = canvas.size();
    let Some(bounds) = Bounds::of(x0, y0, x1, y1, width, height) else {
        log::info!("stroke check: nothing measured for stroke {number} - it reached {x0},{y0} to {x1},{y1}, which is empty on a {width}x{height} canvas");
        return;
    };
    let (Ok(stroke), Ok(kept)) = (canvas.read_stroke_own(), canvas.read_composite_own()) else {
        log::info!("stroke check: nothing measured for stroke {number} - its ink could not be read back");
        return;
    };
    let facts = Facts {
        stamps_asked: pending.asked,
        stamps_laid: pending.given,
        cuts: pending.cuts,
        clipped: pending.clipped,
        worst_clip: pending.worst_clip,
        tip_restores: pending.tip_restores,
        tip_at_risk: pending.tip_at_risk,
        queued: canvas.queued_stamps(),
    };
    log::info!("{}", report(&stroke, &kept, width, bounds, &pending.shapes, &facts, number));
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

    /// A stamp across the band, as the Chisel Nib lays one: wide, thin, turned.
    fn chisel(center_y: f32) -> Shape {
        Shape { center_x: 32.0, center_y, radius: 26.0, roundness: 0.18, angle: 0.785, alpha: 1.0 }
    }

    #[test]
    fn a_known_hole_is_found_at_its_own_rows() {
        let rgba = band(&[30, 31]);
        let found = holes(&rgba, W, bounds());
        println!("holes: {found:?}");
        assert_eq!(found, vec![Hole { from: 30, to: 31, width: 48 }]);
    }

    #[test]
    fn a_whole_stroke_has_no_holes() {
        assert!(holes(&band(&[]), W, bounds()).is_empty());
    }

    #[test]
    fn a_wide_hole_is_one_run_of_its_own_rows() {
        assert_eq!(holes(&band(&[30, 31, 32, 33]), W, bounds()), vec![Hole { from: 30, to: 33, width: 48 }]);
    }

    #[test]
    fn the_layer_dropping_rows_is_found() {
        let stroke = band(&[]);
        let kept = band(&[40, 41, 42]);
        let dropped = dropped_rows(&stroke, &kept, W, bounds());
        println!("dropped rows: {dropped:?}");
        assert_eq!(dropped, vec![40, 41, 42]);
    }

    #[test]
    fn the_reference_says_which_rows_must_be_inked() {
        let stamps = [chisel(30.0)];
        let must = must_ink(&stamps, bounds());
        println!("must ink: {} rows, {} to {}", must.len(), must.first().copied().unwrap_or(0), must.last().copied().unwrap_or(0));
        assert!(!must.is_empty());
        // the band covers them all, so nothing is unlaid
        assert!(unlaid(&band(&[]), W, bounds(), &must).is_empty());
        // with the hole punched, the reference names exactly the hole's rows
        let missing = unlaid(&band(&[30, 31]), W, bounds(), &must);
        println!("unlaid with the hole: {missing:?}");
        assert_eq!(missing, vec![30, 31]);
    }

    #[test]
    fn a_cut_on_a_hole_is_named_and_one_elsewhere_is_not() {
        let rgba = band(&[30, 31]);
        let found = holes(&rgba, W, bounds());
        let facts = Facts { cuts: vec![31.0, 12.0], ..Facts::default() };
        let on = cuts_on(&facts, &found);
        println!("cuts: {:?} on a hole: {on:?}", facts.cuts);
        assert_eq!(on, vec![31.0]);
    }

    #[test]
    fn the_line_reads_as_the_log_will() {
        let stroke = band(&[30, 31]);
        let kept = band(&[40, 41, 42]);
        let stamps = [chisel(30.0)];
        let facts = Facts {
            stamps_asked: 2340,
            stamps_laid: 2340,
            cuts: vec![31.0, 12.0, 44.0],
            clipped: 0,
            worst_clip: 0.0,
            tip_restores: 74,
            tip_at_risk: 0,
            queued: 0,
        };
        let line = report(&stroke, &kept, W, bounds(), &stamps, &facts, 7);
        println!("{line}");
        assert!(line.contains("stroke 7 bounds"));
        assert!(line.contains("holes 1 [30-31@48]"));
        assert!(line.contains("dropped rows 3 [40-42]"));
    }
}
