//! Cropping and resizing the canvas. The canvas is made again at its new size with every layer
//! resampled; the canvas from before is kept, history and all, and undoing past the new canvas's
//! first step puts it back.

use procraft_engine::crop::{Crop, crop, resample};
use procraft_engine::geom::{Affine, Vec2};
use procraft_engine::view::View;
use procraft_gpu::{Canvas, Gpu};

use crate::i18n::spoken;

use crate::layers::CANVAS_LAYERS;
use crate::{CanvasSession, State};

/// Whether `view` shows any of the canvas `size` in `window`: a canvas out of the window's reach
/// opens onto nothing, which no kept view should do.
pub(crate) fn shows_canvas(view: &View, size: (u32, u32), window: (u32, u32)) -> bool {
    let m = view.to_screen();
    let (w, h) = (size.0 as f32, size.1 as f32);
    let corners = [Vec2::new(0.0, 0.0), Vec2::new(w, 0.0), Vec2::new(0.0, h), Vec2::new(w, h)];
    let (mut min, mut max) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
    for c in corners {
        let p = m.apply(c);
        min = Vec2::new(min.x.min(p.x), min.y.min(p.y));
        max = Vec2::new(max.x.max(p.x), max.y.max(p.y));
    }
    max.x > 0.0 && min.x < window.0.max(1) as f32 && max.y > 0.0 && min.y < window.1.max(1) as f32
}

/// The view `view` carried across `crop`, onto the canvas the crop makes, or (`back`) back onto the
/// one it came from: the canvas point at the screen's middle mapped with the crop, the zoom scaled
/// by how much the crop scaled the picture, turned as it was. None where that can't be made, or
/// where it would leave the canvas out of the window's reach (the whole canvas is fitted then).
pub(crate) fn carried_view(
    view: &View,
    crop: &Crop,
    back: bool,
    window: (u32, u32),
    canvas: (u32, u32),
) -> Option<View> {
    let scale = crop.to_old.scale_factor();
    let (map, zoom, size) = if back {
        (crop.to_old, view.zoom() / scale, canvas)
    } else {
        (crop.to_old.inverse()?, view.zoom() * scale, (crop.width, crop.height))
    };
    if !(zoom.is_finite() && zoom > 0.0) {
        return None;
    }
    let middle = Vec2::new(window.0.max(1) as f32 / 2.0, window.1.max(1) as f32 / 2.0);
    let carried = View::centred(map.apply(view.screen_to_canvas(middle)?), zoom, view.rotation(), window)?;
    shows_canvas(&carried, size, window).then_some(carried)
}

/// How long the canvas takes to shrink into place as crop begins.
const CROP_SHRINK_SECONDS: f32 = 0.3;
/// How far the crop screen's view may be shrunk from the fit, and how far enlarged: room round the
/// artwork to work in, and near enough to place an edge.
const CROP_VIEW_LEAST: f32 = 0.25;
const CROP_VIEW_MOST: f32 = 8.0;
/// How much of the artwork stays inside the window however far the view is dragged: a pinch always
/// finds it again.
const CROP_KEEP: f32 = 24.0;

/// The view with the artwork kept from being dragged right out of the window: at least
/// [`CROP_KEEP`] points of it stay inside.
fn kept_in_window(view: Affine, doc: (u32, u32), window: (u32, u32)) -> Affine {
    let (w, h) = (doc.0 as f32, doc.1 as f32);
    let (ww, wh) = (window.0 as f32, window.1 as f32);
    let corners = [
        view.apply(Vec2::new(0.0, 0.0)),
        view.apply(Vec2::new(w, 0.0)),
        view.apply(Vec2::new(w, h)),
        view.apply(Vec2::new(0.0, h)),
    ];
    let xs = corners.map(|p| p.x);
    let ys = corners.map(|p| p.y);
    let (left, right) =
        (xs.iter().copied().fold(f32::INFINITY, f32::min), xs.iter().copied().fold(f32::NEG_INFINITY, f32::max));
    let (top, bottom) =
        (ys.iter().copied().fold(f32::INFINITY, f32::min), ys.iter().copied().fold(f32::NEG_INFINITY, f32::max));
    let keep = CROP_KEEP.min(ww / 4.0).min(wh / 4.0);
    let mut dx = 0.0;
    let mut dy = 0.0;
    if right < keep {
        dx = keep - right;
    } else if left > ww - keep {
        dx = ww - keep - left;
    }
    if bottom < keep {
        dy = keep - bottom;
    } else if top > wh - keep {
        dy = wh - keep - top;
    }
    if dx == 0.0 && dy == 0.0 { view } else { view.then(Affine::translate(Vec2::new(dx, dy))) }
}

/// What the apps tell when the GPU's device is lost (see [`CanvasSession::take_failure`]).
#[allow(non_snake_case)]
fn LOST_SAID() -> &'static str {
    spoken(
        "The graphics stopped working. Go back to the gallery and open the artwork again: it comes back as last saved.",
    )
}

/// What the apps tell when a smudge stroke couldn't be begun, or couldn't go on.
#[allow(non_snake_case)]
fn SMUDGE_SAID() -> &'static str {
    crate::i18n::spoken("There isn't enough graphics memory to smudge on this canvas.")
}

/// What the apps tell when a crop couldn't be made.
fn crop_failure_said(e: &procraft_gpu::GpuError) -> String {
    match e {
        procraft_gpu::GpuError::Lost => LOST_SAID(),
        _ => spoken("The canvas couldn't be cropped, most likely for lack of graphics memory. Nothing was changed."),
    }
    .to_owned()
}

/// How a crop's new canvas takes the layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Across {
    /// Copied (moved by whole pixels) or resampled on the GPU, as many as its textures' budget
    /// holds; the rest worked out on the CPU and kept compressed.
    Gpu,
    /// Every one read back, worked out on the CPU and kept compressed until needed: no GPU work
    /// of the crop's own, and no layer's texture made at once.
    Compressed,
}

