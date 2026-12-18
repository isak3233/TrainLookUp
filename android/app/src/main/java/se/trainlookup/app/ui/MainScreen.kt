package se.trainlookup.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.repeatOnLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.delay
import se.trainlookup.app.TrainApp
import se.trainlookup.app.data.Departure
import se.trainlookup.app.data.Direction
import se.trainlookup.app.data.Level
import se.trainlookup.app.util.TimeFormat

private const val AUTO_REFRESH_MS = 60_000L

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MainScreen(onOpen: (Departure) -> Unit) {
    val container = (LocalContext.current.applicationContext as TrainApp).container
    val vm: MainViewModel = viewModel(factory = MainViewModel.factory(container))
    val state by vm.state.collectAsStateWithLifecycle()

    AutoRefresh(vm) { vm.refresh(manual = false) }

    Scaffold(
        topBar = { TopAppBar(title = { Text("Tåg Nyköping–Norrköping") }) },
    ) { padding ->
        PullToRefreshBox(
            isRefreshing = state.refreshing,
            onRefresh = { vm.refresh(manual = true) },
            modifier = Modifier
                .padding(padding)
                .fillMaxSize(),
        ) {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                item {
                    DirectionToggle(selected = state.direction, onSelect = vm::selectDirection)
                }
                if (state.offline) {
                    item {
                        val t = state.cachedAtMillis?.let { TimeFormat.hhmmMillis(it) } ?: "–"
                        Banner("Ingen anslutning – visar sparad data från $t", isWarning = true)
                    }
                }
                state.error?.let { msg ->
                    item { Banner(msg, isWarning = true) }
                }
                if (state.loaded) {
                    item { UpdatedInfo(state.updatedAt, state.stale) }
                }
                if (!state.loaded && state.error == null) {
                    item {
                        Box(Modifier.fillMaxWidth().padding(32.dp), contentAlignment = Alignment.Center) {
                            CircularProgressIndicator()
                        }
                    }
                } else if (state.loaded && state.departures.isEmpty()) {
                    item { Text("Inga kommande avgångar i dag.", style = MaterialTheme.typography.bodyLarge) }
                }
                items(state.departures, key = { it.trafficDate + "/" + it.trainNumber }) { dep ->
                    DepartureRow(dep, onClick = { onOpen(dep) })
                }
                item {
                    Text(
                        DISCLAIMER,
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun DirectionToggle(selected: Direction, onSelect: (Direction) -> Unit) {
    val options = Direction.entries
    SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
        options.forEachIndexed { index, dir ->
            SegmentedButton(
                selected = dir == selected,
                onClick = { onSelect(dir) },
                shape = SegmentedButtonDefaults.itemShape(index = index, count = options.size),
            ) {
                Text(
                    dir.label,
                    style = MaterialTheme.typography.labelMedium,
                    textAlign = TextAlign.Center,
                    maxLines = 2,
                )
            }
        }
    }
}

@Composable
private fun UpdatedInfo(updatedAt: String?, stale: Boolean) {
    val text = if (updatedAt == null) {
        "Senast uppdaterad på servern: okänt"
    } else {
        "Senast uppdaterad på servern: ${TimeFormat.timestamp(updatedAt)}"
    }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(text, style = MaterialTheme.typography.bodySmall)
        if (stale) {
            Banner(
                "Varning: serverns data är gammal eller saknas. Tiderna kan vara inaktuella.",
                isWarning = true,
            )
        }
    }
}

@Composable
private fun DepartureRow(dep: Departure, onClick: () -> Unit) {
    val level = dep.assessment
    val canceled = level == Level.CANCELED
    Card(onClick = onClick, modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text("Tåg ${dep.trainNumber}", style = MaterialTheme.typography.labelLarge)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        TimeFormat.hhmm(dep.scheduled),
                        style = MaterialTheme.typography.headlineSmall,
                        fontWeight = FontWeight.Bold,
                        textDecoration = if (canceled) TextDecoration.LineThrough else null,
                    )
                    val delay = TimeFormat.delayLabel(dep.delayMinutes)
                    if (!canceled && delay != null && dep.estimated != null) {
                        Text(
                            "  →  ${TimeFormat.hhmm(dep.estimated)} ($delay)",
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                }
            }
            AssessmentChip(level)
        }
    }
}

@Composable
internal fun AutoRefresh(key: Any, refresh: () -> Unit) {
    val lifecycleOwner = LocalLifecycleOwner.current
    LaunchedEffect(lifecycleOwner, key) {
        lifecycleOwner.lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
            while (true) {
                refresh()
                delay(AUTO_REFRESH_MS)
            }
        }
    }
}
