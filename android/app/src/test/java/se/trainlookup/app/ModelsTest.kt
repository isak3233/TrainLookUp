package se.trainlookup.app

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import se.trainlookup.app.data.DeparturesResponse
import se.trainlookup.app.data.DetailResponse
import se.trainlookup.app.data.Direction
import se.trainlookup.app.data.Level

class ModelsTest {
    @Test
    fun restoresDirections() {
        assertEquals("Nkc", Direction.fromPreference(null).from)
        assertEquals("Nkc", Direction.fromPreference("Nk").from)
        assertEquals("Nkc", Direction.fromPreference("NR_NK").to)
    }

    private val json = Json { ignoreUnknownKeys = true }

    @Test
    fun decodesDepartures() {
        val text = """
        {
          "updatedAt": "2027-01-11T06:12:00Z",
          "date": "2027-01-11",
          "from": "Nkc", "to": "Nr",
          "somethingNew": 42,
          "departures": [
            {
              "trafficDate": "2027-01-11", "trainNumber": "1234", "from": "Nkc", "to": "Nr",
              "scheduled": "2027-01-11T06:30:00Z", "estimated": "2027-01-11T07:00:00Z", "actual": null,
              "scheduledArrival": "2027-01-11T07:10:00Z", "estimatedArrival": null,
              "delayMinutes": 30, "canceled": false, "departed": false,
              "score": 80, "level": "unlikely",
              "reasons": ["30 minuter försenat"], "deviations": ["Ersättningsbuss"]
            },
            {
              "trafficDate": "2027-01-11", "trainNumber": "1236", "from": "Nkc", "to": "Nr",
              "scheduled": "2027-01-11T07:30:00Z", "estimated": null, "actual": null,
              "scheduledArrival": null, "estimatedArrival": null,
              "delayMinutes": null, "canceled": true, "departed": false,
              "score": null, "level": "canceled", "reasons": [], "deviations": []
            }
          ]
        }
        """.trimIndent()
        val r = json.decodeFromString(DeparturesResponse.serializer(), text)
        assertEquals("2027-01-11T06:12:00Z", r.updatedAt)
        assertEquals(2, r.departures.size)
        val a = r.departures[0]
        assertEquals(30, a.delayMinutes)
        assertEquals(80, a.score)
        assertNull(a.actual)
        assertEquals(Level.UNLIKELY, a.assessment)
        val b = r.departures[1]
        assertTrue(b.canceled)
        assertNull(b.score)
        assertEquals(Level.CANCELED, b.assessment)
    }

    @Test
    fun decodesDetail() {
        val text = """
        {
          "updatedAt": null,
          "departure": {
            "trafficDate": "2027-01-11", "trainNumber": "1234", "from": "Nkc", "to": "Nr",
            "scheduled": "2027-01-11T06:30:00Z", "estimated": null, "actual": null,
            "scheduledArrival": null, "estimatedArrival": null, "delayMinutes": null,
            "canceled": false, "departed": false, "score": 10, "level": "likely",
            "reasons": [], "deviations": []
          },
          "delayHistory": [
            {"observedAt": "2027-01-11T06:00:00Z", "estimated": "2027-01-11T06:40:00Z", "delayMinutes": 10, "canceled": false}
          ],
          "previousTrains": [
            {"trainNumber": "1232", "scheduled": "2027-01-11T05:30:00Z", "estimated": null, "actual": null,
             "delayMinutes": null, "canceled": false, "departed": true}
          ],
          "turningTrain": {"trainNumber": "1235", "from": "Nr", "to": "Nkc", "scheduledArrival": "2027-01-11T06:20:00Z",
             "estimatedArrival": null, "actualArrival": null, "delayMinutes": null, "canceled": true},
          "history": {"daysWithData": 2, "canceledCount": 0, "used": false,
             "outcomes": [{"trafficDate": "2027-01-10", "trainNumber": "1234", "outcome": "departed", "delayMinutes": 3}]},
          "messages": [{"id": "m1", "header": null, "text": "Signalfel", "startTime": null, "endTime": null}],
          "reasons": ["Vändande tåg är inställt"]
        }
        """.trimIndent()
        val d = json.decodeFromString(DetailResponse.serializer(), text)
        assertNull(d.updatedAt)
        assertEquals(Level.LIKELY, d.departure.assessment)
        assertEquals(10, d.delayHistory.single().delayMinutes)
        assertTrue(d.previousTrains.single().departed)
        assertTrue(d.turningTrain!!.canceled)
        assertFalse(d.history.used)
        assertEquals("departed", d.history.outcomes.single().outcome)
        assertNull(d.messages.single().header)
        assertEquals(1, d.reasons.size)
    }
}
