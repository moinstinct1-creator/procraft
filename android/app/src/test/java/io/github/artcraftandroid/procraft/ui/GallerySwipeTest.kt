package io.github.artcraftandroid.procraft.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class GallerySwipeTest {
    @Test
    fun aCellSwipedLeftOpensItsActionsAndRightPutsThemAway() {
        assertEquals(true, swipeOpens(-80f, 10f, selecting = false))
        assertEquals(false, swipeOpens(80f, -10f, selecting = false))
        // mostly down is a scroll; selecting, nothing swipes
        assertNull(swipeOpens(-30f, 60f, selecting = false))
        assertNull(swipeOpens(-80f, 0f, selecting = true))
    }

    @Test
    fun aDragShorterThanTheSwipeIsNoSwipeAtAll() {
        // 48 dp across is where a swipe counts: the short drags a finger makes while it settles,
        // or a scroll that starts on a card, leave its actions alone
        assertNull(swipeOpens(-20f, 3f, selecting = false, across = 144f))
        assertNull(swipeOpens(-143f, 3f, selecting = false, across = 144f))
        assertEquals(true, swipeOpens(-144f, 3f, selecting = false, across = 144f))
        assertEquals(false, swipeOpens(150f, -3f, selecting = false, across = 144f))
    }

    @Test
    fun aFingerThatComesDownAtTheScreensSideIsTheSystems() {
        // the band at either side of a 1080 px screen belongs to the back gesture
        val edge = 72f
        assertTrue(inBackEdge(0f, 1080f, edge))
        assertTrue(inBackEdge(60f, 1080f, edge))
        assertTrue(inBackEdge(1080f, 1080f, edge))
        assertTrue(inBackEdge(1030f, 1080f, edge))
        assertFalse(inBackEdge(200f, 1080f, edge))
        assertFalse(inBackEdge(540f, 1080f, edge))
    }

    @Test
    fun severalPickedAreOnePdfNamedAfterTheirStack() {
        assertEquals("Holiday", galleryShareName("Holiday"))
        // (the name the app gives a group of artworks, in whatever language it is in)
        assertEquals(io.github.artcraftandroid.procraft.canvas.CanvasViewModel.GROUP_NAME, galleryShareName(null))
    }
}
