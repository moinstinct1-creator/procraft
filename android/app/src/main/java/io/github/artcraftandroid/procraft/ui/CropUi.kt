package io.github.artcraftandroid.procraft.ui

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.artcraftandroid.procraft.canvas.CanvasViewModel
import io.github.artcraftandroid.procraft.i18n.t
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

// light over the dark surround; dark with the light interface
private val FrameLine get() = if (Pc.light) Color(0xCC303030) else Color(0xCCFFFFFF)
private val GridLine get() = if (Pc.light) Color(0x99606060) else Color(0x66C8C8C8)
private val Mark get() = if (Pc.light) Color(0xFF3A3A3A) else Color(0xFFD0D0D0)
// Settings: dark, or with the light interface #dbdedf behind #e4e4e6 groups, #d3d3d5 fields, dark words
private val PopoverFill get() = if (Pc.light) Color(0xF2DBDEDF) else Color(0xF21F1F1F)
private val FieldFill get() = if (Pc.light) Color(0xFFD3D3D5) else Color(0xFF242424)
private val GroupFill get() = if (Pc.light) Color(0xFFE4E4E6) else Color(0xFF2A2A2A)
private val RowLine get() = if (Pc.light) Color(0xFFD6D6D8) else Color(0xFF3A3A3A)
private val SettingsInk get() = if (Pc.light) Color(0xFF3B3B3B) else Color(0xFFD2D2D2)
private val Muted = Color(0xFF8E8E93)

/** Which part of the crop's frame a drag takes. */

/**
 * Crop and Resize: the canvas, fitted inside a margin, with a frame over it in quarters whose
 * corners and sides are dragged to change what is kept (inside it, to move it); the header with
 * Cancel, Settings, Reset and Done.
 */
