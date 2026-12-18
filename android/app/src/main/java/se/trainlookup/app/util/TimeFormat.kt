package se.trainlookup.app.util

import java.time.Duration
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import se.trainlookup.app.data.Departure

object TimeFormat {
    val STOCKHOLM: ZoneId = ZoneId.of("Europe/Stockholm")
    private val HHMM: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm")

    fun parse(iso: String?): Instant? =
        if (iso == null) null else runCatching { Instant.parse(iso) }.getOrNull()

    /** "HH:mm" i svensk tid, eller "–" om värdet saknas/inte går att tolka. */
    fun hhmm(iso: String?, zone: ZoneId = STOCKHOLM): String =
        parse(iso)?.let { HHMM.format(it.atZone(zone)) } ?: "–"

    fun hhmmMillis(millis: Long, zone: ZoneId = STOCKHOLM): String =
        HHMM.format(Instant.ofEpochMilli(millis).atZone(zone))

    /** "+N min" bara när tåget är försenat, annars null. */
    fun delayLabel(minutes: Int?): String? =
        if (minutes != null && minutes > 0) "+$minutes min" else null

    fun signedDelay(minutes: Int): String = when {
        minutes > 0 -> "+$minutes"
        else -> minutes.toString()
    }

    /** [10, 10, 20, 30] -> "+10 → +20 → +30" (upprepningar och null hoppas över). */
    fun delayChain(values: List<Int?>): String {
        val out = ArrayList<Int>()
        for (v in values) {
            if (v != null && out.lastOrNull() != v) out.add(v)
        }
        return out.joinToString(" → ") { signedDelay(it) }
    }

    /** Äldre än [maxMinutes] eller saknas helt. */
    fun isStale(updatedAt: String?, now: Instant, maxMinutes: Long = 5): Boolean {
        val t = parse(updatedAt) ?: return true
        return Duration.between(t, now) > Duration.ofMinutes(maxMinutes)
    }

    /**
     * Visas i listan: ej avgångna tåg, samt avgångna eller inställda tåg som
     * är högst 10 minuter gamla.
     */
    fun isUpcoming(dep: Departure, now: Instant): Boolean {
        val limit = now.minus(Duration.ofMinutes(10))
        return when {
            dep.departed -> {
                val t = parse(dep.actual) ?: parse(dep.estimated) ?: parse(dep.scheduled)
                t == null || !t.isBefore(limit)
            }
            dep.canceled -> {
                val t = parse(dep.scheduled)
                t == null || !t.isBefore(limit)
            }
            else -> true
        }
    }
}
