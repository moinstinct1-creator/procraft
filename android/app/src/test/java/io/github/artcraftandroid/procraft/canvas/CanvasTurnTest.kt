package io.github.artcraftandroid.procraft.canvas

import android.view.Surface
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CanvasTurnTest {
    @Test
    fun turningWithTheScreenNeverTurnsTheCanvasBack() {
        for (from in ROTATIONS) for (to in ROTATIONS) {
            assertFalse("$from -> $to", followsTurn(from, to, turnsWithScreen = true))
        }
    }

    @Test
    fun keepingItsPlaceTurnsTheCanvasBackWhenTheDisplayTurns() {
        assertTrue(followsTurn(Surface.ROTATION_0, Surface.ROTATION_90, turnsWithScreen = false))
        assertTrue(followsTurn(Surface.ROTATION_90, Surface.ROTATION_0, turnsWithScreen = false))
        assertTrue(followsTurn(Surface.ROTATION_270, Surface.ROTATION_180, turnsWithScreen = false))
    }

    @Test
    fun aSurfaceChangeWithoutATurnTurnsNothing() {
        for (r in ROTATIONS) {
            assertFalse("$r -> $r", followsTurn(r, r, turnsWithScreen = false))
            assertFalse("$r -> $r", followsTurn(r, r, turnsWithScreen = true))
        }
    }

    private companion object {
        val ROTATIONS = listOf(Surface.ROTATION_0, Surface.ROTATION_90, Surface.ROTATION_180, Surface.ROTATION_270)
    }
}
