package io.github.artcraftandroid.procraft

import android.os.SystemClock
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.uiautomator.By
import androidx.test.uiautomator.UiDevice
import androidx.test.uiautomator.Until
import io.github.artcraftandroid.procraft.gallery.Artwork
import io.github.artcraftandroid.procraft.gallery.ArtworkStore
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * The trash, driven on a device as a finger drives it, on artworks made here and thrown away here.
 *
 * What it checks: the screen opens with nothing asked; emptying it asks first, and its prompt is
 * cancelled by its own button and by Back, with the artworks still in the trash after both; and a
 * second touch on the spot the gallery's own Trash button takes empties nothing either.
 *
 * Nothing of the writer's is touched: the two artworks are written into this app's private storage
 * for the test and thrown away for good at the end.
 */
@RunWith(AndroidJUnit4::class)
class TrashUiTest {
    private lateinit var device: UiDevice
    private lateinit var store: ArtworkStore
    private lateinit var shots: File

    private val trashTitle = "المحذوفات"
    private val moreTitle = "المزيد"
    private val emptyButton = "تفريغ المحذوفات"
    private val emptyQuestion = "تفريغ المحذوفات؟"
    private val cancel = "إلغاء"

    @Before
    fun setUp() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        device = UiDevice.getInstance(instrumentation)
        val context = instrumentation.targetContext
        store = ArtworkStore(File(context.filesDir, "artworks"))
        shots = File(context.getExternalFilesDir(null) ?: context.filesDir, "trash-check").apply { mkdirs() }
        // two artworks of the test's own, written as a first save writes one, then thrown away
        repeat(2) { n ->
            val dir = File(store.newFolder())
            File(dir, "artwork.json").writeText("""{"name":"Trash check $n","document":{"width":64,"height":64}}""")
        }
        val made = store.list().filterIsInstance<Artwork>()
        assertEquals("two artworks made", 2L, made.size.toLong())
        for (artwork in made) assertTrue("an artwork goes to the trash", store.delete(artwork))
        assertEquals("two artworks in the trash", 2L, store.trash().size.toLong())
    }

    @After
    fun tearDown() {
        // the test's own fixtures gone for good, as he would empty it
        store.emptyTrash()
        device.setOrientationNatural()
        SystemClock.sleep(500)
    }

    @Test
    fun theTrashAsksNothingOfItsOwnAndCancelsWhenAsked() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openTheTrash()
            assertNull("nothing asked on opening it", device.findObject(By.text(emptyQuestion)))
            shot("trash-open-portrait")

            // emptying it is asked about, and the question is his to answer
            clickText(emptyButton)
            assertTrue("the question is put when he asks to empty it", device.wait(Until.hasObject(By.text(emptyQuestion)), 5_000))
            shot("trash-asked-portrait")
            clickText(cancel)
            assertTrue("cancel closes it", device.wait(Until.gone(By.text(emptyQuestion)), 5_000))
            assertEquals("nothing taken away by cancel", 2L, store.trash().size.toLong())

            // and Back closes it too, taking nothing
            clickText(emptyButton)
            assertTrue("the question again", device.wait(Until.hasObject(By.text(emptyQuestion)), 5_000))
            device.pressBack()
            assertTrue("back closes it", device.wait(Until.gone(By.text(emptyQuestion)), 5_000))
            assertEquals("nothing taken away by back", 2L, store.trash().size.toLong())
            shot("trash-after-cancel-portrait")
        }
    }

    @Test
    fun aSecondTouchOnTheSpotTheTrashButtonTakesTakesNothingAway() {
        ActivityScenario.launch(MainActivity::class.java).use {
            // the corner the gallery's own Trash button comes in at, touched again as the screen arrives
            val button = trashButton()
            val at = button.visibleBounds
            button.click()
            SystemClock.sleep(120)
            device.click(at.centerX(), at.centerY())
            SystemClock.sleep(300)
            device.click(at.centerX(), at.centerY())
            SystemClock.sleep(1_500)
            assertNull("no question came up from a touch he did not make on a control", device.findObject(By.text(emptyQuestion)))
            assertEquals("nothing taken away", 2L, store.trash().size.toLong())
            shot("trash-second-touch-portrait")
        }
    }

    @Test
    fun theTrashInLandscapeAsksNothingOfItsOwnEither() {
        device.setOrientationLeft()
        SystemClock.sleep(2_000)
        ActivityScenario.launch(MainActivity::class.java).use {
            openTheTrash()
            assertNull("nothing asked on opening it, on its side", device.findObject(By.text(emptyQuestion)))
            shot("trash-open-landscape")
            clickText(emptyButton)
            assertTrue("the question, on its side", device.wait(Until.hasObject(By.text(emptyQuestion)), 5_000))
            shot("trash-asked-landscape")
            clickText(cancel)
            assertTrue("cancel closes it, on its side", device.wait(Until.gone(By.text(emptyQuestion)), 5_000))
            assertEquals("nothing taken away by cancel, on its side", 2L, store.trash().size.toLong())
        }
    }

    /** The gallery's own Trash button: in the header's capsule, or in More where the phone has no room for it. */
    private fun trashButton() = device.findObject(By.text(trashTitle))
        ?: run {
            clickText(moreTitle)
            requireNotNull(device.wait(Until.findObject(By.text(trashTitle)), 5_000)) { "the gallery shows its Trash button" }
        }

    private fun openTheTrash() {
        trashButton().click()
        SystemClock.sleep(1_500)
        assertNotNull("the trash opened", device.wait(Until.findObject(By.text(emptyButton)), 5_000))
    }

    private fun clickText(label: String) {
        val found = requireNotNull(device.wait(Until.findObject(By.text(label)), 8_000)) { "$label is on the screen" }
        found.click()
        SystemClock.sleep(500)
    }

    private fun shot(name: String) {
        runCatching { device.takeScreenshot(File(shots, "$name.png")) }
    }
}
