package io.github.artcraftandroid.procraft.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.runtime.remember
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.artcraftandroid.procraft.canvas.CanvasViewModel
import io.github.artcraftandroid.procraft.i18n.t
import kotlin.math.roundToInt

// the dark bars are glass, like the panels: what the picture has under them shows through, blurred
private val BarFill get() = if (Pc.light) Color(0xFFEDEDED) else Color(0xDE1E1E1E)
private val PictureFill get() = if (Pc.light) Color(0xFFF0F0F0) else Color(0xFF333333)
private val GrabLine get() = if (Pc.light) Color(0xFF909090) else Color(0x80BFBFBF)
private val TitleInk get() = if (Pc.light) Color(0xFF3A3A3A) else Color(0xFFC5C5C5)
private val CloseFill get() = if (Pc.light) Color(0xFFFAFAFA) else Color(0x94181818)
private val CloseEdge get() = if (Pc.light) Color(0xFFE0E0E0) else Color(0x80515151)
private val CloseInk get() = if (Pc.light) Color(0xFF595959) else Color(0xFFA5A5A5)
private val SegmentTrack get() = if (Pc.light) Color(0xFFD7D7D7) else Color(0x17FFFFFF)
private val ImportFill get() = if (Pc.light) Color(0xFFD7D7D7) else Color(0xFF4D4D4D)
private val Muted get() = if (Pc.light) Color(0xFF3B3B3B) else Color(0xFFAAAAAA)
// the bars over the picture: as thin as their buttons allow, so the picture has the room
private val TopBarHeight = 30.dp
private val BottomBarHeight = 45.dp

/// The bar's room kept clear at its end for the resize grip: the grip itself, its 4dp off the edge,
/// and 4dp of air, so the mode row never runs under it however narrow the window is made.
private val ModeRowClear = 44.dp
private val ReferenceCorner = 24.dp
/** The room the size handles' touches have, around the window's bottom corners. */
private val HandleSide = 76.dp
/** The grip at the window's top left: a drag there moves it, the bars shown or not. */
private val GrabWidth = 76.dp
private val GrabHeight = 24.dp
/** The window's bottom edge, a drag there sizing it. */
private val SizeEdge = 22.dp

/** How many pixels a picture's longer side has as the bars' glass: drawn back up, that's its blur. */
private const val GlassSide = 24

/**
 * The reference windows: each the whole canvas as it is, or a picture to work from, floating over
 * the canvas. Its grab line drags it; the round button closes it (the artwork's own: Reference
 * off); handles over its bottom corners size it. Its bars lie over the picture, and a tap on it
 * slides them away and back. While a plugin lets more than one be open, + opens another.
 */
@Composable
fun BoxScope.ReferenceWindow(vm: CanvasViewModel) {
    for (w in vm.referenceWindows) {
        androidx.compose.runtime.key(w) {
            // it fades in where it is, and out when closed; over the whole screen, since the fade
            // draws into a buffer its own size and the window sits away from the corner. Crop and
            // Resize puts it away while it is open, and it comes back after
            androidx.compose.animation.AnimatedVisibility(
                w.on && vm.cropRect == null,
                Modifier.matchParentSize(),
                enter = androidx.compose.animation.fadeIn(Motion.referenceFade()),
                exit = androidx.compose.animation.fadeOut(Motion.referenceFade()),
            ) {
                ReferenceWindowContent(vm, w)
                // faded out: a hidden window lets its picture go
                androidx.compose.runtime.DisposableEffect(w) { onDispose { w.gone() } }
            }
        }
    }
}

/**
 * The grip in the window's bottom bar that sizes it: a drag out or down makes it bigger, in or up
 * smaller, in the bar the mode buttons already take touches in. It is a child of the bar rather
 * than a corner of the window, so nothing the window clips, and nothing drawn over its edge, can
 * take the press from it.
 */
