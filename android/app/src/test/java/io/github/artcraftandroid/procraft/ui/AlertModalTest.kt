package io.github.artcraftandroid.procraft.ui

import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import io.github.artcraftandroid.procraft.i18n.t
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowDialog

/**
 * The one question the gallery asks before a drawing goes for good ([GalleryDeleteConfirm]), as every
 * confirmation in the app is built: an [Alert].
 *
 * What it holds: the confirmation owns a window of its own that takes every touch while it is up (a
 * dialog, not a popup drawn inside the screen), «إلغاء» closes it and leaves the drawing untouched, a
 * tap beside the panel does the same, and Delete takes exactly the one drawing it asked about. The
 * first and the last are the ones that were broken on a phone in 1.0.28 and 1.0.29: the panel was
 * drawn but the taps went past it to the screen underneath.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "w411dp-h891dp-xhdpi")
// (the question draws its bin icon, and the native path parser that draws vectors needs a library
// only the app has: these checks are about the window and its answers, not its pixels)
@GraphicsMode(GraphicsMode.Mode.LEGACY)
class AlertModalTest {

    @get:Rule
    val compose = createComposeRule()

    private val open = mutableStateOf(true)
    private var cancels = 0
    private var actions = 0

    /** The gallery's own question before one drawing goes, wired as the gallery wires it. */
    private fun askAboutADrawing() {
        compose.setContent {
            GalleryDeleteConfirm(
                if (open.value) DeleteQuestion("Delete \u201cSketch\u201d?", t("It goes for good.")) else null,
                onCancel = {
                    cancels++
                    open.value = false
                },
                onDelete = {
                    actions++
                    open.value = false
                },
            )
        }
        compose.waitForIdle()
    }

    @Test
    fun theConfirmationOwnsAWindowOfItsOwn() {
        askAboutADrawing()
        val dialog = ShadowDialog.getLatestDialog()
        assertNotNull("the confirmation must be a window of its own, not drawn inside the screen", dialog)
        assertTrue("and it must be showing", dialog!!.isShowing)
    }

    @Test
    fun cancelClosesItAndTakesNothingAway() {
        askAboutADrawing()
        compose.onNodeWithText(t("Cancel")).performClick()
        compose.waitForIdle()
        assertEquals("cancel is asked for once", 1, cancels)
        assertEquals("the drawing is left as it is", 0, actions)
        assertFalse("and the question is gone", open.value)
    }

    @Test
    fun aTapBesideThePanelClosesItAndTakesNothingAway() {
        askAboutADrawing()
        compose.onNodeWithTag("alert-scrim").performTouchInput { click(Offset(6f, 6f)) }
        compose.waitForIdle()
        assertEquals("a tap beside the panel cancels", 1, cancels)
        assertEquals("the drawing is left as it is", 0, actions)
        assertFalse("and the question is gone", open.value)
    }

    @Test
    fun deleteTakesTheOneDrawingItAskedAbout() {
        askAboutADrawing()
        // (Delete answers only a finger that went down after the question had settled, so that the
        // tap that opened it can never be the one that takes the drawing: the clock moves on first)
        org.robolectric.shadows.ShadowSystemClock.advanceBy(java.time.Duration.ofMillis(OPENING_SETTLE_MS + 100))
        compose.waitForIdle()
        compose.onNodeWithText(t("Delete")).performClick()
        compose.waitForIdle()
        assertEquals("Delete takes exactly the one drawing", 1, actions)
        assertEquals("and no cancel", 0, cancels)
        assertFalse("and the question is gone", open.value)
    }
}
