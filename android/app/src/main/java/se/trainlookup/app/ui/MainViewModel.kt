package se.trainlookup.app.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import java.time.Instant
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import se.trainlookup.app.AppContainer
import se.trainlookup.app.data.Departure
import se.trainlookup.app.data.Direction
import se.trainlookup.app.data.Prefs
import se.trainlookup.app.data.TrainRepository
import se.trainlookup.app.data.errorMessage
import se.trainlookup.app.util.TimeFormat

data class MainUiState(
    val direction: Direction,
    val date: String? = null,
    val stale: Boolean = false,
    val loaded: Boolean = false,
    val refreshing: Boolean = false,
    val departures: List<Departure> = emptyList(),
    val updatedAt: String? = null,
    val offline: Boolean = false,
    val cachedAtMillis: Long? = null,
    val error: String? = null,
)

class MainViewModel(
    private val repo: TrainRepository,
    private val prefs: Prefs,
) : ViewModel() {
    private val _state = MutableStateFlow(MainUiState(direction = prefs.direction))
    val state: StateFlow<MainUiState> = _state.asStateFlow()

    private var job: Job? = null

    fun selectDirection(direction: Direction) {
        if (direction == _state.value.direction) return
        prefs.direction = direction
        _state.value = MainUiState(direction = direction)
        load(manual = false)
    }

    fun refresh(manual: Boolean = false) = load(manual)

    private fun load(manual: Boolean) {
        job?.cancel()
        val direction = _state.value.direction
        job = viewModelScope.launch {
            if (manual) _state.update { it.copy(refreshing = true) }
            try {
                val result = repo.departures(direction)
                val now = Instant.now()
                val upcoming = result.data.departures.filter { TimeFormat.isUpcoming(it, now) }
                _state.update {
                    it.copy(
                        loaded = true,
                        date = result.data.date,
                        stale = TimeFormat.isStale(result.data.updatedAt, now),
                        refreshing = false,
                        departures = upcoming,
                        updatedAt = result.data.updatedAt,
                        offline = result.offline,
                        cachedAtMillis = result.cachedAtMillis,
                        error = null,
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                val now = Instant.now()
                _state.update { old ->
                    if (old.date != TimeFormat.today()) {
                        MainUiState(direction, error = errorMessage(e))
                    } else {
                        old.copy(
                            refreshing = false,
                            stale = TimeFormat.isStale(old.updatedAt, now),
                            departures = old.departures.filter { TimeFormat.isUpcoming(it, now) },
                            error = errorMessage(e),
                        )
                    }
                }
            }
        }
    }

    companion object {
        fun factory(container: AppContainer) = viewModelFactory {
            initializer { MainViewModel(container.repository, container.prefs) }
        }
    }
}
