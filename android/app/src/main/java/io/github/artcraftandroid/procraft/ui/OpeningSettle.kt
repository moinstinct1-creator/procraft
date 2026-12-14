package io.github.artcraftandroid.procraft.ui

/**
 * How long after a screen (or a panel over one) comes up a tap counts as one of its own: a finger
 * that went down before that was already on the glass for what came before — the tap that opened
 * the screen, the press that dismissed the menu over it, or the same finger's ghost as the window
 * under it changed — and must not take a thing away.
 */
internal const val OPENING_SETTLE_MS = 350L

/**
 * Whether a tap whose finger went down at [downAt] is a deliberate one on something that came up at
 * [openedAt]: its finger went down after the thing it taps had been there [settleMs] at least.
 *
 * The test is the finger's own down time, not the moment the tap ends: a gesture carried over from
 * the screen before (Android moves a touch to the window under the finger when the window it began
 * in goes) keeps the down time of the finger that began it, so it is refused however long it takes.
 */
internal fun tapIsDeliberate(downAt: Long, openedAt: Long, settleMs: Long = OPENING_SETTLE_MS): Boolean =
    downAt - openedAt >= settleMs