@Composable
private fun ReferenceResizeGrip(w: CanvasViewModel.ReferenceWindow, modifier: Modifier = Modifier) {
    val density = LocalDensity.current
    Box(
        modifier.size(36.dp).clip(CircleShape).background(CloseFill).border(1.dp, CloseEdge, CircleShape)
            .followsFingerInRoot { _, by ->
                w.resize(with(density) { by.x.toDp() }, with(density) { by.y.toDp() }, fromLeft = false)
            },
        contentAlignment = Alignment.Center,
    ) {
        androidx.compose.foundation.Canvas(Modifier.size(16.dp)) {
            val stroke = 1.8.dp.toPx()
            val a = size.minDimension
            val round = androidx.compose.ui.graphics.StrokeCap.Round
            // a line out of the corner, an arrowhead at each end
            drawLine(CloseInk, Offset(0f, a), Offset(a, 0f), stroke, cap = round)
            drawLine(CloseInk, Offset(a * 0.42f, 0f), Offset(a, 0f), stroke, cap = round)
            drawLine(CloseInk, Offset(a, 0f), Offset(a, a * 0.42f), stroke, cap = round)
            drawLine(CloseInk, Offset(0f, a * 0.58f), Offset(0f, a), stroke, cap = round)
            drawLine(CloseInk, Offset(0f, a), Offset(a * 0.58f, a), stroke, cap = round)
        }
    }
}

/** Touches here go no further: not to the picture under a bar. */
private fun Modifier.ownTouches(): Modifier = pointerInput(Unit) {
    awaitEachGesture { awaitFirstDown(requireUnconsumed = false).consume() }
}

/** [picture] made a few pixels across, inside a clear pixel so that its edge blurs too: the bars' glass. */
private fun glassOf(picture: ImageBitmap): ImageBitmap {
    val scale = GlassSide.toFloat() / maxOf(picture.width, picture.height)
    val (w, h) = (picture.width * scale).roundToInt().coerceAtLeast(1) to (picture.height * scale).roundToInt().coerceAtLeast(1)
    val out = android.graphics.Bitmap.createBitmap(w + 2, h + 2, android.graphics.Bitmap.Config.ARGB_8888)
    val paint = android.graphics.Paint(android.graphics.Paint.FILTER_BITMAP_FLAG)
    android.graphics.Canvas(out).drawBitmap(picture.asAndroidBitmap(), null, android.graphics.Rect(1, 1, w + 1, h + 1), paint)
    return out.asImageBitmap()
}

/**
 * A drag that follows the finger in the screen's own coordinates. The window moves under the
 * finger as it is dragged, so a drag measured inside it would come back short, and in an
 * interface laid out right to left a drag measured inside it comes back the wrong way round:
 * both are measured here from where the finger is on the screen, so the window goes the way the
 * finger goes, whichever way the interface runs.
 */
@Composable
private fun Modifier.followsFingerInRoot(onStart: () -> Unit = {}, onEnd: () -> Unit = {}, onDrag: (total: Offset, by: Offset) -> Unit): Modifier {
    val coords = remember { arrayOfNulls<androidx.compose.ui.layout.LayoutCoordinates>(1) }
    return this
        .onGloballyPositioned { coords[0] = it }
        .pointerInput(Unit) {
            awaitEachGesture {
                val down = awaitFirstDown()
                down.consume()
                onStart()
                var last = coords[0]?.localToRoot(down.position)
                var total = Offset.Zero
                while (true) {
                    val e = awaitPointerEvent()
                    val c = e.changes.firstOrNull { it.id == down.id } ?: break
                    if (!c.pressed) break
                    c.consume()
                    val now = coords[0]?.localToRoot(c.position) ?: continue
                    val from = last
                    if (from != null) {
                        val by = now - from
                        total += by
                        onDrag(total, by)
                    }
                    last = now
                }
                onEnd()
            }
        }
}

