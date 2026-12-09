package io.github.artcraftandroid.procraft.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.artcraftandroid.procraft.canvas.CanvasViewModel
import io.github.artcraftandroid.procraft.i18n.t
import kotlin.math.roundToInt

private val CompanionWidth = 432.dp
private val CompanionHeight = 89.dp
private val CompanionFill = Color(0xE6404040)
private val CompanionInk = Color(0xFFBEBEBE)
private val CompanionGrab = Color(0xFF8A8A8A)
private val CompanionButtonGap = 4.dp
/** Room the bar keeps clear of the screen's own edges. */
private val CompanionMargin = 8.dp

/** Where the bar sits at first: its middle across the screen and this far down it. */
private const val COMPANION_START_Y = 0.54f

/**
 * The single touch gestures companion: a floating bar standing in for gestures that need more
 * than one finger. Undo, redo, Zoom and Move (while one is on, a finger dragged on the canvas zooms
 * or moves it), and Fit Canvas; the x at its end puts it away (the same setting as Preferences').
 * Dragged by its top edge, and never wider than the screen it floats on.
 */
@Composable
fun BoxScope.TouchCompanion(vm: CanvasViewModel) {
    if (!vm.singleTouchCompanion) return
    BoxWithConstraints(
        contentAlignment = androidx.compose.ui.AbsoluteAlignment.TopLeft,
        modifier = Modifier.fillMaxSize(),
    ) {
        val density = LocalDensity.current
        // a phone is narrower than the bar was made for: it takes the screen it has, less its edges
        val width = minOf(CompanionWidth, (maxWidth - CompanionMargin * 2).coerceAtLeast(120.dp))
        val (w, h) = with(density) { width.toPx() to CompanionHeight.toPx() }
        val (sw, sh) = with(density) { maxWidth.toPx() to maxHeight.toPx() }
        var at by remember(width) {
            mutableStateOf(Offset(((sw - w) / 2f).coerceAtLeast(0f), sh * COMPANION_START_Y - h / 2f))
        }
        Column(
            Modifier.absoluteOffset { IntOffset(at.x.roundToInt(), at.y.roundToInt()) }.size(width, CompanionHeight)
                .shadow(16.dp, RoundedCornerShape(30.dp)).clip(RoundedCornerShape(30.dp)).background(CompanionFill),
        ) {
            // the grab line, and the strip it sits in, drags the bar about, kept on the screen
            Box(
                Modifier.fillMaxWidth().height(24.dp).pointerInput(sw, sh, w, h) {
                    detectDragGestures { change, amount ->
                        change.consume()
                        at = Offset(
                            (at.x + amount.x).coerceIn(0f, (sw - w).coerceAtLeast(0f)),
                            (at.y + amount.y).coerceIn(0f, (sh - h).coerceAtLeast(0f)),
                        )
                    }
                },
                contentAlignment = Alignment.Center,
            ) {
                Box(Modifier.size(40.dp, 5.dp).clip(CircleShape).background(CompanionGrab))
            }
            Row(
                Modifier.fillMaxWidth().padding(start = 6.dp, end = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                // held, Undo clears the current layer instead
                CompanionButton(Modifier.weight(1f), PcIcons.Undo, t("Undo"), false, 30.dp, onHold = { vm.clearCurrentLayer() }) { vm.undo() }
                Spacer(Modifier.width(CompanionButtonGap))
                CompanionButton(Modifier.weight(1f), PcIcons.Redo, t("Redo"), false, 30.dp) { vm.redo() }
                Spacer(Modifier.width(CompanionButtonGap))
                CompanionButton(Modifier.weight(1f), PcIcons.Zoom, t("Zoom"), vm.companionMode == CanvasViewModel.CompanionMode.ZOOM, 22.dp) {
                    vm.toggleCompanionMode(CanvasViewModel.CompanionMode.ZOOM)
                }
                Spacer(Modifier.width(CompanionButtonGap))
                CompanionButton(Modifier.weight(1f), PcIcons.MoveCanvas, t("Move"), vm.companionMode == CanvasViewModel.CompanionMode.MOVE, 22.dp) {
                    vm.toggleCompanionMode(CanvasViewModel.CompanionMode.MOVE)
                }
                Spacer(Modifier.width(CompanionButtonGap))
                CompanionButton(Modifier.weight(1f), PcIcons.FitCanvas, t("Fit Canvas"), false, 22.dp) { vm.settleToFit() }
                Spacer(Modifier.width(CompanionButtonGap))
                // the way out of the bar, without going to Preferences
                Box(
                    Modifier.size(34.dp, 50.dp).clip(RoundedCornerShape(10.dp)).clickable { vm.changeSingleTouchCompanion(false) },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(PcIcons.Cross, contentDescription = t("Put the single touch bar away"), tint = CompanionInk, modifier = Modifier.size(15.dp))
                }
            }
        }
    }
}

/** A button of the bar: its icon (blue while its mode is on) over its name. */
@Composable
private fun CompanionButton(modifier: Modifier, icon: ImageVector, label: String, on: Boolean, iconSize: androidx.compose.ui.unit.Dp, onHold: (() -> Unit)? = null, onClick: () -> Unit) {
    // a hold is its own action, so a hold is never also the tap, and a tap never waits for the hold
    val touch = onHold?.let { hold ->
        Modifier.pointerInput(hold) { detectTapGestures(onLongPress = { hold() }, onTap = { onClick() }) }
    } ?: Modifier.clickable(onClick = onClick)
    Column(
        modifier.height(50.dp).clip(RoundedCornerShape(10.dp)).then(touch),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(Modifier.height(30.dp), contentAlignment = Alignment.Center) {
            Icon(icon, contentDescription = null, tint = if (on) Pc.Accent else CompanionInk, modifier = Modifier.size(iconSize))
        }
        Text(label, color = CompanionInk, fontSize = 13.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
    }
}
