package io.github.artcraftandroid.procraft.ui

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Nothing of the gallery's trash is left: not the screen, not its entry in the header, not the state
 * it read, and no route that could reach one. He asked for the feature gone, so a drawing deleted is
 * gone (the one question before it is [GalleryDeleteConfirm]'s).
 *
 * The check reads the app's own sources, which is the only place the absence of a route can be seen
 * from a test: a re-added entry point anywhere in the gallery's code fails here.
 */
class NoTrashRouteTest {

    /** What only the trash feature had, in the app's own code and in the core it calls. */
    private val gone = listOf(
        "TrashScreen",
        "trashEntries",
        "refreshTrash",
        "restoreFromTrash",
        "deleteFromTrashForGood",
        "emptyTrash",
        "deletePermanently",
        "GalleryAction.TRASH",
        "Empty the Trash",
        "Delete Permanently",
    )

    private fun sourceRoots(): List<File> {
        // (the unit test runs in the app module: find its sources from there, wherever gradle put us)
        var at: File? = File(".").absoluteFile
        while (at != null) {
            val here = File(at, "src/main/java")
            if (here.isDirectory) return listOf(here, File(at, "src/test/java"))
            at = at.parentFile
        }
        throw AssertionError("no src/main/java above ${File(".").absolutePath}")
    }

    @Test
    fun nothingOfTheTrashIsLeftInTheApp() {
        val files = sourceRoots().flatMap { root -> root.walkTopDown().filter { it.isFile && it.extension == "kt" }.toList() }
        assertTrue("the app's own sources are read", files.size > 50)
        val found = mutableListOf<String>()
        for (file in files) {
            // (this check is the one place those names are written down)
            if (file.name == "NoTrashRouteTest.kt") continue
            val text = file.readText()
            for (name in gone) {
                if (text.contains(name)) found += "${file.name}: $name"
            }
        }
        assertTrue("no trash route is left in the app: $found", found.isEmpty())
    }

    @Test
    fun theGalleryOffersNoTrashButton() {
        // the action the gallery's header could carry, as the core's own list defines it
        val actions = Class.forName("io.github.artcraftandroid.procraft.core.GalleryAction")
        val names = actions.enumConstants.map { (it as Enum<*>).name }
        assertTrue("the gallery's actions are read: $names", names.isNotEmpty())
        assertFalse("no trash among them: $names", names.any { it.equals("TRASH", ignoreCase = true) })
    }
}
