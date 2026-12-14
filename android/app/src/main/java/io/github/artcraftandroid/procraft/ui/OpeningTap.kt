package io.github.artcraftandroid.procraft.ui

import android.os.SystemClock
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput

/** The moment now, for [rememberOpenedAt]. */
internal fun nowMs(): Long = SystemClock.uptimeMillis()

/** When the calling composable first came up, for [deliberateTap]. */
@Composable
internal fun rememberOpenedAt(): Long = remember { nowMs() }

/**
 * A tap that does something only when it is the screen's own: the finger must have gone down at
 * least [settleMs] after [openedAt] (see [tapIsDeliberate]). Everything else is swallowed here, so a
 * gesture carried over from before the screen came up reaches nothing behind it either.
 */
internal fun Modifier.deliberateTap(
    openedAt: Long,
    settleMs: Long = OPENING_SETTLE_MS,
    onClick: () -> Unit,
): Modifier = pointerInput(openedAt, settleMs) {
    awaitEachGesture {
        val down = awaitFirstDown()
        down.consume()
        val up = waitForUpOrCancellation()
        if (up != null) {
            up.consume()
            if (tapIsDeliberate(down.uptimeMillis, openedAt, settleMs)) onClick()
        }
    }
}
