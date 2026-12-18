package se.trainlookup.app.data

import retrofit2.http.GET
import retrofit2.http.Path
import retrofit2.http.Query

interface TrainApi {
    @GET("api/departures")
    suspend fun departures(
        @Query("from") from: String,
        @Query("to") to: String,
        @Query("date") date: String? = null,
    ): DeparturesResponse

    @GET("api/departures/{trafficDate}/{trainNumber}")
    suspend fun detail(
        @Path("trafficDate") trafficDate: String,
        @Path("trainNumber") trainNumber: String,
    ): DetailResponse
}
