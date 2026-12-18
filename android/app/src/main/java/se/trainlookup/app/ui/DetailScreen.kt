package se.trainlookup.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import se.trainlookup.app.TrainApp
import se.trainlookup.app.data.DetailResponse
import se.trainlookup.app.data.Level
import se.trainlookup.app.data.stationName
import se.trainlookup.app.util.TimeFormat

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DetailScreen(trafficDate: String, trainNumber: String, onBack: () -> Unit) {
    val container = (LocalContext.current.applicationContext as TrainApp).container
    val vm: DetailViewModel = viewModel(
        key = "detail/$trafficDate/$trainNumber",
        factory = DetailViewModel.factory(container, trafficDate, trainNumber),
    )
    val state by vm.state.collectAsStateWithLifecycle()

    AutoRefresh(vm) { vm.refresh(manual = false) }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("Tåg $trainNumber") },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Tillbaka")
                    }
                },
            )
        },
    ) { padding ->
        PullToRefreshBox(
            isRefreshing = state.refreshing,
            onRefresh = { vm.refresh() },
            modifier = Modifier
                .padding(padding)
                .fillMaxSize(),
        ) {
            val detail = state.detail
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                state.cachedAtMillis?.let {
                    Banner("Ingen anslutning – visar sparad data från ${TimeFormat.hhmmMillis(it)}", isWarning = true)
                }
                state.error?.let { Banner(it, isWarning = true) }
                if (detail != null) {
                    DetailContent(detail, state.stale)
                } else if (state.loading) {
                    Box(Modifier.fillMaxWidth().padding(32.dp), contentAlignment = Alignment.Center) {
                        CircularProgressIndicator()
                    }
                }
                Text(DISCLAIMER, style = MaterialTheme.typography.bodySmall)
            }
        }
    }
}

@Composable
private fun Section(title: String, content: @Composable () -> Unit) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
            content()
        }
    }
}

@Composable
private fun DetailContent(d: DetailResponse, stale: Boolean) {
    val dep = d.departure
    val level = dep.assessment
    val canceled = level == Level.CANCELED
    val updated = if (d.updatedAt == null) "okänt" else TimeFormat.timestamp(d.updatedAt)

    // Översikt
    Section("${stationName(dep.from)} → ${stationName(dep.to)}") {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                "Ordinarie ${TimeFormat.hhmm(dep.scheduled)}",
                style = MaterialTheme.typography.titleLarge,
                textDecoration = if (canceled) TextDecoration.LineThrough else null,
            )
            AssessmentChip(level)
        }
        if (canceled) {
            Text("Inställt enligt Trafikverket.", fontWeight = FontWeight.Bold)
        } else {
            val est = dep.estimated
            if (est != null) {
                val label = TimeFormat.delayLabel(dep.delayMinutes)
                Text("Beräknad ${TimeFormat.hhmm(est)}" + (label?.let { " ($it)" } ?: ""))
            }
            if (dep.actual != null) Text("Avgick ${TimeFormat.hhmm(dep.actual)}")
        }
        if (dep.scheduledArrival != null) {
            val arr = "Ankomst ${TimeFormat.hhmm(dep.scheduledArrival)}" +
                (dep.estimatedArrival?.let { ", beräknad ${TimeFormat.hhmm(it)}" } ?: "")
            Text(arr, style = MaterialTheme.typography.bodyMedium)
        }
        Text("Senast uppdaterad på servern: $updated", style = MaterialTheme.typography.bodySmall)
        if (stale) {
            Banner("Varning: serverns data är gammal eller saknas.", isWarning = true)
        }
    }

    // Varför
    Section("Varför?") {
        if (d.reasons.isEmpty()) {
            Text("Inga särskilda skäl angivna.")
        } else {
            d.reasons.forEach { Text("• $it") }
        }
        if (dep.deviations.isNotEmpty()) {
            Text("Avvikelser från Trafikverket:", fontWeight = FontWeight.Bold)
            dep.deviations.forEach { Text("• $it") }
        }
    }

    // Förseningens utveckling
    Section("Förseningen över tid") {
        if (d.delayHistory.isEmpty()) {
            Text("Inga ändringar registrerade.")
        } else {
            val chain = TimeFormat.delayChain(d.delayHistory.map { it.delayMinutes })
            if (chain.isNotEmpty()) {
                Text(chain, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
            }
            d.delayHistory.forEach { e ->
                val what = when {
                    e.canceled -> "Inställt"
                    e.delayMinutes != null -> {
                        val est = e.estimated?.let { " (beräknad ${TimeFormat.hhmm(it)})" } ?: ""
                        TimeFormat.signedDelay(e.delayMinutes) + " min" + est
                    }
                    else -> "Ingen tid"
                }
                Text("${TimeFormat.hhmm(e.observedAt)}  $what")
            }
        }
    }

    // Tågen före
    Section("Tågen före") {
        if (d.previousTrains.isEmpty()) {
            Text("Inga tidigare tåg i dag.")
        } else {
            d.previousTrains.forEach { p ->
                val status = when {
                    p.canceled -> "Inställt"
                    p.departed -> "Har avgått" + (TimeFormat.delayLabel(p.delayMinutes)?.let { " ($it)" } ?: "")
                    else -> TimeFormat.delayLabel(p.delayMinutes) ?: "I tid"
                }
                Text("Tåg ${p.trainNumber}, ${TimeFormat.hhmm(p.scheduled)}: $status")
            }
        }
    }

    // Vändande tåg
    Section("Vändande tåg") {
        val t = d.turningTrain
        if (t == null) {
            Text("Okänt vändande tåg.")
        } else {
            Text("Tåg ${t.trainNumber} (${stationName(t.from)} → ${stationName(t.to)})")
            if (t.canceled) {
                Text("Inställt", fontWeight = FontWeight.Bold)
            } else {
                val arr = t.actualArrival ?: t.estimatedArrival ?: t.scheduledArrival
                if (arr != null) Text("Ankomst ${TimeFormat.hhmm(arr)}")
                TimeFormat.delayLabel(t.delayMinutes)?.let { Text("Försenat $it") }
            }
        }
    }

    // Historik
    Section("Utfall senaste 7 dagarna") {
        val h = d.history
        if (!h.used) {
            Text("För lite historik (används inte i bedömningen).")
        }
        if (h.outcomes.isEmpty()) {
            Text("Ingen historik.")
        } else {
            Text("${h.daysWithData} dagar med data, ${h.canceledCount} inställda", style = MaterialTheme.typography.bodySmall)
            h.outcomes.forEach { o ->
                val text = when (o.outcome) {
                    "departed" -> "Gick" + (o.delayMinutes?.let { " (${TimeFormat.signedDelay(it)} min)" } ?: "")
                    "canceled" -> "Inställt"
                    else -> "Okänt"
                }
                Text("${o.trafficDate}, tåg ${o.trainNumber}: $text")
            }
        }
    }

    // Meddelanden
    Section("Meddelanden från Trafikverket") {
        if (d.messages.isEmpty()) {
            Text("Inga aktuella meddelanden.")
        } else {
            d.messages.forEach { m ->
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    m.header?.let { Text(it, fontWeight = FontWeight.Bold) }
                    Text(m.text)
                }
            }
        }
    }
}
