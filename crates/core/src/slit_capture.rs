//! The pictures the «فحص الشطبة» switch keeps of a stroke that may come out slit: the frame the
//! screen showed, the stroke's own texture and the drawing beneath it, over the rect the check
//! itself reads, with a line a row saying what each holds there (its mean, its darkest, its
//! lightest, how much of it is under half, and how far it departs from its neighbours) — a band in
//! density shows as the numbers moving, not only as ink missing, and a band of extra ink shows as
//! the same numbers rising.
//!
//! One set of files a stroke, written again on each frame it is drawn, so the last kept is the
//! frame before it was put into its layer — where a slit shows. Nothing is read, written or made
//! while the switch is off, and the surface is read back only where the device lets it be.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use procraft_gpu::{Canvas, Gpu, wgpu};

/// Whether the check's switch is on: the surface asks for its pixels back only while it is, so the
/// usual drawing's surface is configured as it always was.
static CHECK_ON: AtomicBool = AtomicBool::new(false);

/// Says whether the check's switch is on (see [`Canvas::set_stroke_check`]).
pub(crate) fn set_check_on(on: bool) {
    CHECK_ON.store(on, Ordering::Relaxed);
}

/// Whether the check's switch is on.
pub(crate) fn check_on() -> bool {
    CHECK_ON.load(Ordering::Relaxed)
}

/// A row whose mean is this much over the rows beside it is a band of extra ink (`BAND` in the
/// rows' file), not ink missing: recorded as a lead, never as a cause on its own.
const BAND: f32 = 1.3;
/// How many rows either side of a row count as its neighbours.
const NEIGHBOURS: usize = 16;

/// Keeps this frame's pictures of stroke `number`, the one being drawn: the composite (the check's
/// own source) and the stroke's texture over the stroke's bounds at the same size and coordinates,
/// the screen's whole frame, and the rows' numbers.
pub(crate) fn keep(canvas: &Canvas, gpu: &Gpu, surface: Option<&wgpu::Texture>, size: (u32, u32), number: u64) {
    if !canvas.stroke_check_on() || !canvas.stroke_open() {
        return;
    }
    let Some((x0, y0, x1, y1)) = canvas.open_stroke_bounds() else { return };
    let Some(dir) = crate::app_log::files_dir() else { return };
    let at = |what: &str| dir.join(format!("slit-{number}-{what}"));
    let (width, height) = canvas.size();
    let (x0, y0) = (x0.clamp(0, width as i32), y0.clamp(0, height as i32));
    let (x1, y1) = (x1.clamp(0, width as i32), y1.clamp(0, height as i32));
    let across = (x1 - x0).max(0) as u32;
    let down = (y1 - y0).max(0) as u32;
    if across == 0 || down == 0 {
        return;
    }
    // the screen's own frame: the surface can be read back only where the device lets it, and the
    // rows' file says when it couldn't
    let surface_note = match surface.map(|texture| procraft_gpu::read_texture(gpu, texture, size.0, size.1)) {
        Some(Ok(pixels)) => match png(&at("surface.png"), size.0, size.1, &pixels) {
            Ok(()) => "kept, the whole window".to_owned(),
            Err(e) => format!("not written: {e}"),
        },
        Some(Err(e)) => format!("not read: {e:?}"),
        None => "not read: this frame has no surface to read".to_owned(),
    };
    // the check's own source, over the rect it reads
    let composite = canvas
        .read_composite_rect(x0, y0, x1, y1)
        .ok()
        .filter(|pixels| pixels.len() == across as usize * down as usize * 4)
        .and_then(|pixels| png(&at("composite.png"), across, down, &pixels).ok().map(|()| pixels));
    // the stroke's own texture, cut to the same rect and the same coordinates
    let stroke = canvas.read_stroke(gpu).ok().and_then(|whole| {
        if whole.len() != width as usize * height as usize * 4 {
            return None;
        }
        let cut = cut(&whole, width, x0, y0, across, down);
        png(&at("stroke.png"), across, down, &cut).ok().map(|()| cut)
    });
    let (restores, at_risk) = canvas.tip_facts();
    let tip = canvas.tip_rect();
    let mut rows = format!(
        "stroke {number}\nthe rect the check reads: {x0},{y0} to {x1},{y1} ({across}x{down})\n\
         tip {tip:?}, tip restores {restores}, at risk {at_risk}\nstamps laid {}\n\
         canvas {width}x{height}, window {size:?}\nsurface: {surface_note}\n\
         \n# y, composite mean/darkest/lightest/under half, stroke mean/darkest/lightest/under half\n",
        canvas.stroke_stamps(),
    );
    match composite.as_ref().zip(stroke.as_ref()) {
        Some((composite, stroke)) => {
            let line = |pixels: &[u8], y: usize| {
                let row = &pixels[y * across as usize * 4..(y + 1) * across as usize * 4];
                let values: Vec<u8> = row.chunks(4).map(|p| p[3]).collect();
                let sum: u32 = values.iter().map(|&v| u32::from(v)).sum();
                let mean = sum.checked_div(across).unwrap_or(0);
                let darkest = values.iter().copied().min().unwrap_or(0);
                let lightest = values.iter().copied().max().unwrap_or(0);
                let under = values.iter().filter(|&&v| v < 128).count();
                format!("{mean:3} {darkest:3} {lightest:3} {under:4}")
            };
            let means: Vec<f32> = (0..down as usize)
                .map(|y| {
                    let row = &composite[y * across as usize * 4..(y + 1) * across as usize * 4];
                    let sum: u32 = row.chunks(4).map(|p| u32::from(p[3])).sum();
                    sum as f32 / across as f32
                })
                .collect();
            for y in 0..down as usize {
                let low = y.saturating_sub(NEIGHBOURS);
                let high = (y + NEIGHBOURS + 1).min(down as usize);
                let beside: Vec<f32> =
                    (low..high).filter(|&k| k != y).map(|k| means[k]).collect();
                let around = if beside.is_empty() {
                    means[y]
                } else {
                    beside.iter().sum::<f32>() / beside.len() as f32
                };
                let band = if around > 0.0 && means[y] >= around * BAND { " band" } else { "" };
                rows.push_str(&format!("{y:5} {} | {}{band}\n", line(composite, y), line(stroke, y)));
            }
        }
        None => rows.push_str("one of the two was not read: no rows\n"),
    }
    if let Err(e) = std::fs::write(at("rows.txt"), rows) {
        log::warn!("slit check: stroke {number}'s rows were not written: {e}");
    }
}

/// `pixels` (RGBA8, `width` across) cut to `across` × `down` from `x0`,`y0`.
fn cut(pixels: &[u8], width: u32, x0: i32, y0: i32, across: u32, down: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(across as usize * down as usize * 4);
    for y in 0..down {
        let start = ((y0 as u32 + y) as usize * width as usize + x0 as usize) * 4;
        out.extend_from_slice(&pixels[start..start + across as usize * 4]);
    }
    out
}

/// Writes `pixels` (RGBA8, `width` × `height`) as a PNG at `path`.
fn png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> std::io::Result<()> {
    if pixels.len() != width as usize * height as usize * 4 {
        return Err(std::io::Error::other(format!("{} bytes for {width}x{height}", pixels.len())));
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(other)?;
    writer.write_image_data(pixels).map_err(other)?;
    Ok(())
}

fn other(e: png::EncodingError) -> std::io::Error {
    std::io::Error::other(e.to_string())
}
