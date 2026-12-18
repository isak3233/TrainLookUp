package se.trainlookup.app.data

import kotlinx.serialization.Serializable

@Serializable
data class DeparturesResponse(
    val updatedAt: String? = null,
    val date: String,
    val from: String,
    val to: String,
    val departures: List<Departure> = emptyList(),
)

@Serializable
data class Departure(
    val trafficDate: String,
    val trainNumber: String,
    val from: String,
    val to: String,
    val scheduled: String,
    val estimated: String? = null,
    val actual: String? = null,
    val scheduledArrival: String? = null,
    val estimatedArrival: String? = null,
    val delayMinutes: Int? = null,
    val canceled: Boolean = false,
    val departed: Boolean = false,
    val score: Int? = null,
    val level: String = "",
    val reasons: List<String> = emptyList(),
    val deviations: List<String> = emptyList(),
) {
    /** Inställt och avgått är fakta och går före appens egen gissning. */
    val assessment: Level
        get() = when {
            canceled -> Level.CANCELED
            departed -> Level.DEPARTED
            else -> Level.fromApi(level)
        }
}

enum class Level {
    LIKELY, UNCERTAIN, UNLIKELY, CANCELED, DEPARTED, UNKNOWN;

    companion object {
        fun fromApi(value: String): Level = when (value) {
            "likely" -> LIKELY
            "uncertain" -> UNCERTAIN
            "unlikely" -> UNLIKELY
            "canceled" -> CANCELED
            "departed" -> DEPARTED
            else -> UNKNOWN
        }
    }
}

@Serializable
data class DetailResponse(
    val updatedAt: String? = null,
    val departure: Departure,
    val delayHistory: List<DelayEntry> = emptyList(),
    val previousTrains: List<PreviousTrain> = emptyList(),
    val turningTrain: TurningTrain? = null,
    val history: HistoryInfo = HistoryInfo(),
    val messages: List<TrainMessage> = emptyList(),
    val reasons: List<String> = emptyList(),
)

@Serializable
data class DelayEntry(
    val observedAt: String,
    val estimated: String? = null,
    val delayMinutes: Int? = null,
    val canceled: Boolean = false,
)

@Serializable
data class PreviousTrain(
    val trainNumber: String,
    val scheduled: String,
    val estimated: String? = null,
    val actual: String? = null,
    val delayMinutes: Int? = null,
    val canceled: Boolean = false,
    val departed: Boolean = false,
)

@Serializable
data class TurningTrain(
    val trainNumber: String,
    val from: String,
    val to: String,
    val scheduledArrival: String? = null,
    val estimatedArrival: String? = null,
    val actualArrival: String? = null,
    val delayMinutes: Int? = null,
    val canceled: Boolean = false,
)

@Serializable
data class HistoryInfo(
    val daysWithData: Int = 0,
    val canceledCount: Int = 0,
    val used: Boolean = false,
    val outcomes: List<Outcome> = emptyList(),
)

@Serializable
data class Outcome(
    val trafficDate: String,
    val trainNumber: String,
    val outcome: String,
    val delayMinutes: Int? = null,
)

@Serializable
data class TrainMessage(
    val id: String,
    val header: String? = null,
    val text: String,
    val startTime: String? = null,
    val endTime: String? = null,
)

enum class Direction(val from: String, val to: String, val label: String) {
    NK_NR("Nkc", "Nr", "Nyköping C → Norrköping C"),
    NR_NK("Nr", "Nkc", "Norrköping C → Nyköping C");

    companion object {
        fun fromPreference(value: String?): Direction = when (value) {
            "Nk", "Nkc" -> NK_NR
            "Nr" -> NR_NK
            else -> entries.firstOrNull { it.name == value } ?: NK_NR
        }
    }

}

fun stationName(code: String): String = when (code) {
    "Nkc" -> "Nyköping C"
    "Nr" -> "Norrköping C"
    else -> code
}
