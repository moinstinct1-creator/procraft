package io.github.artcraftandroid.procraft.ui

import androidx.compose.ui.unit.dp
import io.github.artcraftandroid.procraft.canvas.CanvasViewModel

/** What artworks picked in the stack named [stack] (none: the gallery itself) are named as one PDF. */
internal fun galleryShareName(stack: String?): String = stack ?: CanvasViewModel.GROUP_NAME

/** How far across a finger must go before a cell's actions are swiped open, or put away. */
internal val SwipeAcross = 48.dp

/** The least of either side of the screen a cell leaves to the system's back gesture. */
internal val BackEdge = 24.dp

/**
 * Whether a finger that went down at [downX] in the window is the system's to take: the band at
 * either side of the screen belongs to the back gesture, so a cell leaves a swipe that starts there
 * alone and the system still gets it.
 */
internal fun inBackEdge(downX: Float, width: Float, edge: Float): Boolean =
    downX <= edge || downX >= width - edge

/**
 * A drag [dx] across and [dy] down on a gallery cell (an artwork's or a stack's), not while
 * selecting, swipes it: left opens its actions (true), right puts them away (false); null for a
 * drag mostly up or down, and for one that has not gone [across] far enough to be a swipe at all.
 */
internal fun swipeOpens(dx: Float, dy: Float, selecting: Boolean, across: Float = 0f): Boolean? =
    if (selecting || kotlin.math.abs(dx) < across || kotlin.math.abs(dx) <= kotlin.math.abs(dy)) null else dx < 0f
