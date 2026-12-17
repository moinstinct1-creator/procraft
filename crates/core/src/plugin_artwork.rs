//! A session showing a plugin's own artwork (`plugin_canvas.rs`): its strokes go to the plugin as
//! touches, what the plugin draws is put in the session's one layer after each change (so the view,
//! the gestures and the rest of the canvas work as for any artwork), and what the plugin saves
//! after each stroke is a step undo and redo go through. The artwork's file is the plugin's data.

use std::sync::Arc;

use procraft_engine::document::LayerId;

use crate::{CanvasSession, PenSample, PluginCanvas, State};

/// The most steps of a plugin's artwork kept to undo, and the most their data may take in all.
const MOST_STEPS: usize = 100;
const MOST_STEP_BYTES: usize = 256 << 20;

/// A plugin's artwork named by a folder opened: its kind, its data (none if it couldn't be read)
/// and the layer its picture is in, until the app opens it with its plugin.
#[derive(Clone)]
pub(crate) struct PluginOpened {
    pub(crate) kind: String,
    pub(crate) data: Option<Vec<u8>>,
    pub(crate) layer: Option<u64>,
    /// The canvas its data is of, where the canvas was resized with the plugin off since it was
    /// saved: its cells are of that canvas, and are taken to this one as it opens.
    pub(crate) size: Option<(u32, u32)>,
    /// The map from this canvas's pixels to that canvas's (one crop after another), with `size`:
    /// none while the two are the same.
    pub(crate) to_size: Option<[f32; 6]>,
}

/// A plugin's artwork open in a session.
pub(crate) struct PluginArtwork {
    pub(crate) kind: String,
    pub(crate) canvas: Arc<PluginCanvas>,
    /// The layer its picture is put in.
    pub(crate) layer: LayerId,
    /// Its data now, and before (to undo) and after (to redo).
    pub(crate) kept: Vec<u8>,
    pub(crate) undo: Vec<Vec<u8>>,
    pub(crate) redo: Vec<Vec<u8>>,
    /// Where each of those steps falls in the canvas's own history: the canvas's steps made when it
    /// was kept. The two are one history, taken back in the order they were made.
    pub(crate) undo_at: Vec<u64>,
    pub(crate) redo_at: Vec<u64>,
    /// The layer's own pixels, as its file keeps them (premultiplied RGBA, the canvas's size), or
    /// nothing where it holds nothing: the plugin's ink is drawn over them for the screen and is
    /// never written with them (see `project::write_artwork`), so the lattice is drawn once however
    /// often the artwork opens, and a drawing made on that layer (with the plugin off, say) stays
    /// under it.
    pub(crate) base: Option<Vec<u8>>,
    /// A stroke changed it since it was last kept.
    touched: bool,
    /// Where the last touch was, canvas pixels: a stroke ending with no sample of its own ends there.
    last: (f32, f32),
    /// A stroke is under way on it: saving waits.
    pub(crate) down: bool,
}

/// How a touch goes to a plugin's artwork.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Down = 0,
    Moved = 1,
    Up = 2,
    Off = 3,
}

/// The plugin's picture `ink` over what the layer holds `base`: premultiplied RGBA rows, the base
/// where the ink is clear and the ink over it where it isn't.
fn over(base: &[u8], ink: &[u8]) -> Vec<u8> {
    let mut out = base.to_vec();
    for (to, from) in out.chunks_exact_mut(4).zip(ink.chunks_exact(4)) {
        let a = u32::from(from[3]);
        if a == 0 {
            continue;
        }
        if a == 255 {
            to.copy_from_slice(from);
            continue;
        }
        let clear = 255 - a;
        for k in 0..3 {
            to[k] = (u32::from(from[k]) + (u32::from(to[k]) * clear + 127) / 255).min(255) as u8;
        }
        to[3] = (a + (u32::from(to[3]) * clear + 127) / 255).min(255) as u8;
    }
    out
}

