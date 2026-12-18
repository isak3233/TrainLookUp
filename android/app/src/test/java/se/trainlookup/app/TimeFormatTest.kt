package se.trainlookup.app

import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import se.trainlookup.app.data.Departure
import se.trainlookup.app.util.TimeFormat

class TimeFormatTest {
    private fun dep(
        scheduled: String,
        actual: String? = null,
        canceled: Boolean = false,
        departed: Boolean = false,
    ) = Departure(
        trafficDate = "2027-01-11",
        trainNumber = "1234",
        from = "Nkc",
        to = "Nr",
        scheduled = scheduled,
        actual = actual,
        canceled = canceled,
        departed = departed,
    )

    @Test
    fun hhmmWinterAndSummer() {
        assertEquals("07:30", TimeFormat.hhmm("2027-01-11T06:30:00Z"))
        assertEquals("08:30", TimeFormat.hhmm("2027-07-01T06:30:00Z"))
    }

    @Test
    fun hhmmHandlesNullAndGarbage() {
        assertEquals("–", TimeFormat.hhmm(null))
        assertEquals("–", TimeFormat.hhmm("inte en tid"))
    }

    @Test
    fun delayLabel() {
        assertEquals("+30 min", TimeFormat.delayLabel(30))
        assertNull(TimeFormat.delayLabel(0))
        assertNull(TimeFormat.delayLabel(null))
    }

    @Test
    fun delayChainDedupes() {
        assertEquals("+10 → +20 → +30", TimeFormat.delayChain(listOf(10, 10, null, 20, 30, 30)))
        assertEquals("", TimeFormat.delayChain(emptyList()))
        assertEquals("0 → +5", TimeFormat.delayChain(listOf(0, 5)))
    }

    @Test
    fun staleness() {
        val now = Instant.parse("2027-01-11T06:10:00Z")
        assertFalse(TimeFormat.isStale("2027-01-11T06:08:00Z", now))
        assertTrue(TimeFormat.isStale("2027-01-11T06:00:00Z", now))
        assertTrue(TimeFormat.isStale(null, now))
    }

    @Test
    fun upcomingFilter() {
        val now = Instant.parse("2027-01-11T06:30:00Z")
        assertTrue(TimeFormat.isUpcoming(dep("2027-01-11T07:00:00Z"), now))
        assertFalse(TimeFormat.isUpcoming(dep("2027-01-11T06:00:00Z"), now))
        assertTrue(TimeFormat.isUpcoming(dep("2027-01-11T06:20:00Z"), now))
        assertTrue(TimeFormat.isUpcoming(dep("2027-01-11T06:00:00Z").copy(estimated = "2027-01-11T06:35:00Z"), now))
        // Avgått för 5 min sedan visas, för 20 min sedan visas inte
        assertTrue(TimeFormat.isUpcoming(dep("2027-01-11T06:25:00Z", actual = "2027-01-11T06:25:00Z", departed = true), now))
        assertFalse(TimeFormat.isUpcoming(dep("2027-01-11T06:10:00Z", actual = "2027-01-11T06:10:00Z", departed = true), now))
        // Inställda visas så länge de inte är gamla
        assertTrue(TimeFormat.isUpcoming(dep("2027-01-11T07:00:00Z", canceled = true), now))
        assertFalse(TimeFormat.isUpcoming(dep("2027-01-11T05:00:00Z", canceled = true), now))
    }
}