/// The canvas cropped as `c` says from `old` (`sw` × `sh`), its layers `ids` taken `across` so;
/// `doc` is the document cropped, `budget` its textures' budget.
#[allow(clippy::too_many_arguments)]
fn cropped(
    gpu: &Gpu,
    old: &Canvas,
    doc: &procraft_engine::document::Document,
    ids: &[procraft_engine::document::LayerId],
    c: &procraft_engine::crop::Crop,
    (sw, sh): (u32, u32),
    budget: u64,
    across: Across,
) -> Result<Box<Canvas>, procraft_gpu::GpuError> {
    #[cfg(test)]
    let started = std::time::Instant::now();
    #[cfg(test)]
    let mut on_the_gpu = 0usize;
    #[cfg(test)]
    let mut on_the_cpu = 0usize;
    let mut canvas = Box::new(Canvas::unfilled(gpu, doc)?);
    canvas.set_resident_budget(budget);
    for &id in ids {
        let m = c.to_old;
        let room = across == Across::Gpu && canvas.has_room();
        let on_gpu = room
            && match c.whole_pixels() {
                Some(offset) => canvas.copy_layer_from(gpu, old, id, offset),
                None => canvas.resample_layer_from(gpu, old, id, [m.a, m.b, m.c, m.d, m.e, m.f]),
            };
        if on_gpu {
            #[cfg(test)]
            {
                on_the_gpu += 1;
            }
        } else {
            #[cfg(test)]
            {
                on_the_cpu += 1;
            }
            let pixels = resample(&old.read_layer(gpu, id)?, sw, sh, c);
            // past what fits, kept compressed until needed
            if room {
                canvas.upload_layer(gpu, id, &pixels)?;
            } else {
                canvas.park_pixels(id, &pixels)?;
            }
        }
    }
    canvas.fill_rest(gpu, doc);
    #[cfg(test)]
    tests::fail_here(gpu, across);
    #[cfg(test)]
    println!(
        "cropped {}x{}: {} layers ({on_the_gpu} on the gpu, {on_the_cpu} on the cpu, {across:?}), {} ms",
        c.width,
        c.height,
        ids.len(),
        started.elapsed().as_millis()
    );
    Ok(canvas)
}

impl State {
    /// Whether redoing would put an undone crop back: only while nothing new was done since.
    pub(crate) fn crop_redo_ready(&self) -> bool {
        match (&self.crop_redo, &self.canvas) {
            (Some((_, _, steps, _)), Some(c)) => !c.can_redo() && c.steps_made() == *steps,
            _ => false,
        }
    }
}

#[uniffi::export]
impl CanvasSession {
    /// Crops and resizes the canvas, as one undo step: keeps the rectangle `x, y, width, height`
    /// (canvas pixels; it may reach past the edges) turned by `angle` radians about its middle.
    /// With `resample`, what is kept is scaled to `new_width` × `new_height` pixels; otherwise the
    /// canvas is the rectangle's size. False if the canvas isn't shown yet, or if the GPU couldn't
    /// make the new canvas (out of memory, its device lost): the canvas is then left as it was,
    /// and [`CanvasSession::take_failure`] says why.
    #[allow(clippy::too_many_arguments)]
    pub fn crop_canvas(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        angle: f32,
        resample_to: bool,
        new_width: u32,
        new_height: u32,
    ) -> bool {
        self.text_end(true);
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        st.finish_stroke();
        st.settle();
        if st.canvas.is_none() || st.gpu.is_none() {
            return false;
        }
        let c = crop([x, y, width, height], angle, resample_to.then_some((new_width, new_height)));
        self.apply_crop(st, c)
    }

    /// Turns the whole canvas a quarter turn: the picture and every layer's pixels with it, the
    /// canvas's sides swapped (a portrait canvas becomes a landscape one). One undo step, as a crop
    /// is. The crop frame's coordinates are the canvas's own, so the app makes a new one after this.
    /// False where the canvas isn't shown yet, or the GPU couldn't make the new canvas: the canvas
    /// is then left as it was, and [`CanvasSession::take_failure`] says why.
    pub fn rotate_canvas(&self, clockwise: bool) -> bool {
        self.text_end(true);
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        st.finish_stroke();
        st.settle();
        if st.canvas.is_none() || st.gpu.is_none() {
            return false;
        }
        let (w, h) = (st.doc.width(), st.doc.height());
        if w == 0 || h == 0 {
            return false;
        }
        let (fw, fh) = (h as f32, w as f32);
        // a new pixel, about the new canvas's middle, turned onto the old canvas's middle: a
        // quarter turn clockwise takes the old bottom left to the new top left
        let turn = if clockwise { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 };
        let to_old = Affine::translate(Vec2::new(-fw / 2.0, -fh / 2.0))
            .then(Affine::rotate(turn))
            .then(Affine::translate(Vec2::new(w as f32 / 2.0, h as f32 / 2.0)));
        self.apply_crop(st, Crop { width: h, height: w, to_old })
    }
}

impl CanvasSession {
    /// Makes the canvas `width` × `height` pixels, `to_old` mapping a new pixel to the one it came
    /// from: one undo step, as a crop is, and what the plugin's artwork is told as it happens. False
    /// where the canvas isn't shown yet, or the GPU couldn't make the new canvas.
    pub(crate) fn resize_canvas_to(&self, width: u32, height: u32, to_old: Affine) -> bool {
        self.text_end(true);
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        st.finish_stroke();
        st.settle();
        if st.canvas.is_none() || st.gpu.is_none() || width == 0 || height == 0 {
            return false;
        }
        self.apply_crop(st, Crop { width, height, to_old })
    }