@Composable
fun BoxScope.CropOverlay(vm: CanvasViewModel) {
    val rect = vm.cropRect ?: return
    // the frame's corners in the window, turned with the crop
    fun corners(r: Rect): List<Offset> {
        val c = r.center
        val (s, k) = sin(vm.cropAngle) to cos(vm.cropAngle)
        return listOf(Offset(r.left, r.top), Offset(r.right, r.top), Offset(r.right, r.bottom), Offset(r.left, r.bottom)).map { p ->
            val d = p - c
            vm.canvasToWindow(Offset(c.x + d.x * k - d.y * s, c.y + d.x * s + d.y * k))
        }
    }
    Canvas(
        Modifier.fillMaxSize().pointerInput(Unit) {
            // the core takes the part pressed and follows the drag (snapping, a locked aspect);
            // another finger kept still keeps the frame's ratio for as long as it is held; two
            // fingers that move pinch and drag the view itself, so the artwork can be shrunk into
            // the empty space round it or enlarged to place an edge
            awaitEachGesture {
                val down = awaitFirstDown()
                down.consume()
                // the frame is taken only once the touch is known to be on it: a pinch that begins
                // with one finger must not nudge the frame
                var taken = false
                fun take() {
                    if (!taken) {
                        taken = true
                        vm.cropPress(down.position)
                    }
                }
                var hold: Pair<androidx.compose.ui.input.pointer.PointerId, Offset>? = null
                var heldFrom = 0L
                var holding = false
                // two fingers are on the view: the frame is let go and takes no touch again until
                // every finger has lifted
                var onView = false
                var spread = 0f
                var middle = Offset.Zero
                fun letGo() {
                    if (holding) {
                        holding = false
                        vm.cropConstrain(false)
                    }
                    hold = null
                }
                fun pressed(event: androidx.compose.ui.input.pointer.PointerEvent) =
                    event.changes.filter { it.pressed }
                fun spreadOf(ps: List<androidx.compose.ui.input.pointer.PointerInputChange>): Float {
                    if (ps.size < 2) return 0f
                    var sum = 0f
                    var n = 0
                    for (i in ps.indices) for (j in i + 1 until ps.size) {
                        sum += (ps[i].position - ps[j].position).getDistance()
                        n++
                    }
                    return if (n == 0) 0f else sum / n
                }
                fun middleOf(ps: List<androidx.compose.ui.input.pointer.PointerInputChange>): Offset =
                    if (ps.isEmpty()) Offset.Zero else ps.fold(Offset.Zero) { a, p -> a + p.position } / ps.size.toFloat()
                while (true) {
                    val event = awaitPointerEvent()
                    val c = event.changes.firstOrNull { it.id == down.id } ?: break
                    if (!c.pressed) break
                    c.consume()
                    if (onView) {
                        val ps = pressed(event)
                        ps.forEach { it.consume() }
                        if (ps.size >= 2) {
                            val at = middleOf(ps)
                            val apart = spreadOf(ps)
                            if (spread > 0f && apart > 0f) vm.cropViewZoom(apart / spread, at)
                            if (at != middle) vm.cropViewPan(at.x - middle.x, at.y - middle.y)
                            spread = apart
                            middle = at
                        }
                        continue
                    }
                    val other = event.changes.firstOrNull { it.id != down.id && it.pressed }
                    val now = System.nanoTime() / 1_000_000
                    if (other == null) {
                        letGo()
                        take()
                        vm.cropDrag(c.position)
                    } else {
                        val seen = hold
                        val moved = if (seen == null) 0f else (other.position - seen.second).getDistance()
                        if (seen == null || seen.first != other.id) {
                            letGo()
                            hold = other.id to other.position
                            heldFrom = now
                            take()
                            vm.cropDrag(c.position)
                        } else if (!holding && moved > 8.dp.toPx()) {
                            // two fingers moving are on the view, not on the frame
                            letGo()
                            onView = true
                            vm.cropRelease()
                            val ps = pressed(event)
                            spread = spreadOf(ps)
                            middle = middleOf(ps)
                        } else if (!holding && now - heldFrom >= 200 && moved <= 8.dp.toPx()) {
                            take()
                            holding = true
                            vm.cropConstrain(true)
                        } else {
                            take()
                            vm.cropDrag(c.position)
                        }
                        other.consume()
                    }
                }
                letGo()
                vm.cropRelease()
            }
        },
    ) {
        val cs = corners(rect)
        // quarters
        for (i in 1..3) {
            val f = i / 4f
            drawLine(GridLine, cs[0] + (cs[1] - cs[0]) * f, cs[3] + (cs[2] - cs[3]) * f, 1.dp.toPx())
            drawLine(GridLine, cs[0] + (cs[3] - cs[0]) * f, cs[1] + (cs[2] - cs[1]) * f, 1.dp.toPx())
        }
        val frame = Path().apply {
            moveTo(cs[0].x, cs[0].y)
            cs.drop(1).forEach { lineTo(it.x, it.y) }
            close()
        }
        drawPath(frame, FrameLine, style = Stroke(1.dp.toPx()))
        // small marks at the corners and the sides' middles
        val arm = 10.dp.toPx()
        val w = 3.dp.toPx()
        for (i in 0..3) {
            val p = cs[i]
            val next = cs[(i + 1) % 4]
            val toNext = (next - p).let { it / it.getDistance().coerceAtLeast(1f) }
            val toPrev = (cs[(i + 3) % 4] - p).let { it / it.getDistance().coerceAtLeast(1f) }
            drawLine(Mark, p, p + toNext * arm, w, StrokeCap.Butt)
            drawLine(Mark, p, p + toPrev * arm, w, StrokeCap.Butt)
            val m = (p + next) / 2f
            drawLine(Mark, m - toNext * arm, m + toNext * arm, w, StrokeCap.Butt)
        }
    }
    SizeReadout(vm)
    ToolHeader(
        t("Crop and Resize"),
        listOf(
            ToolButton(t("Cancel")) { vm.endCrop(false) },
            ToolButton(t("Settings"), chosen = vm.cropSettingsOpen) { vm.cropSettingsOpen = !vm.cropSettingsOpen },
            ToolButton(t("Rotate")) { vm.rotateCanvasQuarter() },
            ToolButton(t("Reset")) { vm.resetCrop() },
        ),
        onDone = { vm.endCrop(true) },
        modifier = Modifier.align(Alignment.TopCenter),
    )
    // 9 from the screen's right edge, its arrow up at Settings (183 from that edge)
    if (vm.cropSettingsOpen) CropSettings(vm, Modifier.align(Alignment.TopEnd).offset(x = (-9).dp, y = 66.dp))
}