impl State {
    /// What the plugin draws, put in its layer over what the layer held (no step of the canvas's:
    /// the plugin's data is the step).
    pub(crate) fn show_plugin_picture(&mut self) {
        /// What is to be put where: the whole picture, a part of it, or nothing (as when only a
        /// stroke's own part of it changed).
        enum Put {
            Whole(Vec<u8>),
            Part(u32, u32, u32, u32, Vec<u8>),
            Nothing,
        }
        let (layer, put) = {
            let Some(artwork) = self.plugin_artwork.as_ref() else { return };
            // a plugin that stopped drawing it leaves the layer as it last was
            if artwork.canvas.stop().is_some() {
                return;
            }
            // a canvas of another size (one the plugin couldn't take as the canvas changed size)
            // has no picture of this one: the layer keeps what it shows
            if (artwork.canvas.width(), artwork.canvas.height()) != (self.doc.width(), self.doc.height()) {
                return;
            }
            // what it draws now, taken before what changed is read: a picture made again says what
            // it changed from, so an undo or an erase is the whole of what it made and not the part
            // the stroke before it touched
            let ink = artwork.canvas.picture();
            let changed = artwork.canvas.changed();
            // shown yet or not: a canvas not shown takes the whole picture when it is
            let whole = self.canvas.is_none() || matches!(changed, crate::plugin_canvas::Changed::Whole);
            // what the layer held under the ink stays under it: the ink goes over it, not in its
            // place (a layer the plugin alone draws on held nothing, and this is the ink itself)
            let base = artwork.base.as_deref().filter(|b| b.len() == ink.len());
            let width = artwork.canvas.width() as usize;
            let over_base = |base: Option<&[u8]>, at: usize, w: usize| match base {
                Some(base) => {
                    over(base.get(at..at + w * 4).unwrap_or_default(), ink.get(at..at + w * 4).unwrap_or_default())
                }
                None => ink.get(at..at + w * 4).unwrap_or_default().to_vec(),
            };
            let put = if whole {
                Put::Whole(over_base(base, 0, ink.len() / 4))
            } else {
                match changed {
                    crate::plugin_canvas::Changed::Part(x, y, w, h) => {
                        let mut part = Vec::with_capacity(w as usize * h as usize * 4);
                        for row in y as usize..(y + h) as usize {
                            part.extend(over_base(base, (row * width + x as usize) * 4, w as usize));
                        }
                        Put::Part(x, y, w, h, part)
                    }
                    _ => Put::Nothing,
                }
            };
            (artwork.layer, put)
        };
        match (self.canvas.as_mut(), put) {
            (Some(canvas), Put::Whole(picture)) => canvas.put_layer(layer, picture),
            (Some(canvas), Put::Part(x, y, w, h, part)) => canvas.put_layer_region(layer, x, y, w, h, part),
            // not shown yet: the layer's pixels when it is
            (None, Put::Whole(picture)) => {
                self.pending_pixels.retain(|(id, _)| *id != layer);
                self.pending_pixels.push((layer, crate::project::Opened::Pixels(picture)));
            }
            (None, Put::Part(..)) | (_, Put::Nothing) => {}
        }
        self.revision += 1;
    }

    /// `samples` (window pixels) handed to the plugin's artwork as touches of `phase` (the first;
    /// the rest moved, or all of them up): true if the session shows one, so nothing else takes
    /// them.
    pub(crate) fn plugin_touch(&mut self, phase: Phase, samples: &[PenSample]) -> bool {
        // the writer draws on a layer of their own: the stroke is that layer's, and the artwork is
        // told nothing of it, so what it keeps and what it saves stay as they are
        let on_its_own_layer = self.plugin_artwork.as_ref().is_some_and(|a| a.layer == self.doc.current());
        if !on_its_own_layer {
            return false;
        }
        // a canvas the plugin couldn't take the size of draws no picture of this one: strokes go to
        // the layer as any other's rather than into a picture that isn't there
        let draws_this_canvas = self
            .plugin_artwork
            .as_ref()
            .is_some_and(|a| (a.canvas.width(), a.canvas.height()) == (self.doc.width(), self.doc.height()));
        if !draws_this_canvas {
            return false;
        }
        let points = self.to_canvas(samples);
        // as a stroke starts, the tool it is drawn with
        if phase == Phase::Down {
            let sliders = self.shown_sliders();
            let tool = match self.tool {
                crate::ToolKind::Paint => 0,
                crate::ToolKind::Erase => 1,
                crate::ToolKind::Smudge => 2,
            };
            let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
            let [r, g, b] = self.color;
            let rgba = (byte(r) << 24) | (byte(g) << 16) | (byte(b) << 8) | 0xFF;
            let size = self.brush(self.tool).diameter(sliders.size) * self.brush_scale();
            if let Some(artwork) = self.plugin_artwork.as_ref() {
                artwork.canvas.tool(tool, rgba, size, sliders.opacity);
            }
        }
        let made = self.canvas.as_deref().map_or(0, procraft_gpu::Canvas::steps_made);
        let Some(artwork) = self.plugin_artwork.as_mut() else { return false };
        let mut changed = false;
        let mut told = false;
        for (i, p) in points.iter().enumerate().filter(|(_, p)| p.pos.x.is_finite() && p.pos.y.is_finite()) {
            let this = if phase == Phase::Down && i > 0 { Phase::Moved } else { phase };
            changed |= artwork.canvas.touch(this as u32, p.pos.x, p.pos.y, p.pressure);
            artwork.last = (p.pos.x, p.pos.y);
            told = true;
        }
        // a stroke that ends with no sample of its own still ends, where it was
        if !told && matches!(phase, Phase::Up | Phase::Off) {
            changed |= artwork.canvas.touch(phase as u32, artwork.last.0, artwork.last.1, 0.0);
        }
        artwork.touched |= changed;
        let ended = matches!(phase, Phase::Up | Phase::Off);
        artwork.down = !ended;
        let mut stepped = false;
        if ended && std::mem::take(&mut artwork.touched) {
            // what the stroke made is a step, unless it made nothing (a stroke called off)
            if let Some(now) = artwork.canvas.save().filter(|now| *now != artwork.kept) {
                let before = std::mem::replace(&mut artwork.kept, now);
                artwork.undo.push(before);
                artwork.undo_at.push(made);
                artwork.redo.clear();
                artwork.redo_at.clear();
                // as many steps as are kept, in as much memory
                let bytes = |steps: &[Vec<u8>]| steps.iter().map(Vec::len).sum::<usize>();
                while artwork.undo.len() > MOST_STEPS
                    || (bytes(&artwork.undo) > MOST_STEP_BYTES && artwork.undo.len() > 1)
                {
                    artwork.undo.remove(0);
                    artwork.undo_at.remove(0);
                }
                stepped = true;
            }
        }
        if changed {
            self.show_plugin_picture();
        } else if stepped {
            // a step is something to save, even if nothing shows changed
            self.revision += 1;
        }
        true
    }

