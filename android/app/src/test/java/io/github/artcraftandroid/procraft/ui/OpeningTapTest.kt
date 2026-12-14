package io.github.artcraftandroid.procraft.ui

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * What may act on a screen that has just come up: the tap that opened it, or a finger already on the
 * glass for what came before, must never be the one that takes something away.
 */
class OpeningTapTest {
    private val openedAt = 10_000L

    @Test
    fun theTapThatOpenedTheScreenIsNotTheScreensOwn() {
        // the finger went down before the screen existed
        assertFalse(tapIsDeliberate(downAt = 9_900L, openedAt = openedAt))
        // and the one that ended as it arrived, a moment after
        assertFalse(tapIsDeliberate(downAt = 10_001L, openedAt = openedAt))
        assertFalse(tapIsDeliberate(downAt = 10_349L, openedAt = openedAt))
    }

    @Test
    fun aFingerThatWentDownOnceTheScreenHadSettledIsItsOwn() {
        assertTrue(tapIsDeliberate(downAt = 10_350L, openedAt = openedAt))
        assertTrue(tapIsDeliberate(downAt = 12_000L, openedAt = openedAt))
    }

    @Test
    fun theSameFingerCarriedOverIsRefusedHoweverLateItLifts() {
        // Android keeps the down time of the finger that began the gesture, so a tap carried over
        // from the window before is refused even when it ends a second later
        assertFalse(tapIsDeliberate(downAt = 9_800L, openedAt = openedAt, settleMs = 350L))
        // and a longer settle refuses more, never less
        assertFalse(tapIsDeliberate(downAt = 10_400L, openedAt = openedAt, settleMs = 500L))
        assertTrue(tapIsDeliberate(downAt = 10_500L, openedAt = openedAt, settleMs = 500L))
    }

    @Test
    fun aScreenThatHasBeenUpAWhileAnswersAtOnce() {
        // nothing waits once the screen has settled: a tap an hour later is a tap
        assertTrue(tapIsDeliberate(downAt = 3_600_000L, openedAt = openedAt))
    }
}
