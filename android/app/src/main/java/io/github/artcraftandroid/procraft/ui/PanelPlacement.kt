package io.github.artcraftandroid.procraft.ui

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * A side of the window, said plainly: the left one or the right one. The interface's halves, panels
 * and arrows are all worked out from these, so that an interface running right to left is placed by
 * its own rules rather than by an offset flipped at the last moment.
 */
internal enum class WindowSide { LEFT, RIGHT }

/**
 * The side of the top bar the actions' half stands on: the window's left in an interface running
 * left to right, its right in one running right to left (Arabic).
 */
internal fun actionsSide(rtl: Boolean): WindowSide = if (rtl) WindowSide.RIGHT else WindowSide.LEFT

/** The side of the top bar the tools' half stands on: the other one. */
internal fun toolsSide(rtl: Boolean): WindowSide = if (rtl) WindowSide.LEFT else WindowSide.RIGHT

/**
 * The side the side bar (the sliders) stands on: the window's right for a right-handed painter, its
 * left for a left-handed one. Panels keep clear of it.
 */
internal fun sliderSide(rightHanded: Boolean): WindowSide = if (rightHanded) WindowSide.RIGHT else WindowSide.LEFT

/**
 * The centre of bar button [index] of the [actions] half, as a distance from the side that half
 * stands on: the same number in either direction, because a half's row is laid out from its own
 * outer edge whichever way the interface runs.
 */
internal fun buttonAlong(actions: Boolean, index: Int, barWidth: Dp): Dp =
    if (actions) Pc.actionCentre(index, barWidth) else Pc.toolCentreFromRight(index, barWidth)

/** Where a panel goes: its left edge, and its arrow's tip as a distance from that edge. */
internal data class PanelPlace(val left: Dp, val arrowX: Dp)

/**
 * Where a panel [width] wide goes when it hangs from a bar button whose centre stands [along] from
 * the window's [side]: centred on its button, its inner edge (the one nearest the side it hangs
 * from) kept [clearInner] off that side, its outer edge [clearOuter] inside the far one, and the
 * whole of it inside a window [window] wide whatever the arithmetic says. Only [side] changes
 * between an interface running left to right and one running right to left.
 */
internal fun panelPlace(
    width: Dp,
    along: Dp,
    side: WindowSide,
    window: Dp,
    clearInner: Dp,
    clearOuter: Dp,
): PanelPlace {
    // the arrow's tip, from the side the button's half stands on
    val tip = along + Pc.ArrowShift
    // the panel centred on its button, kept inside both sides of the window
    val wanted = tip - width / 2
    val least = clearInner
    val most = window - width - clearOuter
    val inner = if (most >= least) wanted.coerceIn(least, most) else ((window - width) / 2).coerceAtLeast(0.dp)
    val left = (if (side == WindowSide.LEFT) inner else window - width - inner)
        .coerceIn(0.dp, (window - width).coerceAtLeast(0.dp))
    val arrowX = if (side == WindowSide.LEFT) tip - left else window - left - tip
    return PanelPlace(left, arrowX.coerceIn(0.dp, width.coerceAtLeast(0.dp)))
}

/**
 * The width a panel [designed] wide is drawn at on a window [window] wide: its own width, or the
 * window less a margin either side when the window is too narrow for it. What hangs from the bar
 * provides this so that a panel's body is exactly as wide as the place found for it, and no side of
 * it is eaten by the window's edge.
 */
internal fun panelWidth(designed: Dp, window: Dp): Dp =
    designed.coerceAtMost((window - Pc.PopoverGap * 2).coerceAtLeast(0.dp))

/** The width the bar's panels are drawn at, provided by the host that placed them. */
internal val LocalPanelWidth = compositionLocalOf<Dp?> { null }