    /// Whether the step the plugin's artwork would take back (`undo`) or make again is newer than
    /// the canvas's own: the two are one history, so the newer goes first.
    pub(crate) fn plugin_step_is_newer(&self, undo: bool) -> bool {
        let Some(artwork) = self.plugin_artwork.as_ref() else { return false };
        let at = if undo { artwork.undo_at.last() } else { artwork.redo_at.last() };
        let Some(&at) = at else { return false };
        let canvas = self.canvas.as_deref();
        let own = if undo {
            canvas.and_then(procraft_gpu::Canvas::undo_step)
        } else {
            canvas.and_then(procraft_gpu::Canvas::redo_step)
        };
        match own {
            Some(own) => at >= own,
            None => true,
        }
    }

    /// Whether the plugin's artwork has a step to undo and one to redo, if the session shows one.
    pub(crate) fn plugin_steps(&self) -> Option<(bool, bool)> {
        self.plugin_artwork.as_ref().map(|a| (!a.undo.is_empty(), !a.redo.is_empty()))
    }

    /// The plugin's artwork a step back (`undo`) or on: whether there was one to take.
    fn plugin_step(&mut self, undo: bool) -> Option<bool> {
        let artwork = self.plugin_artwork.as_mut()?;
        let (from, to) =
            if undo { (&mut artwork.undo, &mut artwork.redo) } else { (&mut artwork.redo, &mut artwork.undo) };
        let (from_at, to_at) = if undo {
            (&mut artwork.undo_at, &mut artwork.redo_at)
        } else {
            (&mut artwork.redo_at, &mut artwork.undo_at)
        };
        let Some(data) = from.pop() else { return Some(false) };
        let Some(at) = from_at.pop() else { return Some(false) };
        if !artwork.canvas.load(data.clone()) {
            from.push(data);
            from_at.push(at);
            return Some(false);
        }
        to.push(std::mem::replace(&mut artwork.kept, data));
        to_at.push(at);
        self.show_plugin_picture();
        Some(true)
    }
}

/// The layer the writer draws freely on beside a lattice: their own, named so it is found again
/// rather than made anew each time they switch to it.
pub(crate) const DRAWING_LAYER: &str = "رسم";

/// What a lattice's canvas holds: how many of its squares are across it and down it, and how many
/// canvas pixels one of them is.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct PluginLattice {
    pub across: u32,
    pub down: u32,
    pub module: f32,
}

#[uniffi::export]
impl CanvasSession {
    /// Whether the layer the writer draws on is one of their own, beside the lattice: drawing there
    /// is drawing freely, and the lattice takes no stroke of it. False where no lattice is open.
    pub fn free_drawing(&self) -> bool {
        let st = self.shared.lock();
        st.plugin_artwork.as_ref().is_some_and(|a| a.layer != st.doc.current())
    }

