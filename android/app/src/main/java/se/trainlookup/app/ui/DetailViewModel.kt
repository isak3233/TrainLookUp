package se.trainlookup.app.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import java.time.Instant
import se.trainlookup.app.util.TimeFormat
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import se.trainlookup.app.AppContainer
import se.trainlookup.app.data.DetailResponse
import se.trainlookup.app.data.TrainRepository
import se.trainlookup.app.data.errorMessage

data class DetailUiState(
    val stale: Boolean = false,
    val cachedAtMillis: Long? = null,
    val loading: Boolean = true,
    val refreshing: Boolean = false,
    val detail: DetailResponse? = null,
    val error: String? = null,
)

class DetailViewModel(
    private val repo: TrainRepository,
    private val trafficDate: String,
    private val trainNumber: String,
) : ViewModel() {
    private val _state = MutableStateFlow(DetailUiState())
    val state: StateFlow<DetailUiState> = _state.asStateFlow()

    private var job: Job? = null

    fun refresh(manual: Boolean = true) {
        job?.cancel()
        job = viewModelScope.launch {
            if (manual) _state.update { it.copy(refreshing = true) }
            try {
                val d = repo.detail(trafficDate, trainNumber)
                _state.value = DetailUiState(
                    loading = false,
                    detail = d.data,
                    stale = TimeFormat.isStale(d.data.updatedAt, Instant.now()),
                    cachedAtMillis = d.cachedAtMillis,
                )
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update { it.copy(
                    loading = false,
                    refreshing = false,
                    stale = TimeFormat.isStale(it.detail?.updatedAt, Instant.now()),
                    error = errorMessage(e),
                ) }
            }
        }
    }

    companion object {
        fun factory(container: AppContainer, trafficDate: String, trainNumber: String) = viewModelFactory {
            initializer { DetailViewModel(container.repository, trafficDate, trainNumber) }
        }
    }
}
