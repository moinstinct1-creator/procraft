package io.github.artcraftandroid.procraft.ui

import android.os.SystemClock
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput

/** The moment now, for [rememberOpenedAt]. */
internal fun nowMs(): Long = SystemClock.uptimeMillis()

/** When the calling composable first came up, for [deliberateTap]. */
@Composable
internal fun rememberOpenedAt(): Long = remember { nowMs() }

/**
 * A tap that does something only when it is the screen's own: the finger must have gone down at
 * least [settleMs] after [openedAt] (see [tapIsDeliberate]). A gesture carried over from before the
 * screen came up is swallowed here, so it reaches neither this control nor anything behind it.
 *
 * It stays a [clickable]: the same semantics and role as every other button, so a screen reader's
 * activation, a switch or a keyboard still works it, and the ripple shows as it always did. Only the
 * touch that began too early is refused.
 */
internal fun Modifier.deliberateTap(
    openedAt: Long,
    settleMs: Long = OPENING_SETTLE_MS,
    onClick: () -> Unit,
): Modifier = clickable(onClick = onClick).pointerInput(openedAt, settleMs) {
    awaitEachGesture {
        // (the inner of the two: this sees the down before the clickable outside it does)
        val down = awaitFirstDown(requireUnconsumed = false)
        if (tapIsDeliberate(down.uptimeMillis, openedAt, settleMs)) return@awaitEachGesture
        // a finger that was on the glass before this control was: nothing of the gesture counts
        down.consume()
        var pressed = true
        while (pressed) {
            val event = awaitPointerEvent()
            event.changes.forEach { it.consume() }
            pressed = event.changes.any { it.pressed }
        }
    }
}

/**
 * A screen that comes up under the finger that opened it: the first complete gesture after it
 * appears is taken whole — its down and its up — so a finger that is already on the glass, or a
 * second tap in the same place before the screen has been read, can never land on anything the new
 * screen has put there. Every gesture after that first one is answered as usual.
 *
 * [deliberateTap] covers the finger that went down before the screen existed; this covers the one
 * that goes down again too soon, on the very spot the control arrived at.
 */
@Composable
internal fun Modifier.swallowOpeningGesture(enabled: Boolean = true): Modifier {
    val done = remember { mutableStateOf(false) }
    if (!enabled || done.value) return this
    return this.pointerInput(done.value) {
        // the restart this state causes must not take a second gesture
        if (done.value) return@pointerInput
        awaitEachGesture {
            // taken on the Initial pass, before anything under this point sees it
            var pressed = true
            while (pressed) {
                val event = awaitPointerEvent(PointerEventPass.Initial)
                event.changes.forEach { it.consume() }
                pressed = event.changes.any { it.pressed }
            }
            done.value = true
        }
    }
}
