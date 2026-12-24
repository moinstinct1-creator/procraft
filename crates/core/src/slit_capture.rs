//! The pictures the «فحص الشطبة» switch keeps of a stroke that may come out slit: the frame the
//! screen showed, the stroke's own texture, the drawing beneath it, and the rects that name where —
//! all of the one frame, written as PNG beside the log, so a stroke that comes out wrong can be
//! looked at, not only read. Nothing is read, written or made while the switch is off.

use std::path::Path;

use procraft_gpu::{Canvas, Gpu, wgpu};

/// Keeps this frame's pictures of stroke `number`, the one being drawn: the screen's own frame, the
/// stroke's texture, the composite, and the rects (the tip's, what the frame drew into, where the
/// stroke reaches, the canvas). One set of files a stroke, written again on each frame it is drawn,
/// so the last kept is the frame before it was put into its layer — where a slit shows.
pub(crate) fn keep(canvas: &Canvas, gpu: &Gpu, surface: Option<&wgpu::Texture>, size: (u32, u32), number: u64) {
    if !canvas.stroke_check_on() {
        return;
    }
    // a tip drawn over the open stroke: the save and restore a brush that leaves slits is suspected of
    let Some(tip) = canvas.tip_rect() else { return };
    let Some(dir) = crate::app_log::files_dir() else { return };
    let at = |what: &str| dir.join(format!("slit-{number}-{what}"));
    let (width, height) = canvas.size();
    // the screen's own frame: the surface can be read back only where the device lets it, and the
    // rects file says when it couldn't
    let surface_note = match surface.map(|texture| procraft_gpu::read_texture(gpu, texture, size.0, size.1)) {
        Some(Ok(pixels)) => match png(&at("surface.png"), size.0, size.1, &pixels) {
            Ok(()) => "kept".to_owned(),
            Err(e) => format!("not written: {e}"),
        },
        Some(Err(e)) => format!("not read: {e:?}"),
        None => "not read: this frame has no surface to read".to_owned(),
    };
    let stroke_note = match canvas.read_stroke(gpu) {
        Ok(pixels) => match png(&at("stroke.png"), width, height, &pixels) {
            Ok(()) => "kept".to_owned(),
            Err(e) => format!("not written: {e}"),
        },
        Err(e) => format!("not read: {e:?}"),
    };
    let composite_note = match canvas.read_composite(gpu) {
        Ok(pixels) => match png(&at("composite.png"), width, height, &pixels) {
            Ok(()) => "kept".to_owned(),
            Err(e) => format!("not written: {e}"),
        },
        Err(e) => format!("not read: {e:?}"),
    };
    let bounds = canvas.last_stroke_bounds();
    let rects = format!(
        "stroke {number}\ntip {tip:?}\ndirty {:?}\nstroke bounds {bounds:?}\ncanvas {width}x{height}\n\
         surface {size:?}: {surface_note}\nstroke: {stroke_note}\ncomposite: {composite_note}\n",
        canvas.dirty_rect(),
    );
    if let Err(e) = std::fs::write(at("rects.txt"), rects) {
        log::warn!("slit check: stroke {number}'s rects were not written: {e}");
    }
}

/// Writes `pixels` (RGBA8, `width` × `height`) as a PNG at `path`.
fn png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> std::io::Result<()> {
    if pixels.len() != width as usize * height as usize * 4 {
        return Err(std::io::Error::other(format!(
            "{} bytes for {width}x{height}",
            pixels.len()
        )));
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