    /// The writer took the lattice's row: `on` draws freely, on a layer of their own above the
    /// lattice's (made the first time, and found by its name after), and off draws on the lattice
    /// again. False where no lattice is open, so a lattice that is off leaves the layer as it is.
    pub fn set_free_drawing(&self, on: bool) -> bool {
        let artwork = self.shared.lock().plugin_artwork.as_ref().map(|a| a.layer);
        let Some(artwork) = artwork else { return false };
        if !on {
            return self.select_layer(artwork.0);
        }
        // the layer they drew on last time, kept by its name: one of their own, and not a plugin's
        let kept = {
            let st = self.shared.lock();
            st.doc.layers().iter().find(|l| l.name == DRAWING_LAYER && l.plugin.is_none()).map(|l| l.id)
        };
        if let Some(id) = kept {
            return self.select_layer(id.0);
        }
        // none of their own yet: one above the lattice's, which is then the layer drawn on
        if !self.select_layer(artwork.0) {
            return false;
        }
        let id = self.add_layer();
        if id == 0 {
            return false;
        }
        self.rename_layer(id, DRAWING_LAYER.to_owned());
        true
    }

    /// The cells the canvas holds, if what is drawn on it is a lattice of them: the whole ones it
    /// has room for, counted from its corner, so a canvas an edge was dragged on says how many it
    /// holds now. None where no lattice is open. What the canvas has over a whole cell is in none of
    /// them.
    pub fn plugin_lattice(&self) -> Option<PluginLattice> {
        let mut st = self.shared.lock();
        let (_, _, module) = st.plugin_artwork.as_mut().and_then(|a| a.canvas.lattice())?;
        if module.is_nan() || module <= 0.0 {
            return None;
        }
        let (width, height) = (st.doc.width() as f32, st.doc.height() as f32);
        Some(PluginLattice {
            across: ((width / module).floor().max(0.0) as u32).min(255),
            down: ((height / module).floor().max(0.0) as u32).min(255),
            module,
        })
    }

    /// The writer asked for `across` cells by `down` on the lattice open here: the canvas made to
    /// hold exactly them, from its corner, as one step to undo. False where no lattice is open, or
    /// where the canvas couldn't be made that size. The plugin is told of the new canvas as any
    /// other change of it; nothing changes the canvas but this, which is the writer's asking.
    pub fn set_plugin_counts(&self, across: u32, down: u32) -> bool {
        let module = {
            let mut st = self.shared.lock();
            st.plugin_artwork.as_mut().and_then(|a| a.canvas.lattice()).map(|(_, _, module)| module)
        };
        let Some(module) = module.filter(|module| *module > 0.0) else { return false };
        let (across, down) = (across.clamp(0, 255) as f32, down.clamp(0, 255) as f32);
        let width = ((across * module).round() as u32).max(1);
        let height = ((down * module).round() as u32).max(1);
        let (now_width, now_height) = {
            let st = self.shared.lock();
            (st.doc.width(), st.doc.height())
        };
        if (width, height) == (now_width, now_height) {
            return true;
        }
        self.resize_canvas_to(width, height, procraft_engine::geom::Affine::IDENTITY)
    }

    /// Shows `canvas`, a plugin's artwork of kind `kind` (`<id>.<key>`), in this session, its picture
    /// in the current layer: from then on strokes go to it and undo goes through what it saves.
    /// False if it isn't the canvas's size.
    pub fn attach_plugin_canvas(&self, kind: String, canvas: Arc<PluginCanvas>) -> bool {
        self.attach_plugin_canvas_to(kind, canvas, None)
    }

    /// The kind of plugin artwork this session shows (`<id>.<key>`), or was opened from a folder
    /// holding, if any.
    pub fn plugin_kind(&self) -> Option<String> {
        let st = self.shared.lock();
        st.plugin_artwork.as_ref().map(|a| a.kind.clone()).or_else(|| st.plugin_opened.as_ref().map(|o| o.kind.clone()))
    }