@Composable
private fun ReferenceWindowContent(vm: CanvasViewModel, w: CanvasViewModel.ReferenceWindow) {
    val density = LocalDensity.current
    val config = LocalConfiguration.current
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri -> uri?.let(w::importPicture) }
    val picture = w.shown
    val tall = TopBarHeight + picture.height + BottomBarHeight
    // the first time in the middle near the bottom of the screen; then kept on it, and no bigger
    SideEffect {
        with(density) { w.place(config.screenWidthDp.dp.toPx(), config.screenHeightDp.dp.toPx(), (TopBarHeight + BottomBarHeight).toPx()) }
    }
    val at = w.offset.takeIf { it != Offset.Unspecified } ?: Offset.Zero
    // the artwork's own window, for the floating panels to snap against while a plugin lays them out
    if (w.index == 0) {
        val rect = io.github.artcraftandroid.procraft.core.LayoutRect(at.x / density.density, at.y / density.density, picture.width.value, tall.value)
        SideEffect { vm.tellReference(rect) }
        androidx.compose.runtime.DisposableEffect(Unit) { onDispose { vm.tellReference(null) } }
    }
    // room around the window for the handles, which reach past its corners (touches outside a
    // layout's bounds don't reach it)
    val margin = HandleSide / 2 - 12.dp
    val below = HandleSide / 2 - 15.dp
    val barsShown = androidx.compose.animation.core.animateFloatAsState(if (w.barsHidden) 0f else 1f, Motion.bars(), label = "reference bars").value
    // placed at the screen's own coordinates, so the window goes where it is dragged: an offset
    // inside a right-to-left interface comes back mirrored, which sent it the other way
    androidx.compose.ui.layout.Layout(
        modifier = Modifier.fillMaxSize(),
        content = {
        Box(
            Modifier.padding(start = margin, end = margin, bottom = below).size(picture.width, tall).shadow(18.dp, RoundedCornerShape(ReferenceCorner)).clip(RoundedCornerShape(ReferenceCorner)).background(PictureFill),
            // (its own left is the window's left however the interface runs: a size handle is
            // placed from it, and the left one has to be the left one)
            contentAlignment = androidx.compose.ui.AbsoluteAlignment.TopLeft,
        ) {
            // the picture: the whole window's, under the bars. A tap hides them or brings them
            // back; a finger moves it, two zoom and move it, a finger held still picks a colour
            // from it; touches here never reach the canvas under the window
            val shown = when (w.mode) {
                CanvasViewModel.ReferenceMode.CANVAS, CanvasViewModel.ReferenceMode.MODEL -> w.canvas
                CanvasViewModel.ReferenceMode.IMAGE -> w.image
            }
            val view = if (w.mode == CanvasViewModel.ReferenceMode.IMAGE) w.imageView else w.canvasView
            val glass = remember(shown) { shown?.let(::glassOf) }
            // where the picture's area is, read when a finger picks (kept as the layout itself, so a
            // window dragged since is never read where it was)
            val area = remember { arrayOfNulls<androidx.compose.ui.layout.LayoutCoordinates>(1) }
            // (the loupe's place in the interface: in the window, less what it keeps clear of)
            val corner = LocalClearance.current.corner
            val toScreen = { p: Offset -> area[0]?.takeIf { it.isAttached }?.localToRoot(p)?.minus(corner) ?: p }
            Box(
                Modifier.fillMaxSize().clipToBounds()
                    .onGloballyPositioned { area[0] = it }
                    .pointerInput(shown) { pictureGestures(vm, w, shown, toScreen) },
                contentAlignment = Alignment.Center,
            ) {
                if (shown != null) {
                    Canvas(Modifier.fillMaxSize()) {
                        val r = io.github.artcraftandroid.procraft.core.referencePictureRect(view, pictureSizes(size.width, size.height, shown))
                        // the canvas's pixels crisp from 100%, as on the canvas
                        val crisp = w.mode == CanvasViewModel.ReferenceMode.CANVAS && w.canvasWhole && r[2] >= shown.width * this.density * 0.999f
                        // turned by hand, it shows turned about its own middle, which stays where it is
                        val degrees = if (view.turn.isFinite()) Math.toDegrees(view.turn.toDouble()).toFloat() else 0f
                        rotate(degrees, Offset(r[0] + r[2] / 2f, r[1] + r[3] / 2f)) {
                            drawImage(
                                shown,
                                dstOffset = IntOffset(r[0].roundToInt(), r[1].roundToInt()),
                                dstSize = IntSize(r[2].roundToInt(), r[3].roundToInt()),
                                filterQuality = if (crisp) androidx.compose.ui.graphics.FilterQuality.None else androidx.compose.ui.graphics.FilterQuality.Low,
                            )
                            // the phone's frame, drawn inside this same turn: a picture turned by
                            // hand carries its frame with it, rather than leaving the frame upright
                            // over an artwork that is not
                        // the phone's frame: the part of the canvas the screen shows now, as its share
                        // of the artwork, put at that same share of what the window shows, so the
                        // canvas and a picture imported both say where he is
                        // (a model's texture shown flat counts: the window's picture is then what
                        // the screen shows, so the frame is exact there too)
                        if (w.mode != CanvasViewModel.ReferenceMode.MODEL || vm.modelFlat) {
                            val (canvasWidth, canvasHeight) = vm.canvasSize()
                            val screenWidth = with(density) { config.screenWidthDp.dp.toPx() }
                            val screenHeight = with(density) { config.screenHeightDp.dp.toPx() }
                            val onScreen = listOf(Offset(0f, 0f), Offset(screenWidth, 0f), Offset(screenWidth, screenHeight), Offset(0f, screenHeight))
                                .map { vm.windowToCanvas(it) }
                            if (canvasWidth > 0 && canvasHeight > 0 && onScreen.none { it == null }) {
                                fun inWindow(p: Offset) = Offset(
                                    r[0] + p.x / canvasWidth * r[2],
                                    r[1] + p.y / canvasHeight * r[3],
                                )
                                val corners = onScreen.map { inWindow(it!!) }
                                val frame = androidx.compose.ui.graphics.Path().apply {
                                    moveTo(corners[0].x, corners[0].y)
                                    for (i in 1..3) lineTo(corners[i].x, corners[i].y)
                                    close()
                                }
                                // zoomed right in, the frame is small on a big picture: filled so it
                                // reads, and drawn thinner so it stays a frame and not a blob
                                val across = minOf(
                                    corners.maxOf { it.x } - corners.minOf { it.x },
                                    corners.maxOf { it.y } - corners.minOf { it.y },
                                )
                                val small = across < 16.dp.toPx()
                                if (small) drawPath(frame, Color(0x3DFFFFFF))
                                drawPath(frame, Color(0x66000000), style = androidx.compose.ui.graphics.drawscope.Stroke((if (small) 3.dp else 4.dp).toPx(), join = androidx.compose.ui.graphics.StrokeJoin.Round))
                                drawPath(frame, Color(0xF2FFFFFF), style = androidx.compose.ui.graphics.drawscope.Stroke((if (small) 1.dp else 2.dp).toPx(), join = androidx.compose.ui.graphics.StrokeJoin.Round))
                            }
                        }
                        }
                    }
                }
                when (w.mode) {
                    CanvasViewModel.ReferenceMode.CANVAS, CanvasViewModel.ReferenceMode.MODEL -> Unit
                    CanvasViewModel.ReferenceMode.IMAGE -> {
                        // (not while its picture is being read to show)
                        if (w.image == null && !w.readingPicture) {
                            Box(
                                Modifier.width(180.dp).height(60.dp).clip(RoundedCornerShape(30.dp)).background(ImportFill)
                                    .clickable { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) },
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(t("Import Image"), color = Muted, fontSize = 16.sp)
                            }
                        }
                    }
                }
            }
            // what a bar at [top] (window pixels) has behind it: the window, and the picture blurred
            fun Modifier.overPicture(top: Float) = background(PictureFill).drawBehind {
                if (shown == null || glass == null) return@drawBehind
                val window = with(density) { Offset(picture.width.toPx(), tall.toPx()) }
                val r = io.github.artcraftandroid.procraft.core.referencePictureRect(view, pictureSizes(window.x, window.y, shown))
                val (px, py) = r[2] / (glass.width - 2) to r[3] / (glass.height - 2)
                drawImage(
                    glass,
                    dstOffset = IntOffset((r[0] - px).roundToInt(), (r[1] - py - top).roundToInt()),
                    dstSize = IntSize((r[2] + px * 2).roundToInt(), (r[3] + py * 2).roundToInt()),
                    filterQuality = androidx.compose.ui.graphics.FilterQuality.Low,
                )
            }.background(BarFill)
            val (topSlide, bottomSlide) = with(density) { -TopBarHeight.toPx() * (1f - barsShown) to (BottomBarHeight.toPx() + 1f) * (1f - barsShown) }
            Box(Modifier.offset { IntOffset(0, topSlide.roundToInt()) }.fillMaxWidth().height(TopBarHeight).clipToBounds().overPicture(topSlide).ownTouches()) {
                // its buttons at the far end, small: the grip at the other end moves the window
                Row(Modifier.align(Alignment.CenterEnd).padding(end = 6.dp), horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (w.mode == CanvasViewModel.ReferenceMode.IMAGE && w.image != null) {
                        Text(t("Clear"), color = Pc.Accent, fontSize = 12.sp, modifier = Modifier.clickable { w.clear() }.padding(5.dp))
                        Text(t("Import"), color = Pc.Accent, fontSize = 12.sp, modifier = Modifier.clickable { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }.padding(5.dp))
                    }
                    // another window, while a plugin lets more be open
                    if (vm.referenceWindows.size < vm.referenceWindowsAllowed) {
                        Box(
                            Modifier.size(28.dp).clip(CircleShape).background(CloseFill).border(1.dp, CloseEdge, CircleShape)
                                .clickable { vm.addReferenceWindow(w) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(PcIcons.Add, contentDescription = t("Another reference window"), tint = CloseInk, modifier = Modifier.size(18.dp))
                        }
                    }
                    Box(
                        Modifier.size(28.dp).clip(CircleShape).background(CloseFill).border(1.dp, CloseEdge, CircleShape).clickable { vm.closeReferenceWindow(w) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(PcIcons.Cross, contentDescription = t("Close"), tint = CloseInk, modifier = Modifier.size(14.dp))
                    }
                }
            }
            val bottomTop = with(density) { (tall - BottomBarHeight).toPx() } + bottomSlide
            Box(
                Modifier.align(Alignment.BottomStart).offset { IntOffset(0, bottomSlide.roundToInt()) }.fillMaxWidth().height(BottomBarHeight).clipToBounds().overPicture(bottomTop).ownTouches(),
                contentAlignment = Alignment.Center,
            ) {
                // the mode row keeps clear of the grip at every width: it is centred in what is left
                // of the bar beside the grip, and narrows rather than running under it
                Box(Modifier.fillMaxSize().padding(end = ModeRowClear), contentAlignment = Alignment.Center) {
                Row(
                    Modifier.widthIn(max = 270.dp).fillMaxWidth().height(35.dp).clip(CircleShape).background(SegmentTrack).padding(2.dp),
                    horizontalArrangement = Arrangement.spacedBy(11.dp),
                ) {
                    // on a model the third is the model itself; no Face without face tracking
                    val kinds = listOf(CanvasViewModel.ReferenceMode.CANVAS to t("Canvas"), CanvasViewModel.ReferenceMode.IMAGE to t("Image")) +
                        listOfNotNull((CanvasViewModel.ReferenceMode.MODEL to "3D").takeIf { vm.modelOpen && w.index == 0 })
                    for ((mode, label) in kinds) {
                        val on = w.mode == mode
                        Box(
                            Modifier.weight(1f).fillMaxHeight().clip(CircleShape).background(if (on) Pc.Accent else Color.Transparent)
                                .clickable { w.changeMode(mode) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(label, color = if (on) Color.White else TitleInk, fontSize = 15.sp, maxLines = 1)
                        }
                    }
                }
                }
                // an added way to size the window: a grip in the bar, a drag out or down making it
                // bigger and in or up smaller. The corner handles stay as they are.
                ReferenceResizeGrip(w, Modifier.align(Alignment.CenterEnd).padding(end = 4.dp))
            }
            // the window's bottom edge sizes it: a finger there makes it taller or shorter
            Box(
                Modifier.align(Alignment.BottomStart).padding(bottom = BottomBarHeight).fillMaxWidth().height(SizeEdge)
                    .followsFingerInRoot { _, by -> w.resize(0.dp, with(density) { by.y.toDp() }, fromLeft = false) },
                contentAlignment = Alignment.Center,
            ) {
                Box(Modifier.size(44.dp, 4.dp).clip(CircleShape).background(GrabLine))
            }
            // the grab line stays when the bars go, and dragging by it moves the window
            Box(
                Modifier.align(Alignment.TopStart).width(GrabWidth).height(GrabHeight)
                    .followsFingerInRoot(onStart = { w.hold() }, onEnd = { w.letGo() }) { total, by -> w.drag(total, by) },
            ) {
                Box(Modifier.padding(start = 14.dp).size(44.dp, 4.dp).clip(CircleShape).background(GrabLine))
            }
            // the size handles, seen: two strokes at each bottom corner, on a darker one so they
            // read on any picture, over the bars or not
            Canvas(Modifier.fillMaxSize()) {
                val arm = 15.dp.toPx()
                val inset = 10.dp.toPx()
                // the picture area's corners: above the bottom bar, and at the window's own when it goes
                val bottom = size.height - BottomBarHeight.toPx() * barsShown - inset
                fun mark(x: Float, dir: Float) {
                    val path = androidx.compose.ui.graphics.Path().apply {
                        moveTo(x + dir * arm, bottom)
                        lineTo(x, bottom)
                        lineTo(x, bottom - arm)
                    }
                    drawPath(path, Color(0x59000000), style = androidx.compose.ui.graphics.drawscope.Stroke(4.5.dp.toPx(), cap = androidx.compose.ui.graphics.StrokeCap.Round))
                    drawPath(path, Color(0xE6FFFFFF), style = androidx.compose.ui.graphics.drawscope.Stroke(2.5.dp.toPx(), cap = androidx.compose.ui.graphics.StrokeCap.Round))
                }
                mark(inset, 1f)
                mark(size.width - inset, -1f)
            }
        }
        // the size handles, unseen, centred 12 in from the window's bottom corners and 15 up
        for (left in listOf(true, false)) {
            // both sit inside the window: it clips its own children, so a handle that reached
            // past its edge took no touches in the part that hung outside it
            val x = if (left) 0.dp else picture.width - HandleSide
            Box(
                // the left handle stays on the left however the interface is laid out
                Modifier.absoluteOffset(x = x, y = tall - BottomBarHeight * barsShown - 15.dp - HandleSide / 2).size(HandleSide)
                    .followsFingerInRoot { _, by ->
                        w.resize(with(density) { by.x.toDp() }, with(density) { by.y.toDp() }, fromLeft = left)
                    },
            )
        }
        },
    ) { measurables, constraints ->
        val child = measurables.first().measure(androidx.compose.ui.unit.Constraints())
        layout(constraints.maxWidth, constraints.maxHeight) {
            child.place(at.x.roundToInt() - margin.roundToPx(), at.y.roundToInt())
        }
    }
}

/** The window's picture area ([width] × [height] pixels) and [picture]'s size, for the core's view of it. */
private fun pictureSizes(width: Float, height: Float, picture: ImageBitmap) =
    io.github.artcraftandroid.procraft.core.ReferenceSizes(width, height, picture.width.toFloat(), picture.height.toFloat())

/**
 * Touches on the window's [picture] (none: an empty window): a tap hides the bars or brings them
 * back, two fit the picture; a finger held still for the eyedropper's delay picks a colour from it,
 * following the finger until it lets go; a finger moves it, two zoom and move it. [toScreen] turns
 * a point in the picture's area into one in the window, for the loupe.
 */
private suspend fun PointerInputScope.pictureGestures(vm: CanvasViewModel, w: CanvasViewModel.ReferenceWindow, picture: ImageBitmap?, toScreen: (Offset) -> Offset) {
    awaitEachGesture {
        val first = awaitFirstDown(requireUnconsumed = false)
        first.consume()
        val sizes = picture?.let { pictureSizes(size.width.toFloat(), size.height.toFloat(), it) }
        val hold = if (picture == null) Long.MAX_VALUE else (vm.gestures.delay(io.github.artcraftandroid.procraft.core.GesturePurpose.EYEDROPPER) * 1000f).toLong().coerceAtLeast(1L)
        val slop = viewConfiguration.touchSlop
        var fingers = 1
        var moved = false
        // held still (no other finger, not moved) until the delay is up: null
        val ended = withTimeoutOrNull(hold) {
            while (true) {
                val e = awaitPointerEvent()
                e.changes.forEach { it.consume() }
                val down = e.changes.filter { it.pressed }
                fingers = down.size
                moved = down.size > 1 || down.any { (it.position - first.position).getDistance() > slop }
                if (down.size != 1 || moved) break
            }
            true
        }
        if (ended == null && picture != null && sizes != null) {
            fun pickAt(p: Offset) {
                val view = if (w.mode == CanvasViewModel.ReferenceMode.IMAGE) w.imageView else w.canvasView
                val at = io.github.artcraftandroid.procraft.core.referencePicturePoint(view, sizes, p.x, p.y) ?: return
                vm.pickReference(picture, at[0], at[1], at[2], toScreen(p), pen = first.type == androidx.compose.ui.input.pointer.PointerType.Stylus)
            }
            pickAt(first.position)
            while (true) {
                val e = awaitPointerEvent()
                e.changes.forEach { it.consume() }
                val finger = e.changes.firstOrNull { it.id == first.id }
                if (finger == null || !finger.pressed) break
                pickAt(finger.position)
            }
            if (vm.picking != null) vm.finishPick()
            return@awaitEachGesture
        }
        // lifted where it landed: a tap, or the first of two
        if (!moved) {
            val second = withTimeoutOrNull(viewConfiguration.doubleTapTimeoutMillis) { awaitFirstDown(requireUnconsumed = false) }
            second?.consume()
            if (second == null) w.toggleBars() else w.fit()
            return@awaitEachGesture
        }
        // until every finger lets go, they move the picture and two or more zoom it
        while (fingers > 0) {
            val e = awaitPointerEvent()
            e.changes.forEach { it.consume() }
            val down = e.changes.filter { it.pressed }
            fingers = down.size
            val both = down.filter { it.previousPressed }
            if (both.isEmpty() || sizes == null) continue
            val before = both.fold(Offset.Zero) { a, c -> a + c.previousPosition } / both.size.toFloat()
            val after = both.fold(Offset.Zero) { a, c -> a + c.position } / both.size.toFloat()
            val apartBefore = both.sumOf { (it.previousPosition - before).getDistance().toDouble() }.toFloat()
            val apartAfter = both.sumOf { (it.position - after).getDistance().toDouble() }.toFloat()
            // two fingers turning round each other turn the picture as they go (screen angles are
            // clockwise already, as the picture's own turn is)
            if (both.size == 2) {
                val one = both[0]
                val was = kotlin.math.atan2(one.previousPosition.y - before.y, one.previousPosition.x - before.x)
                val now = kotlin.math.atan2(one.position.y - after.y, one.position.x - after.x)
                var turned = now - was
                if (turned > Math.PI) turned -= (2.0 * Math.PI).toFloat()
                if (turned < -Math.PI) turned += (2.0 * Math.PI).toFloat()
                w.turn(sizes, turned)
            }
            w.pinch(sizes, before, after, if (apartBefore > 0f) apartAfter / apartBefore else 1f)
        }
    }
}