    /// Keeps the canvas `c` makes, as one undo step: the document, every layer's pixels, and the
    /// view, which stays where it was on the screen.
    fn apply_crop(&self, st: &mut State, c: Crop) -> bool {
        let (sw, sh) = (st.doc.width(), st.doc.height());
        let mut doc = st.doc.cropped(&c);
        // plugins' layers' items moved with their pixels (those whose plugin can't move them become
        // ordinary layers); undoing the crop brings back the document as it was
        if let Some(to_new) = c.to_old.inverse() {
            st.move_all_items(to_new, &mut doc);
        } else {
            let plugin_layers: Vec<_> = doc.layers().iter().filter(|l| l.plugin.is_some()).map(|l| l.id).collect();
            for id in plugin_layers {
                doc.rasterize(id);
            }
        }
        let (Some(old), Some(gpu)) = (st.canvas.as_mut(), st.gpu.as_ref()) else { return false };
        let ids: Vec<_> = st.doc.pixel_layer_ids().collect();
        // the canvas as it is, drawn up to date first and outside what is checked below: a fault
        // in drawing it (one a weak GPU's limits make, logged and lived with as ever) isn't the
        // crop's to fail on
        // a frame is drawn here only when the screen is behind: the turn reads the layers' pixels,
        // not the picture on the screen, so a canvas already up to date has its layers synced and
        // no frame drawn — the one frame this makes is the one the new canvas is shown in
        if old.busy() || st.needs_frame {
            old.render(gpu, &mut st.doc, None);
        } else {
            old.sync_layers_for_read(gpu, &st.doc);
        }
        #[cfg(test)]
        tests::fault_drawing(gpu);
        // the old canvas stays for undo, so this is all more: refused while there is still room,
        // not left to the system to find out. The layers that fit go across on the GPU; where
        // that fails, or the memory free can't hold them twice, each layer is worked out on the
        // CPU and kept compressed until needed
        let budget = old.resident_budget();
        let per = u64::from(c.width) * u64::from(c.height) * 4;
        let resident = ids.len().min(procraft_gpu::most_resident(budget, c.width, c.height)) as u64;
        let short = |layers: u64| crate::device::short_of_memory((layers + CANVAS_LAYERS) * per);
        let ways: Vec<Across> = [(Across::Gpu, !short(resident)), (Across::Compressed, !short(0))]
            .into_iter()
            .filter(|w| w.1)
            .map(|w| w.0)
            .collect();
        if ways.is_empty() {
            log::error!("cropping: {} layers of {per} bytes won't fit in the memory free", resident);
            st.crop_edit.failure = Some(crop_failure_said(&procraft_gpu::GpuError::OutOfMemory(String::new())));
            return false;
        }
        // the new canvas made beside the old, which stays as it is unless every layer went across
        // as it should: a texture the GPU had no memory for would otherwise come over empty
        let mut made = Err(procraft_gpu::GpuError::Failed("not tried".to_owned()));
        for way in ways {
            made = gpu.checked(|| cropped(gpu, old, &doc, &ids, &c, (sw, sh), budget, way)).and_then(|made| made);
            match &made {
                Ok(_) | Err(procraft_gpu::GpuError::Lost) => break,
                Err(e) => {
                    log::warn!("cropping {way:?}: {e}");
                    // memory may be short: the buffers kept for reads go
                    gpu.let_go_of_kept_buffers();
                }
            }
        }
        let canvas = match made {
            Ok(canvas) => canvas,
            Err(e) => {
                log::error!("cropping: {e}");
                st.crop_edit.failure = Some(crop_failure_said(&e));
                gpu.let_go_of_kept_buffers();
                return false;
            }
        };
        let old_canvas = st.canvas.replace(canvas);
        let old_doc = std::mem::replace(&mut st.doc, doc);
        if let Some(mut old_canvas) = old_canvas {
            // the crop is a new step: what was undone before it can't be redone
            old_canvas.forget_redo();
            // (kept only for the next stroke, as big as a layer four times over)
            old_canvas.let_go_of_carried();
            st.crop_undo = Some((old_canvas, old_doc, c));
        }
        st.crop_redo = None;
        st.selection = None;
        // a plugin's artwork is its own cells, drawn again over the canvas every time it opens: told
        // the canvas changed shape, it re-anchors them and what it draws is the picture kept. One
        // that can't take the change keeps the pixels it made, as any other layer does.
        {
            let from = (sw, sh);
            let to = (st.doc.width(), st.doc.height());
            let m = [c.to_old.a, c.to_old.b, c.to_old.c, c.to_old.d, c.to_old.e, c.to_old.f];
            if let Some(mut artwork) = st.plugin_artwork.take() {
                // what the layer holds under the ink is the canvas's own pixels: taken as the crop
                // takes them, so the drawing stays where the picture puts it
                let base = artwork.base.take();
                artwork.base = match base {
                    Some(base) if base.len() == from.0 as usize * from.1 as usize * 4 => {
                        let taken = resample(&base, from.0, from.1, &c);
                        (taken.len() == to.0 as usize * to.1 as usize * 4).then_some(taken)
                    }
                    _ => None,
                };
                if artwork.canvas.reshape(from, to, m) {
                    if let Some(data) = artwork.canvas.save() {
                        artwork.kept = data;
                    }
                    // the steps it kept were of the canvas it no longer draws on: undo of one of
                    // them would load a drawing of the old size over this one
                    artwork.undo.clear();
                    artwork.redo.clear();
                    st.plugin_artwork = Some(artwork);
                } else {
                    // a plugin that can't take the new canvas draws no picture of it: what the crop
                    // carried is the layer's own pixels now, kept as they are, and its data is kept
                    // with the canvas it is of for a canvas it can draw on
                    log::warn!("a plugin's artwork couldn't take the canvas's new size: it shows what it drew");
                    st.plugin_opened = Some(crate::plugin_artwork::PluginOpened {
                        kind: artwork.kind,
                        data: Some(artwork.kept),
                        layer: Some(artwork.layer.0),
                        size: Some(from),
                        to_size: Some(m),
                    });
                }
            }
        }
        // (its picture is the one the crop carried: a re-anchored lattice draws the same pixels, so
        // nothing is put over the layer again — that would be an undo step of its own, and one undo
        // would take the whole drawing with it)
        // a plugin's artwork opened with the plugin off keeps its data for when it is on: a crop
        // leaves that data describing the canvas it no longer is, so the size it is of and the map
        // to it are kept, and opening it asks the plugin to take this canvas
        if let Some(opened) = st.plugin_opened.as_mut() {
            let to_size = opened.to_size.map(|m| Affine { a: m[0], b: m[1], c: m[2], d: m[3], e: m[4], f: m[5] });
            let taken = c.to_old.then(to_size.unwrap_or(Affine::IDENTITY));
            opened.size = opened.size.or(Some((sw, sh)));
            opened.to_size = Some([taken.a, taken.b, taken.c, taken.d, taken.e, taken.f]);
        }
        // the canvas stays where it was on the screen: the same point at the screen's middle, at
        // the zoom the new canvas's pixels need (the whole canvas fitted where that can't be)
        let carried =
            st.view.and_then(|v| carried_view(&v, &c, false, st.window_size, (st.doc.width(), st.doc.height())));
        st.view = Some(carried.unwrap_or_else(|| st.fitted_view()));
        st.reconfigure = true;
        st.revision += 1;
        self.shared.frame(st);
        true
    }
}

