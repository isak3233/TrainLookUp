package se.trainlookup.app.data

import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import retrofit2.HttpException

/** Svar från servern, eller från cachen om nätet inte gick att nå. */
data class Loaded<T>(
    val data: T,
    val offline: Boolean,
    /** Tidpunkt då cachen sparades (epoch millis), bara satt när offline. */
    val cachedAtMillis: Long?,
)

class TrainRepository(
    private val api: TrainApi,
    private val json: Json,
    private val cacheDir: File,
) {
    private fun cacheFile(dir: Direction) = File(cacheDir, "departures_${dir.from}_${dir.to}.json")

    suspend fun departures(dir: Direction): Loaded<DeparturesResponse> {
        try {
            val response = api.departures(dir.from, dir.to)
            withContext(Dispatchers.IO) {
                runCatching {
                    cacheFile(dir).writeText(
                        json.encodeToString(DeparturesResponse.serializer(), response),
                    )
                }
            }
            return Loaded(response, offline = false, cachedAtMillis = null)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            val cached = withContext(Dispatchers.IO) {
                val f = cacheFile(dir)
                if (f.exists()) {
                    runCatching {
                        json.decodeFromString(DeparturesResponse.serializer(), f.readText()) to f.lastModified()
                    }.getOrNull()
                } else {
                    null
                }
            } ?: throw e
            return Loaded(cached.first, offline = true, cachedAtMillis = cached.second)
        }
    }

    suspend fun detail(trafficDate: String, trainNumber: String): DetailResponse =
        api.detail(trafficDate, trainNumber)
}

fun errorMessage(e: Throwable): String =
    if (e is HttpException && e.code() == 404) {
        "Tåget hittades inte på servern."
    } else {
        "Kunde inte hämta data från servern."
    }