/**
 * While a corner or side of the frame is dragged: its width and height in a small box above the
 * touch, beside it away from the frame's middle (the core places it), fading as the touch lifts.
 */
@Composable
private fun BoxScope.SizeReadout(vm: CanvasViewModel) {
    val now = vm.cropReadout
    var last by remember { mutableStateOf(now) }
    if (now != null) last = now
    val shown = last ?: return
    androidx.compose.animation.AnimatedVisibility(
        now != null,
        Modifier.absoluteOffset { IntOffset(shown.x.roundToInt(), shown.y.roundToInt()) },
        enter = EnterTransition.None,
        exit = fadeOut(tween(300)),
    ) {
        Box(Modifier.size(148.dp, 54.dp).clip(RoundedCornerShape(8.dp)).background(PopoverFill)) {
            // each row's name from its left half, its value to the right; 8 either side of the middle
            ReadoutRow(t("Width"), shown.width, Modifier.align(Alignment.TopStart).padding(top = 3.dp))
            ReadoutRow(t("Height"), shown.height, Modifier.align(Alignment.TopStart).padding(top = 35.dp))
        }
    }
}

@Composable
private fun ReadoutRow(name: String, value: UInt, modifier: Modifier) {
    Row(modifier.padding(horizontal = 10.dp).fillMaxWidth().height(16.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(name, color = SettingsInk, fontSize = 13.sp, fontWeight = FontWeight.Bold, maxLines = 1, modifier = Modifier.weight(1f).padding(start = 4.dp))
        Text("$value " + t("px"), color = SettingsInk, fontSize = 13.sp, textAlign = TextAlign.End, maxLines = 1, modifier = Modifier.weight(1f).padding(start = 4.dp, end = 4.dp))
    }
}

/** The settings popover: the size (aspect locked or not), DPI, resampling, snapping, the turn. */
@Composable
private fun CropSettings(vm: CanvasViewModel, modifier: Modifier) {
    Popover(348.dp, 174.5.dp, modifier, fill = PopoverFill, corner = 24.dp) {
        Column(Modifier.padding(10.dp)) {
            Box(Modifier.height(40.dp), contentAlignment = Alignment.CenterStart) {
                Text(t("Settings"), color = SettingsInk, fontSize = 22.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(start = 14.dp))
            }
            val (w, h) = vm.cropSize
            Row(Modifier.padding(top = 10.dp).fillMaxWidth().height(44.dp).padding(horizontal = 2.dp), verticalAlignment = Alignment.CenterVertically) {
                NumberField(w.toString(), t("px"), Modifier.width(137.dp)) { it.toIntOrNull()?.let { v -> vm.changeCropSize(v, null) } }
                Box(Modifier.padding(horizontal = 8.dp).size(34.dp, 40.dp).clickable { vm.changeCropAspectLocked(!vm.cropAspectLocked) }, contentAlignment = Alignment.Center) {
                    Icon(PcIcons.Link, contentDescription = t("Aspect lock"), tint = if (vm.cropAspectLocked) Pc.Accent else SettingsInk, modifier = Modifier.size(20.dp))
                }
                NumberField(h.toString(), t("px"), Modifier.width(137.dp)) { it.toIntOrNull()?.let { v -> vm.changeCropSize(null, v) } }
            }
            Column(Modifier.padding(top = 10.dp).fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(GroupFill)) {
                Row(Modifier.fillMaxWidth().height(44.dp).padding(start = 12.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(t("DPI"), color = SettingsInk, fontSize = 17.sp, modifier = Modifier.weight(1f))
                    NumberField("%.1f".format(vm.cropDpi), null, Modifier.width(80.dp).height(36.dp)) { it.toFloatOrNull()?.let(vm::changeCropDpi) }
                }
                Box(Modifier.fillMaxWidth().height(1.dp).background(RowLine))
                SwitchRow(t("Resample canvas"), vm.cropResample, vm::changeCropResample)
                Box(Modifier.fillMaxWidth().height(1.dp).background(RowLine))
                SwitchRow(t("Snapping"), vm.cropSnapping, vm::changeCropSnapping)
            }
            Box(Modifier.padding(top = 10.dp).fillMaxWidth().height(64.dp).clip(RoundedCornerShape(14.dp)).background(GroupFill)) {
                RotationSlider(vm.cropAngle) { vm.changeCropAngle(it) }
            }
        }
    }
}

@Composable
private fun SwitchRow(label: String, on: Boolean, onChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().height(44.dp).clickable { onChange(!on) }.padding(start = 12.dp, end = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(label, color = SettingsInk, fontSize = 17.sp, modifier = Modifier.weight(1f))
        Switch(on, enabled = true)
    }
}

/** A number typed into a capsule, its unit after it; done as it is typed. */
@Composable
private fun NumberField(value: String, unit: String?, modifier: Modifier, onChange: (String) -> Unit) {
    var text by remember(value) { mutableStateOf(value) }
    val style = TextStyle(color = SettingsInk, fontSize = 17.sp, textAlign = TextAlign.Center)
    // as wide as its text (and the cursor), so the number and unit sit together in the middle
    val measurer = rememberTextMeasurer()
    val textWidth = with(LocalDensity.current) { measurer.measure(text, style).size.width.toDp() } + 2.dp
    Row(modifier.height(40.dp).clip(CircleShape).background(FieldFill).padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Center) {
        BasicTextField(
            text,
            { t ->
                text = t.filter { it.isDigit() || it == '.' }.take(7)
                onChange(text)
            },
            singleLine = true,
            textStyle = style,
            cursorBrush = SolidColor(Color.White),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            modifier = Modifier.width(textWidth),
        )
        if (unit != null) Text(" $unit", color = SettingsInk, fontSize = 17.sp)
    }
}

/** The turn, -180 to 180 degrees, dragged anywhere along the bar; a tick marks no turn. */
@Composable
private fun RotationSlider(radians: Float, onChange: (Float) -> Unit) {
    val change by rememberUpdatedState(onChange)
    val degrees = Math.toDegrees(radians.toDouble()).toFloat()
    Column(Modifier.padding(horizontal = 10.dp, vertical = 8.dp)) {
        Row {
            Text(t("Rotation"), color = SettingsInk, fontSize = 17.sp, modifier = Modifier.weight(1f))
            Text("%.1f°".format(degrees), color = SettingsInk, fontSize = 17.sp)
        }
        Box(
            Modifier.fillMaxWidth().height(22.dp).pointerInput(Unit) {
                awaitEachGesture {
                    val down = awaitFirstDown()
                    fun at(x: Float) = Math.toRadians(((x / size.width).coerceIn(0f, 1f) * 360f - 180f).let { if (abs(it) < 2f) 0f else it }.toDouble()).toFloat()
                    change(at(down.position.x))
                    while (true) {
                        val c = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: break
                        if (!c.pressed) break
                        change(at(c.position.x))
                        c.consume()
                    }
                }
            }.drawBehind {
                val y = size.height / 2f
                val h = 3.dp.toPx()
                drawRoundRect(if (Pc.light) Color(0xFFCFCFD1) else Color(0xFF555555), Offset(0f, y - h / 2f), Size(size.width, h), CornerRadius(h / 2f))
                drawLine(Muted, Offset(size.width / 2f, y - 6.dp.toPx()), Offset(size.width / 2f, y + 6.dp.toPx()), 1.dp.toPx())
                val knob = Size(26.dp.toPx(), 15.dp.toPx())
                val x = (((degrees + 180f) / 360f).coerceIn(0f, 1f) * size.width).coerceIn(knob.width / 2f, size.width - knob.width / 2f)
                drawRoundRect(Color.White, Offset(x - knob.width / 2f, y - knob.height / 2f), knob, CornerRadius(knob.height / 2f))
            },
        )
    }
}