    /// Opened from a folder holding a plugin's artwork, opens it with `plugins` and shows it: true
    /// if it is one and its plugin (on) opened it. With the plugin off, or gone, or its data not
    /// read, the artwork shows what it last drew, and takes strokes as any other (its data left as
    /// it is in the folder).
    pub fn open_plugin_artwork(&self, plugins: Arc<crate::Plugins>) -> bool {
        let opened = self.shared.lock().plugin_opened.clone();
        // (with no data, a plugin would make a new, empty artwork over what the layer still has)
        let Some(PluginOpened { kind, data: Some(data), layer, size, to_size }) = opened else { return false };
        let (width, height, layer) = {
            let st = self.shared.lock();
            let layer = layer.map(LayerId).filter(|id| st.doc.layer(*id).is_some());
            (st.doc.width(), st.doc.height(), layer)
        };
        // its data may be of the canvas before a resize with the plugin off: it opens there and is
        // asked to take this canvas, so its cells land where the picture's do
        let (was, take) = match (size, to_size) {
            (Some(was), Some(map)) if was != (width, height) => (was, Some(map)),
            _ => ((width, height), None),
        };
        log::info!(
            "opening {kind}: canvas {width}x{height}, its data {} bytes of a {}x{} canvas",
            data.len(),
            was.0,
            was.1
        );
        let Some(canvas) = plugins.open_canvas(kind.clone(), was.0.max(1), was.1.max(1), Some(data)) else {
            return false;
        };
        if let Some(map) = take
            && !canvas.reshape(was, (width, height), map)
        {
            // it can't draw on this canvas: what the layer shows is what the file kept, its data
            // kept for a canvas it can draw on. True, it is the artwork still — one that shows
            // what it drew rather than one that takes strokes
            log::warn!("{kind} couldn't take the canvas it is drawn on: it shows what it drew");
            return true;
        }
        let attached = self.attach_plugin_canvas_to(kind, canvas, layer);
        if attached {
            self.shared.lock().plugin_opened = None;
        }
        attached
    }

    /// The plugin artwork's data as it was last kept (after its last stroke), for its file.
    pub fn plugin_data(&self) -> Option<Vec<u8>> {
        self.shared.lock().plugin_artwork.as_ref().map(|a| a.kept.clone())
    }

    /// Whether the session shows a plugin's artwork, which shares as SVG too.
    pub fn exports_svg(&self) -> bool {
        self.shared.lock().plugin_artwork.is_some()
    }

    /// The plugin's artwork written to `path` as an SVG picture, its shapes kept as they are.
    pub fn export_svg(&self, path: String) -> Result<(), crate::MobileError> {
        let canvas = self.shared.lock().plugin_artwork.as_ref().map(|a| Arc::clone(&a.canvas));
        let reason = |why: &str| crate::MobileError::File { reason: why.to_owned() };
        let text = canvas.ok_or_else(|| reason("not an artwork a plugin draws"))?.svg();
        let text = text.ok_or_else(|| reason("the plugin couldn't draw it"))?;
        crate::project::write_atomically(std::path::Path::new(&path), |p| {
            crate::storage::write(p, text.as_bytes()).map_err(|e| reason(&format!("writing the picture: {e}")))
        })
    }

    /// Why the plugin showing this artwork stopped, if it did: it takes no more strokes.
    pub fn plugin_problem(&self) -> Option<String> {
        self.shared.lock().plugin_artwork.as_ref().and_then(|a| a.canvas.problem())
    }
}

impl CanvasSession {
    /// [`CanvasSession::attach_plugin_canvas`], its picture in `layer` (else the current one).
    fn attach_plugin_canvas_to(&self, kind: String, canvas: Arc<PluginCanvas>, layer: Option<LayerId>) -> bool {
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        if (canvas.width(), canvas.height()) != (st.doc.width(), st.doc.height()) {
            return false;
        }
        let Some(kept) = canvas.save() else { return false };
        let layer = layer.unwrap_or_else(|| st.doc.current());
        // what the layer holds under the ink, for the ink to go over: its own pixels, as its file
        // kept them — the plugin's ink is never written with them, so what the layer has here is
        // the base and nothing has to be taken out of it
        let size = canvas.width() as usize * canvas.height() as usize * 4;
        let base = {
            let held = st.layer_pixels(layer).or_else(|| {
                let waiting = st.pending_pixels.iter().find(|(id, _)| *id == layer).map(|(_, p)| p.clone())?;
                waiting.pixels(canvas.width(), canvas.height()).ok()
            });
            held.filter(|p| p.len() == size)
        };
        st.plugin_artwork = Some(PluginArtwork {
            kind,
            canvas,
            layer,
            kept,
            undo: Vec::new(),
            redo: Vec::new(),
            undo_at: Vec::new(),
            redo_at: Vec::new(),
            base,
            touched: false,
            last: (0.0, 0.0),
            down: false,
        });
        st.show_plugin_picture();
        self.shared.frame(st);
        true
    }

    /// Undo (`undo`) or redo on a plugin's artwork: none if the session shows none, else whether
    /// there was a step.
    pub(crate) fn plugin_undo(&self, undo: bool) -> Option<bool> {
        let mut guard = self.shared.lock();
        let st = &mut *guard;
        let stepped = st.plugin_step(undo)?;
        self.shared.frame(st);
        Some(stepped)
    }
}