#[uniffi::export]
impl CanvasSession {
    /// What the GPU couldn't do for the canvas, worded for the app to tell, once each: a crop or a
    /// smudge there was no memory for (the canvas is as it was), or its device lost (what it held
    /// is gone, and the last save is what there is). None if all is well.
    pub fn take_failure(&self) -> Option<String> {
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        // layers whose files couldn't be read as the artwork opened (shown empty, their files kept)
        if !st.unreadable_untold.is_empty() {
            let names: Vec<String> = std::mem::take(&mut st.unreadable_untold)
                .into_iter()
                .filter_map(|id| st.doc.layer(id).map(|l| l.name.clone()))
                .collect();
            if !names.is_empty() {
                return Some(crate::project::unreadable_said(&names));
            }
        }
        if st.gpu.as_ref().is_some_and(Gpu::is_lost) && !std::mem::replace(&mut st.crop_edit.lost_told, true) {
            st.crop_edit.failure = None;
            return Some(LOST_SAID().to_owned());
        }
        let refused = st.canvas.as_deref_mut().is_some_and(Canvas::take_smudge_refused);
        let failed = st.crop_edit.failure.take().or_else(|| refused.then(|| SMUDGE_SAID().to_owned()));
        let failed = failed.or_else(|| st.filters.take_said());
        if failed.is_some() {
            return failed;
        }
        // the plugins' list can wait on a plugin at work: asked with the canvas let go, so this
        // poll (every few seconds) never holds up a touch meanwhile
        let hooks = st.hooks.clone();
        drop(guard);
        let said = hooks.and_then(|hooks| hooks.take_said());
        // a plugin's folder that can't be reached, once (interface 22)
        said.or_else(|| {
            let folders = self.shared.folders.lock().unwrap_or_else(|e| e.into_inner()).clone();
            folders.and_then(|f| f.take_notice())
        })
    }

    /// The canvas's colour profile, by name.
    pub fn profile(&self) -> String {
        self.shared.lock().doc.profile_name()
    }

    /// Puts a canvas just made in the colour profile named `name` (nothing on it is moved). False
    /// if no profile has that name.
    pub fn set_new_profile(&self, name: String) -> bool {
        let Some((profile, icc)) = crate::colour::resolve(&name) else { return false };
        let mut st = self.shared.lock();
        st.doc.profile = profile;
        st.doc.icc = icc;
        self.shared.frame(&mut st);
        true
    }

    /// Puts the canvas in the colour profile named `name`, as one undo step. As measured, nothing
    /// is turned: its colours (the layers', the background's, the text's) keep their numbers and
    /// take the new profile's look. False if no profile has that name or the canvas is in it.
    pub fn change_profile(&self, name: String) -> bool {
        let Some((to, icc)) = crate::colour::resolve(&name) else { return false };
        self.text_end(true);
        self.change(&format!("Set color profile \"{name}\""), |d| {
            (d.profile_name() != name).then(|| d.assign_profile(to, icc))
        })
        .is_some()
    }

    /// The canvas's dots per inch (1 to 9999), as an undo step.
    pub fn set_dpi(&self, dpi: f32) -> bool {
        if !dpi.is_finite() {
            return false;
        }
        let dpi = dpi.clamp(1.0, 9999.0);
        self.change("DPI", |d| ((d.dpi - dpi).abs() > f32::EPSILON).then(|| d.dpi = dpi)).is_some()
    }

    /// Fits the whole canvas in the window, then shrinks it by `scale` (0.05 to 1) about the
    /// window's middle, as crop does so its frame's handles can be reached. The canvas shrinks
    /// into place over [`CROP_SHRINK_SECONDS`], slowing to a stop.
    pub fn fit_canvas_scaled(&self, scale: f32) {
        use procraft_engine::geom::{Affine, Vec2};
        let scale = if scale.is_finite() { scale.clamp(0.05, 1.0) } else { 1.0 };
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        let (ww, wh) = st.window_size;
        let fit = View::fit((st.doc.width(), st.doc.height()), (ww, wh)).to_screen();
        let (cx, cy) = (ww as f32 / 2.0, wh as f32 / 2.0);
        let shrunk = fit
            .then(Affine::translate(Vec2::new(-cx, -cy)))
            .then(Affine::scale(scale))
            .then(Affine::translate(Vec2::new(cx, cy)));
        // shrinking into place, slowing to a stop
        let to = View::from_affine(shrunk);
        st.view_motion = st.view.map(|from| crate::ViewMotion {
            from,
            to,
            start: std::time::Instant::now(),
            curve: crate::ViewCurve::EaseOut(CROP_SHRINK_SECONDS),
        });
        if st.view_motion.is_none() {
            st.view = Some(to);
        }
        if let Some(c) = st.canvas.as_mut() {
            c.invalidate();
        }
        self.shared.frame(st);
    }

    /// The crop screen's view zoomed by `factor` about window point (`x`, `y`): below the fit as
    /// well, so the artwork can be shrunk into the empty space round it, and no further than
    /// [`CROP_VIEW_LEAST`] of the fit or [`CROP_VIEW_MOST`] times it.
    pub fn crop_view_zoom(&self, factor: f32, x: f32, y: f32) {
        if !factor.is_finite() || factor <= 0.0 || !x.is_finite() || !y.is_finite() {
            return;
        }
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        let Some(view) = st.view else { return };
        let fit = View::fit((st.doc.width(), st.doc.height()), st.window_size).to_screen().scale_factor();
        let now = view.to_screen().scale_factor();
        if fit.is_nan() || fit <= 0.0 || now.is_nan() || now <= 0.0 {
            return;
        }
        let want = (now * factor).clamp(fit * CROP_VIEW_LEAST, fit * CROP_VIEW_MOST);
        let about = Affine::translate(Vec2::new(-x, -y))
            .then(Affine::scale(want / now))
            .then(Affine::translate(Vec2::new(x, y)));
        let to = view.to_screen().then(about);
        st.view_motion = None;
        st.view = Some(View::from_affine(kept_in_window(to, (st.doc.width(), st.doc.height()), st.window_size)));
        if let Some(c) = st.canvas.as_mut() {
            c.invalidate();
        }
        self.shared.frame(st);
    }

