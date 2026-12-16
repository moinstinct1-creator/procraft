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
import org.robolectric.shadows.ShadowDialog

/**
 * The Trash confirmation, as every confirmation in the app is built: an [Alert].
 *
 * What it holds: the confirmation owns a window of its own that takes every touch while it is up
 * (a dialog, not a popup drawn inside the screen), «إلغاء» closes it and takes nothing away, and a
 * tap beside the panel does the same. The first of the three is the one that was broken on a phone
 * in 1.0.28: the panel was drawn but the taps went past it to the screen underneath.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "w411dp-h891dp-xhdpi")
class AlertModalTest {

    @get:Rule
    val compose = createComposeRule()

    private val open = mutableStateOf(true)
    private var cancels = 0
    private var actions = 0

    /** The Trash screen's own emptying question, wired as the screen wires it. */
    private fun showTheTrashQuestion() {
        compose.setContent {
            Alert(
                if (open.value) Unit else null,
                title = { t("Empty the Trash?") },
                message = { t("What is in the Trash goes for good.") },
                action = t("Empty the Trash"),
                icon = null,
                onCancel = {
                    cancels++
                    open.value = false
                },
                onAction = { actions++ },
            )
        }
        compose.waitForIdle()
    }

    @Test
    fun theConfirmationOwnsAWindowOfItsOwn() {
        showTheTrashQuestion()
        val dialog = ShadowDialog.getLatestDialog()
        assertNotNull("the confirmation must be a window of its own, not drawn inside the screen", dialog)
        assertTrue("and it must be showing", dialog!!.isShowing)
    }

    @Test
    fun cancelClosesItAndTakesNothingAway() {
        showTheTrashQuestion()
        compose.onNodeWithText(t("Cancel")).performClick()
        compose.waitForIdle()
        assertEquals("cancel is asked for once", 1, cancels)
        assertEquals("nothing is emptied", 0, actions)
        assertFalse("and the question is gone", open.value)
    }

    @Test
    fun aTapBesideThePanelClosesItAndTakesNothingAway() {
        showTheTrashQuestion()
        compose.onNodeWithTag("alert-scrim").performTouchInput { click(Offset(6f, 6f)) }
        compose.waitForIdle()
        assertEquals("a tap beside the panel cancels", 1, cancels)
        assertEquals("nothing is emptied", 0, actions)
        assertFalse("and the question is gone", open.value)
    }
}
