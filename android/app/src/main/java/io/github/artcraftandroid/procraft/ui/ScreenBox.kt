package io.github.artcraftandroid.procraft.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier

/**
 * A box filling what it is given, whose children are placed from the window's left whichever way
 * the interface runs: a child put at an absoluteOffset is that far from the left, not from the
 * start, so what is placed by the finger's own place stays on the screen in Arabic too.
 */
@Composable
internal fun ScreenBox(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    Box(modifier, contentAlignment = AbsoluteAlignment.TopLeft, content = content)
}

/** [ScreenBox] that also reports its size, as [BoxWithConstraints] does. */
@Composable
internal fun ScreenBoxWithConstraints(modifier: Modifier = Modifier, content: @Composable BoxWithConstraintsScope.() -> Unit) {
    BoxWithConstraints(modifier, contentAlignment = AbsoluteAlignment.TopLeft, content = content)
}