    /// The crop screen's view moved by (`dx`, `dy`) window pixels.
    pub fn crop_view_pan(&self, dx: f32, dy: f32) {
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        let Some(view) = st.view else { return };
        let to = view.to_screen().then(Affine::translate(Vec2::new(dx, dy)));
        st.view_motion = None;
        st.view = Some(View::from_affine(kept_in_window(to, (st.doc.width(), st.doc.height()), st.window_size)));
        if let Some(c) = st.canvas.as_mut() {
            c.invalidate();
        }
        self.shared.frame(st);
    }
}

impl CanvasSession {
    /// Undo past the first step of a cropped canvas puts the canvas from before back; redo, while
    /// nothing new was done, crops again. False when there is no such step (the canvas's own
    /// history comes first).
    pub(crate) fn swap_crop(&self, undo: bool) -> bool {
        {
            // nothing to swap (or an adjustment open, whose undo is its own): leave it all be
            let st = self.shared.lock();
            if st.adjusting || (st.crop_undo.is_none() && st.crop_redo.is_none()) {
                return false;
            }
        }
        self.text_end(true);
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        st.finish_stroke();
        // queued work becomes steps first, so the counts are current
        st.settle();
        st.flush();
        // the crop this swap goes across, so the view can be carried with it
        let back;
        if undo {
            if st.canvas.as_deref().is_none_or(Canvas::can_undo) {
                return false;
            }
            let Some((canvas, doc, crop)) = st.crop_undo.take() else { return false };
            back = crop;
            let cropped = st.canvas.replace(canvas);
            let cropped_doc = std::mem::replace(&mut st.doc, doc);
            let steps = st.canvas.as_deref().map_or(0, Canvas::steps_made);
            st.crop_redo = cropped.map(|c| (c, cropped_doc, steps, back));
        } else {
            if !st.crop_redo_ready() {
                return false;
            }
            let Some((canvas, doc, _, crop)) = st.crop_redo.take() else { return false };
            back = crop;
            let before = st.canvas.replace(canvas);
            let before_doc = std::mem::replace(&mut st.doc, doc);
            st.crop_undo = before.map(|c| (c, before_doc, back));
        }
        st.selection = None;
        // the canvas stays where it was on the screen, across the crop undone or redone
        let carried =
            st.view.and_then(|v| carried_view(&v, &back, undo, st.window_size, (st.doc.width(), st.doc.height())));
        st.view = Some(carried.unwrap_or_else(|| st.fitted_view()));
        st.reconfigure = true;
        // the files saved are the other canvas's, at its size: every layer is saved again
        let ids: Vec<_> = st.doc.pixel_layer_ids().collect();
        if let Some(c) = st.canvas.as_mut() {
            c.mark_changed(ids);
            c.invalidate();
        }
        st.revision += 1;
        self.shared.frame(st);
        true
    }
}

#[cfg(test)]
mod tests {
    use procraft_engine::view::View;
    use procraft_gpu::{Gpu, wgpu};

    use crate::{CanvasSession, PenSample, PointerKind};

    use super::Across;

    std::thread_local! {
        /// The ways this thread's next crop fails (see [`fail_here`]).
        static FAILING: std::cell::RefCell<Vec<Across>> = const { std::cell::RefCell::new(Vec::new()) };
        /// Whether drawing the canvas as the next crop begins makes a fault (see [`fault_drawing`]).
        static FAULT_DRAWING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Makes this thread's next crop fail on the GPU every way it is tried, as one whose new
    /// canvas's textures there was no memory for does.
    fn fail_next_crop() {
        FAILING.with(|f| *f.borrow_mut() = vec![Across::Gpu, Across::Compressed]);
    }

    /// A texture the GPU won't make: a validation error, as a texture there is no memory for.
    fn invalid_texture(gpu: &Gpu) {
        let most = gpu.device.limits().max_texture_dimension_2d;
        drop(gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("too large"),
            size: wgpu::Extent3d { width: most + 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        }));
    }

    /// Where a crop's work taken `across` so fails, if that way was set to fail.
    pub(super) fn fail_here(gpu: &Gpu, across: Across) {
        let fails = FAILING.with(|f| {
            let mut f = f.borrow_mut();
            let at = f.iter().position(|w| *w == across);
            at.map(|i| f.remove(i)).is_some()
        });
        if fails {
            invalid_texture(gpu);
        }
    }

    /// Where drawing the canvas as a crop begins makes a fault, if the next was set to.
    pub(super) fn fault_drawing(gpu: &Gpu) {
        if FAULT_DRAWING.with(|f| f.replace(false)) {
            invalid_texture(gpu);
        }
    }

    fn pen(x: f32, y: f32, t: f64) -> PenSample {
        PenSample { x, y, pressure: 1.0, tilt: 0.0, orientation: 0.0, time_ms: t, roll: 0.0 }
    }

    /// A canvas `side` square on a window its size, with a stroke on each of three layers.
    fn painted(side: u32) -> Option<std::sync::Arc<CanvasSession>> {
        Some(painted_on(Gpu::headless().ok()?, side))
    }

    /// [`painted`] on `gpu`.
    fn painted_on(gpu: Gpu, side: u32) -> std::sync::Arc<CanvasSession> {
        let s = CanvasSession::new(side, side);
        {
            let mut st = s.shared.lock();
            st.window_size = (side, side);
            st.view = Some(View::fit((side, side), (side, side)));
            st.gpu = Some(gpu);
            st.ensure_canvas();
        }
        s.set_brush_size(0.3);
        for k in 0..3 {
            if k > 0 {
                s.add_layer();
            }
            s.set_color(0.3 * k as f32, 0.2, 0.9 - 0.3 * k as f32);
            let y = side as f32 * (k + 1) as f32 / 4.0;
            s.stroke_begin(PointerKind::Finger, vec![pen(10.0, y, 0.0)]);
            s.stroke_add((1..12).map(|i| pen(10.0 + i as f32 * side as f32 / 13.0, y, i as f64 * 8.0)).collect());
            s.stroke_end(vec![]);
        }
        s
    }

