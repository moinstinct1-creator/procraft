package io.github.artcraftandroid.procraft.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.artcraftandroid.procraft.canvas.CanvasViewModel
import io.github.artcraftandroid.procraft.core.PluginPlace
import io.github.artcraftandroid.procraft.i18n.t

/** A reusable finger launcher, using the same permission-checked actions as Actions > Canvas.
 * One action opens directly; several offer a choice. Disabled plugins never leave dead buttons.
 * It lives inside the phone-scaled canvas chrome without changing the sidebar's fit or gestures.
 */
@Composable
internal fun CanvasPluginLauncher(vm: CanvasViewModel, modifier: Modifier = Modifier) {
    val actions = remember(vm.pluginList) { vm.plugins.actionsIn(PluginPlace.CANVAS) }
    var expanded by remember(actions) { mutableStateOf(false) }
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        // the top bar put away or brought back: the same setting as Preferences' switch, and always
        // here, whether the bar is showing or not
        val topBarAway = vm.topBarHidden
        Box(Modifier.sizeIn(minWidth = 64.dp, minHeight = 48.dp)
            .clip(RoundedCornerShape(14.dp)).background(Pc.ActionsGroup)
            .semantics { contentDescription = if (topBarAway) t("Show the top bar") else t("Hide the top bar") }
            .clickable { vm.changeTopBarHidden(!topBarAway) }.padding(horizontal = 12.dp), contentAlignment = Alignment.Center) {
            Text(if (topBarAway) t("Show top bar") else t("Hide top bar"), color = Pc.Accent, fontSize = 14.sp)
        }
        Box(Modifier.sizeIn(minWidth = 64.dp, minHeight = 48.dp)
            .clip(RoundedCornerShape(14.dp)).background(Pc.ActionsGroup)
            .semantics { contentDescription = if (vm.brushSlidersShown) t("Hide Size and Opacity") else t("Show Size and Opacity") }
            .clickable { vm.toggleBrushSliders() }.padding(horizontal = 12.dp), contentAlignment = Alignment.Center) {
            Text(if (vm.brushSlidersShown) t("Hide sliders") else t("Show sliders"), color = Pc.Accent, fontSize = 14.sp)
        }
        if (actions.isNotEmpty()) Box {
        Box(Modifier.sizeIn(minWidth = 64.dp, minHeight = 48.dp)
            .clip(RoundedCornerShape(14.dp)).background(Pc.ActionsGroup)
            .semantics { contentDescription = t("Canvas plugins") }
            .clickable {
                if (actions.size == 1) vm.runPluginAction(actions.first().key) else expanded = true
            }.padding(horizontal = 12.dp), contentAlignment = Alignment.Center) {
            Text(if (actions.size == 1) t(actions.first().label) else t("Plugins"), color = Pc.Accent, fontSize = 16.sp)
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false },
            modifier = Modifier.heightIn(max = 320.dp)) {
            actions.forEach { action ->
                DropdownMenuItem(text = { Text(t(action.label)) }, onClick = {
                    expanded = false
                    vm.runPluginAction(action.key)
                })
            }
        }
        }
    }
}
