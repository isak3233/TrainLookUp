package se.trainlookup.app

import java.io.IOException
import java.time.LocalDate
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import se.trainlookup.app.data.*
import se.trainlookup.app.util.TimeFormat

class TrainRepositoryTest {
    @get:Rule val folder = TemporaryFolder()

    private val today = TimeFormat.today()
    private val yesterday = LocalDate.parse(today).minusDays(1).toString()
    private var online = true
    private var listDate = today
    private val api = object : TrainApi {
        override suspend fun departures(from: String, to: String, date: String?): DeparturesResponse {
            if (!online) throw IOException()
            return DeparturesResponse(date = listDate, from = from, to = to)
        }

        override suspend fun detail(trafficDate: String, trainNumber: String): DetailResponse {
            if (!online) throw IOException()
            return DetailResponse(departure = Departure(trafficDate, trainNumber, "Nkc", "Nr", "2027-01-11T05:30:00Z"))
        }
    }

    @Test
    fun offlineListMustBeForToday() = runBlocking {
        val repo = TrainRepository(api, Json, folder.root)
        repo.departures(Direction.NK_NR)
        listDate = yesterday
        repo.departures(Direction.NR_NK)
        online = false
        assertTrue(repo.departures(Direction.NK_NR).offline)
        assertTrue(runCatching { repo.departures(Direction.NR_NK) }.exceptionOrNull() is IOException)
    }

    @Test
    fun offlineDetailMatchesTrainAndTrafficDate() = runBlocking {
        val repo = TrainRepository(api, Json, folder.root)
        val original = repo.detail(yesterday, "1234")
        repo.detail(today, "1235")
        online = false
        val cached = repo.detail(yesterday, "1234")
        assertTrue(cached.offline)
        assertEquals(original.data, cached.data)
        assertTrue(runCatching { repo.detail(today, "1234") }.exceptionOrNull() is IOException)
    }
}