    /// Each layer's pixels, and the canvas's size.
    fn contents(s: &CanvasSession) -> (Vec<Vec<u8>>, (u32, u32)) {
        let layers = s.layers().into_iter().map(|l| s.copy_layer_contents(l.id).map(|c| c.rgba).unwrap_or_default());
        (layers.collect(), (s.info().width, s.info().height))
    }

    #[test]
    fn a_crop_the_gpu_cant_make_leaves_the_canvas_as_it_was_and_says_so() {
        let Some(s) = painted(120) else { return };
        let dpi = s.info().dpi;
        let before = contents(&s);
        assert!(before.0.iter().all(|px| px.as_chunks::<4>().0.iter().any(|p| p[3] != 0)), "every layer painted");
        let dir = std::env::temp_dir().join(format!("procraft-crop-failed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.to_string_lossy().into_owned();
        s.save(path.clone()).unwrap();
        // by whole pixels and resampled, through Done with a DPI typed in, and straight
        for resampled in [false, true] {
            fail_next_crop();
            s.crop_begin();
            s.crop_set_dpi(600.0);
            s.crop_set_resample(resampled);
            s.crop_set_size(Some(80), Some(70));
            assert!(!s.crop_end(true));
            assert!(s.take_failure().is_some_and(|why| why.contains("memory")));
            assert_eq!(s.take_failure(), None, "told once");
            assert_eq!(contents(&s), before);
            assert_eq!(s.info().dpi, dpi, "nor the DPI");
        }
        fail_next_crop();
        assert!(!s.crop_canvas(10.0, 10.0, 60.5, 50.0, 0.3, false, 0, 0));
        assert!(s.take_failure().is_some());
        assert_eq!(contents(&s), before);
        // no step was made
        assert_ne!(s.undo().as_deref(), Some("Crop canvas"));
        s.redo();
        // saved and opened again as it was
        s.save(path.clone()).unwrap();
        let opened = CanvasSession::open(path).unwrap();
        let Some(gpu) = s.shared.lock().gpu.clone() else { return };
        opened.use_gpu(gpu);
        {
            let mut st = opened.shared.lock();
            st.window_size = (120, 120);
            st.view = Some(View::fit((120, 120), (120, 120)));
            st.ensure_canvas();
        }
        assert_eq!(contents(&opened), before);
        // and a crop the GPU can make, made
        assert!(s.crop_canvas(10.0, 10.0, 60.0, 50.0, 0.0, false, 0, 0));
        assert_eq!(contents(&s).1, (60, 50));
        assert_eq!(s.take_failure(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_artwork_opened_on_a_lost_graphics_device_stays_as_it_was_saved() {
        let Some(s) = painted(80) else { return };
        let before = contents(&s);
        let dir = std::env::temp_dir().join(format!("procraft-open-lost-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.to_string_lossy().into_owned();
        s.save(path.clone()).unwrap();
        let Ok(lost) = Gpu::headless() else { return };
        lost.device.destroy();
        let _ = lost.device.poll(wgpu::PollType::wait_indefinitely());
        // shown on it: no canvas of empty layers, and it says so
        let opened = CanvasSession::open(path.clone()).unwrap();
        opened.use_gpu(lost);
        {
            let mut st = opened.shared.lock();
            st.ensure_canvas();
            assert!(st.canvas.is_none());
            assert!(st.error.is_some());
        }
        // whatever a save does with it, what was saved stays
        let _ = opened.save(path.clone());
        let again = CanvasSession::open(path).unwrap();
        let Some(gpu) = s.shared.lock().gpu.clone() else { return };
        again.use_gpu(gpu);
        assert_eq!(contents(&again), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failure_elsewhere_doesnt_stop_the_canvas_being_made() {
        let Some(s) = painted(120) else { return };
        let dir = std::env::temp_dir().join(format!("procraft-open-after-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.to_string_lossy().into_owned();
        s.save(path.clone()).unwrap();
        let opened = CanvasSession::open(path).unwrap();
        // a window's surface that couldn't be made, as the app came back
        opened.shared.lock().error = Some("no surface".to_owned());
        let Some(gpu) = s.shared.lock().gpu.clone() else { return };
        opened.use_gpu(gpu);
        let mut st = opened.shared.lock();
        st.ensure_canvas();
        assert!(st.canvas.is_some());
        drop(st);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_crop_past_the_memory_free_is_refused_and_says_so() {
        let Some(s) = painted(120) else { return };
        let before = contents(&s);
        // nothing like enough left beside what the system keeps
        crate::device::MEMORY_FREE.with(|f| f.set(Some(100 << 20)));
        assert!(!s.crop_canvas(10.0, 10.0, 60.0, 50.0, 0.0, true, 4000, 4000));
        assert!(s.take_failure().is_some_and(|why| why.contains("memory")));
        assert_eq!(contents(&s), before);
        // a small canvas needs next to nothing, and is the way out of being short
        assert!(s.crop_canvas(10.0, 10.0, 60.0, 50.0, 0.0, false, 0, 0));
        crate::device::MEMORY_FREE.with(|f| f.set(None));
        assert_eq!(contents(&s).1, (60, 50));
        assert_eq!(s.take_failure(), None);
    }

    #[test]
    fn a_crop_past_the_budget_parks_what_doesnt_fit_and_loses_nothing() {
        let (Some(fits), Some(parks)) = (painted(120), painted(120)) else { return };
        let per = 80 * 70 * 4;
        // room for one layer of the new size: the other two go compressed. Moved by whole pixels,
        // every pixel comes across as it was; resampled, those parked are worked out on the CPU and
        // the rest on the GPU, whose float sums may round a level apart
        for (x, angle, most) in [(10.0, 0.0, 0u8), (10.5, 0.2, 1)] {
            if let Some(c) = parks.shared.lock().canvas.as_mut() {
                c.set_resident_budget(per);
            }
            assert!(fits.crop_canvas(x, 10.0, 80.0, 70.0, angle, false, 0, 0));
            assert!(parks.crop_canvas(x, 10.0, 80.0, 70.0, angle, false, 0, 0));
            assert_eq!(parks.shared.lock().canvas.as_deref().map(procraft_gpu::Canvas::parked_layers), Some(2));
            let ((parked, size), (resident, resident_size)) = (contents(&parks), contents(&fits));
            assert_eq!((parked.len(), size), (resident.len(), resident_size));
            for (a, b) in parked.iter().zip(&resident) {
                assert_eq!(a.len(), b.len());
                let off = a.iter().zip(b).map(|(p, q)| p.abs_diff(*q)).max().unwrap_or(0);
                assert!(off <= most, "{off} levels apart at {x}, {angle}");
            }
            assert!(parks.undo().is_some());
            assert!(fits.undo().is_some());
        }
    }

    /// Each layer of `a` and `b` alike to within `most` levels, and the canvases the same size.
    fn alike(a: &CanvasSession, b: &CanvasSession, most: u8) {
        let ((a, a_size), (b, b_size)) = (contents(a), contents(b));
        assert_eq!((a.len(), a_size), (b.len(), b_size));
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.len(), q.len());
            let off = p.iter().zip(q).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
            assert!(off <= most, "{off} levels apart");
        }
    }

    /// The crop's own work on the GPU failing, each layer is worked out on the CPU and kept
    /// compressed instead: the crop is made, nothing lost, nothing said.
    #[test]
    fn a_crop_the_gpu_cant_copy_goes_across_compressed() {
        let (Some(gpu_way), Some(cpu_way)) = (painted(120), painted(120)) else { return };
        for (x, angle, most) in [(10.0, 0.0, 0u8), (10.5, 0.2, 1)] {
            FAILING.with(|f| *f.borrow_mut() = vec![Across::Gpu]);
            assert!(cpu_way.crop_canvas(x, 10.0, 80.0, 70.0, angle, false, 0, 0));
            assert!(FAILING.with(|f| f.borrow().is_empty()), "the GPU's way was tried first");
            assert!(gpu_way.crop_canvas(x, 10.0, 80.0, 70.0, angle, false, 0, 0));
            assert_eq!(cpu_way.take_failure(), None);
            assert_eq!(cpu_way.shared.lock().canvas.as_deref().map(procraft_gpu::Canvas::parked_layers), Some(3));
            alike(&cpu_way, &gpu_way, most);
            assert!(cpu_way.undo().is_some() && gpu_way.undo().is_some());
            assert_eq!(contents(&cpu_way), contents(&gpu_way));
        }
    }

    /// Memory free for the new canvas but not for its layers on the GPU too: they go across
    /// compressed.
    #[test]
    fn a_crop_with_room_only_for_the_canvas_keeps_its_layers_compressed() {
        let (Some(short), Some(roomy)) = (painted(120), painted(120)) else { return };
        // 2000 square: the layers on the GPU and the canvas's own (3 + 7) 160 MB, beside what the
        // system keeps (512): 672 won't fit in 650, the canvas's own alone (624) will
        crate::device::MEMORY_FREE.with(|f| f.set(Some(650 << 20)));
        assert!(short.crop_canvas(10.0, 10.0, 60.0, 50.0, 0.0, true, 2000, 2000));
        crate::device::MEMORY_FREE.with(|f| f.set(None));
        assert!(roomy.crop_canvas(10.0, 10.0, 60.0, 50.0, 0.0, true, 2000, 2000));
        assert_eq!(short.take_failure(), None);
        assert_eq!(short.shared.lock().canvas.as_deref().map(procraft_gpu::Canvas::parked_layers), Some(3));
        alike(&short, &roomy, 1);
    }

    /// A fault drawing the canvas as it is (one a weak GPU makes, and the app lives with) doesn't
    /// stop a crop: only the crop's own work is checked.
    /// Crop & Resize takes the drawing guide with the picture: the perspective guide's vanishing
    /// points go where their picture pixels went (within a thousandth of a pixel; they were
    /// dropped, so the guide drew nothing), and the grids' and symmetry's centre, turn and size
    /// with them. Undone, the guide is as it was; redone, moved again.
    #[test]
    fn a_crop_takes_the_drawing_guide_with_the_picture() {
        use procraft_engine::geom::Vec2;
        use procraft_engine::guide::GuideKind;
        let Some(s) = painted(120) else { return };
        {
            let mut st = s.shared.lock();
            let g = &mut st.doc.guide;
            g.on = true;
            g.kind = GuideKind::Perspective;
            g.centre = [60.0, 50.0];
            g.angle = 0.2;
            g.vanishing = vec![[-40.0, 30.0], [150.0, 25.0], [70.0, 300.0]];
        }
        let before = s.shared.lock().doc.guide.clone();
        // the middle 80 x 60, turned 0.25 and resampled to twice its size
        let (rect, turn, size) = ([20.0, 30.0, 80.0, 60.0], 0.25, (160, 120));
        assert!(s.crop_canvas(rect[0], rect[1], rect[2], rect[3], turn, true, size.0, size.1));
        assert_eq!(contents(&s).1, size);
        let c = procraft_engine::crop::crop(rect, turn, Some(size));
        let after = s.shared.lock().doc.guide.clone();
        let back = |[x, y]: [f32; 2]| {
            let p = c.to_old.apply(Vec2::new(x, y));
            [p.x, p.y]
        };
        let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        assert_eq!(after.vanishing.len(), 3, "the vanishing points kept");
        let worst = after
            .vanishing
            .iter()
            .zip(&before.vanishing)
            .map(|(new, old)| far(back(*new), *old))
            .fold(far(back(after.centre), before.centre), f32::max);
        assert!(worst < 1e-3, "{worst} px off");
        assert!((after.angle - (before.angle - turn)).abs() < 1e-5, "turned {}", after.angle);
        for (new, old) in after.looks.iter().zip(&before.looks) {
            assert!((new.size - old.size * 2.0).abs() < 1e-3, "grid {} from {}", new.size, old.size);
        }
        // shown: three points and their rays over the new canvas
        let shown = s.guide();
        assert!(shown.on);
        assert_eq!(shown.vanishing.len(), 6);
        assert!(shown.lines.len() / 4 > 24, "{} lines", shown.lines.len() / 4);
        // undone, as it was; redone, moved again
        s.undo();
        assert_eq!(contents(&s).1, (120, 120));
        assert_eq!(s.shared.lock().doc.guide, before);
        s.redo();
        assert_eq!(s.shared.lock().doc.guide, after);
    }

    /// A quarter turn of a canvas up to date draws one frame — the one the new canvas shows in —
    /// and makes no second pass over the old canvas. Printed, so the numbers are in the log.
    /// A quarter turn of a canvas of many layers, as he paints them: the time it takes, printed,
    /// and that every layer came across with its pixels where the turn puts them.
    #[test]
    fn a_quarter_turn_of_a_canvas_of_many_layers_takes_its_layers_across() {
        let Some(s) = painted(2000) else { return };
        // twenty-four layers more, each with a mark of its own
        for k in 0..24 {
            s.add_layer();
            s.set_color(0.2 + 0.03 * k as f32, 0.4, 0.6);
            let y = 40.0 + 70.0 * k as f32;
            s.stroke_begin(PointerKind::Finger, vec![pen(10.0, y, 0.0)]);
            s.stroke_end(vec![pen(1990.0, y, 8.0)]);
        }
        let layers = s.layers().len();
        let started = std::time::Instant::now();
        assert!(s.rotate_canvas(true), "the turn was made");
        let took = started.elapsed();
        println!("a quarter turn of a 2000 square of {layers} layers: {} ms", took.as_millis());
        let (width, height) = {
            let st = s.shared.lock();
            (st.doc.width(), st.doc.height())
        };
        assert_eq!((width, height), (2000, 2000));
        assert_eq!(s.layers().len(), layers, "every layer came across");
    }

    #[test]
    fn a_quarter_turn_draws_the_one_frame_the_new_canvas_shows_in() {
        let Some(s) = painted(400) else { return };
        // the canvas as the screen has it: a frame drawn and nothing left wanting one
        {
            let mut st = s.shared.lock();
            st.needs_frame = false;
        }
        let before = s.activity();
        let started = std::time::Instant::now();
        assert!(s.rotate_canvas(true));
        let took = started.elapsed();
        let done = s.activity().since(&before);
        println!("a quarter turn of 400 square: {} frames, {} ms", done.frames, took.as_millis());
        let (width, height) = {
            let st = s.shared.lock();
            (st.doc.width(), st.doc.height())
        };
        assert_eq!((width, height), (400, 400), "a square stays a square");
        assert!(done.frames <= 1, "{} frames for one turn", done.frames);
    }

    #[test]
    fn a_fault_drawing_the_canvas_doesnt_stop_a_crop() {
        let Some(s) = painted(120) else { return };
        FAULT_DRAWING.with(|f| f.set(true));
        assert!(s.crop_canvas(10.0, 10.0, 80.0, 70.0, 0.0, false, 0, 0));
        assert!(!FAULT_DRAWING.with(std::cell::Cell::get));
        assert_eq!(s.take_failure(), None);
        assert_eq!(contents(&s).1, (80, 70));
    }

    /// On an old GPU (no storage buffers or compute, no half floats to draw into, its textures at
    /// most 4096: see `Gpu::headless_old`), crops by whole pixels, turned and resampled come out as
    /// the CPU works them out, each an undo step, nothing said.
    #[test]
    fn a_crop_on_an_old_gpu_comes_out_as_the_cpu_works_it_out() {
        let Ok(old) = Gpu::headless_old() else { return };
        let s = painted_on(old, 120);
        let before = contents(&s);
        let crops = [
            (10.0, 0.0, None, 0u8),
            (10.5, 0.2, None, 1),
            (0.0, 0.0, Some((200, 150)), 1),
            (-20.0, 0.0, Some((40, 30)), 1),
        ];
        for (x, angle, size, most) in crops {
            let c = procraft_engine::crop::crop([x, 10.0, 80.0, 70.0], angle, size);
            let (w, h) = size.unwrap_or((0, 0));
            assert!(s.crop_canvas(x, 10.0, 80.0, 70.0, angle, size.is_some(), w, h));
            assert_eq!(s.take_failure(), None);
            // made on the GPU, every layer there: not the way through the CPU kept for when that fails
            assert_eq!(s.shared.lock().canvas.as_deref().map(procraft_gpu::Canvas::parked_layers), Some(0));
            let (after, made) = contents(&s);
            assert_eq!(made, (c.width, c.height));
            for (was, is) in before.0.iter().zip(&after) {
                let expected = procraft_engine::crop::resample(was, 120, 120, &c);
                assert_eq!(expected.len(), is.len());
                let off = expected.iter().zip(is).map(|(p, q)| p.abs_diff(*q)).max().unwrap_or(0);
                assert!(off <= most, "{off} levels off at {x}, {angle}, {size:?}");
            }
            let gpu = s.shared.lock().gpu.clone().unwrap();
            assert_eq!(gpu.errors(), 0, "GPU validation errors");
            assert!(s.undo().is_some());
            assert_eq!(contents(&s), before);
        }
    }

    #[test]
    fn what_the_system_has_free_is_read_from_its_memory_report() {
        let report = "MemTotal:       11543576 kB\nMemFree:         1248464 kB\nMemAvailable:    6577012 kB\n";
        assert_eq!(crate::device::available_in(report), Some(6_577_012 * 1024));
        assert_eq!(crate::device::available_in("MemTotal: 1 kB\n"), None);
    }

    #[test]
    fn a_crop_on_a_lost_graphics_device_changes_nothing() {
        let Some(s) = painted(80) else { return };
        let gpu = s.shared.lock().gpu.clone().unwrap();
        gpu.device.destroy();
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        assert!(gpu.is_lost());
        // resampled (whose bindings wgpu panicked making on a lost device) and by whole pixels
        assert!(!s.crop_canvas(5.0, 5.0, 40.5, 30.0, 0.2, false, 0, 0));
        assert!(!s.crop_canvas(5.0, 5.0, 40.0, 30.0, 0.0, false, 0, 0));
        assert!(s.take_failure().is_some_and(|why| why.contains("open the artwork again")));
        assert_eq!((s.info().width, s.info().height), (80, 80));
    }
}
