package se.trainlookup.app.data

import java.io.File
import kotlinx.serialization.KSerializer
import se.trainlookup.app.util.TimeFormat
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
    suspend fun departures(dir: Direction): Loaded<DeparturesResponse> =
        load(
            File(cacheDir, "departures_${dir.from}_${dir.to}.json"),
            DeparturesResponse.serializer(),
            { it.date == TimeFormat.today() },
        ) { api.departures(dir.from, dir.to) }

    suspend fun detail(trafficDate: String, trainNumber: String): Loaded<DetailResponse> =
        load(
            File(cacheDir, "detail_$trainNumber.json"),
            DetailResponse.serializer(),
            { it.departure.trafficDate == trafficDate && it.departure.trainNumber == trainNumber },
        ) { api.detail(trafficDate, trainNumber) }

    private suspend fun <T> load(
        file: File,
        serializer: KSerializer<T>,
        valid: (T) -> Boolean,
        fetch: suspend () -> T,
    ): Loaded<T> {
        val response = try {
            fetch()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            if (e is HttpException && e.code() == 404) throw e
            return withContext(Dispatchers.IO) {
                val cached = runCatching { json.decodeFromString(serializer, file.readText()) }
                    .getOrNull()?.takeIf(valid) ?: throw e
                Loaded(cached, offline = true, cachedAtMillis = file.lastModified())
            }
        }
        withContext(Dispatchers.IO) {
            runCatching { file.writeText(json.encodeToString(serializer, response)) }
        }
        return Loaded(response, offline = false, cachedAtMillis = null)
    }
}

fun errorMessage(e: Throwable): String =
    if (e is HttpException && e.code() == 404) {
        "Tåget hittades inte på servern."
    } else {
        "Kunde inte hämta data från servern."
    }
