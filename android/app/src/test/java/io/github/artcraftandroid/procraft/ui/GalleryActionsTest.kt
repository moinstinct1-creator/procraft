package io.github.artcraftandroid.procraft.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import io.github.artcraftandroid.procraft.i18n.t
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File

/**
 * An artwork's actions as the gallery lays them out ([SwipeActions]): the three of them inside the
 * card's own bounds — two on one line, Delete across the card under them — each a finger's target,
 * and each one doing what it says.
 *
 * What it holds: nothing of the row reaches past the card, so nothing of it is drawn over the
 * artwork beside it and no part of it is hidden behind one (the 1.0.57 bug: the row was 288 dp wide
 * in a 140 dp card and the neighbour was drawn over the third of it); and every one of the three is
 * at least 44 dp in both directions, which is what a finger needs.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "w411dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GalleryActionsTest {

    @get:Rule
    val compose = createComposeRule()

    // a phone's gallery cell: 360 dp across, two columns, as `cellSize` gives it
    private val pitch = 180.dp
    private val card = 140.dp
    private val thumb = 98.dp

    private var shares = 0
    private var duplicates = 0
    private var deletes = 0

    private fun theCell(open: Float = 1f) {
        compose.setContent {
            Box(Modifier.width(pitch).fillMaxSize().background(Color(0xFF101010))) {
                Box(
                    Modifier.align(Alignment.TopCenter).padding(top = 39.dp).size(card, thumb)
                        .background(Color(0xFF7A7A7A)).testTag("card"),
                )
                SwipeActions(
                    open,
                    Modifier.align(Alignment.TopCenter).width(card)
                        .padding(top = 39.dp + thumb / 2 - SwipeActionsHeight / 2),
                    onShare = { shares++ },
                    onDuplicate = { duplicates++ },
                    onDelete = { deletes++ },
                )
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun theActionsAreAllInsideTheCard() {
        theCell()
        val actions = compose.onNodeWithTag("swipe-actions").getUnclippedBoundsInRoot()
        val cardBounds = compose.onNodeWithTag("card").getUnclippedBoundsInRoot()
        assertTrue(
            "the actions stay inside the card: $actions inside $cardBounds",
            actions.left.value >= cardBounds.left.value - 0.5f && actions.right.value <= cardBounds.right.value + 0.5f &&
                actions.top.value >= cardBounds.top.value - 0.5f && actions.bottom.value <= cardBounds.bottom.value + 0.5f,
        )
        assertEquals("as wide as the card", card.value, actions.width.value, 0.5f)
    }

    @Test
    fun everyActionIsAFingersTarget() {
        theCell()
        for (label in listOf(t("Share"), t("Duplicate"), t("Delete"))) {
            val at = compose.onNodeWithText(label).getUnclippedBoundsInRoot()
            assertTrue("$label is a target across: ${at.width}", at.width.value >= 44f)
            assertTrue("$label is a target down: ${at.height}", at.height.value >= 44f)
        }
    }

    @Test
    fun eachActionDoesWhatItSays() {
        theCell()
        compose.onNodeWithText(t("Share")).performClick()
        compose.onNodeWithText(t("Duplicate")).performClick()
        compose.onNodeWithText(t("Delete")).performClick()
        compose.waitForIdle()
        assertEquals(1, shares)
        assertEquals(1, duplicates)
        assertEquals(1, deletes)
    }

    /** A picture of it, kept beside the checks' report where the run can show it. */
    @Test
    fun theCellAsItLooks() {
        theCell()
        val written = runCatching {
            val bitmap = compose.onRoot().captureToImage().asAndroidBitmap()
            val out = File("build/reports/gallery-actions.png")
            out.parentFile?.mkdirs()
            out.outputStream().use { bitmap.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, it) }
            out.absolutePath
        }
        println("gallery actions: ${written.getOrElse { "no picture: $it" }}")
    }
}
