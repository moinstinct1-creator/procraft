package io.github.artcraftandroid.procraft.i18n

import android.content.SharedPreferences

/**
 * The language the interface speaks: Arabic unless the settings say English. Arabic is what he
 * asked the app for, so a phone set to another language still opens it in Arabic; the switch back
 * is in the app's own settings.
 */
object Lang {
    /** Where the choice is kept, in the interface settings. */
    const val KEY = "language"

    /** What [KEY] holds when the interface speaks English; anything else, or nothing, is Arabic. */
    const val ENGLISH = "en"

    /** Whether the interface speaks Arabic, as the settings last said. */
    var arabic: Boolean = true
        private set

    /** The way the interface runs: right to left in Arabic, left to right in English. */
    val direction: androidx.compose.ui.unit.LayoutDirection
        get() = if (arabic) androidx.compose.ui.unit.LayoutDirection.Rtl else androidx.compose.ui.unit.LayoutDirection.Ltr

    /** Reads the language the settings keep. Done before anything is drawn, and again when the settings change it. */
    fun adopt(prefs: SharedPreferences) {
        arabic = prefs.getString(KEY, null) != ENGLISH
    }

    /** Speaks Arabic or English from now on, and keeps the choice for the next start. */
    fun speak(arabic: Boolean, prefs: SharedPreferences) {
        this.arabic = arabic
        prefs.edit().putString(KEY, if (arabic) "ar" else ENGLISH).apply()
    }
}

/**
 * [english] in the language the interface speaks: the Arabic [ArStrings] has for it, or [english]
 * itself where the workbook has no line for it (a brand's name, a number, a file's).
 */
fun t(english: String): String = if (Lang.arabic) ArStrings.strings[english] ?: ArPhrases.handKept(english) ?: english else english

/**
 * The tracking to draw text with, [latin] em, in the language the interface speaks: none in
 * Arabic, whose letters join, and would be pulled apart or into one another by the tracking the
 * bundled Latin face is measured with.
 */
fun tracking(latin: Float): Float = if (Lang.arabic) 0f else latin
