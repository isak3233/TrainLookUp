package se.trainlookup.app

import android.app.Application
import android.content.Context
import java.util.concurrent.TimeUnit
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import retrofit2.Retrofit
import retrofit2.converter.kotlinx.serialization.asConverterFactory
import se.trainlookup.app.data.Prefs
import se.trainlookup.app.data.TrainApi
import se.trainlookup.app.data.TrainRepository

class AppContainer(context: Context) {
    val json = Json { ignoreUnknownKeys = true }

    val prefs = Prefs(context)

    private val client = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .build()

    private val api: TrainApi = Retrofit.Builder()
        .baseUrl(BuildConfig.SERVER_URL)
        .client(client)
        .addConverterFactory(json.asConverterFactory("application/json".toMediaType()))
        .build()
        .create(TrainApi::class.java)

    val repository = TrainRepository(api, json, context.filesDir)
}

class TrainApp : Application() {
    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(applicationContext)
    }
}
