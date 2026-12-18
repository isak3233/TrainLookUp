package se.trainlookup.app.data

import android.content.Context

class Prefs(context: Context) {
    private val sp = context.getSharedPreferences("trainlookup", Context.MODE_PRIVATE)

    var direction: Direction
        get() = Direction.fromPreference(sp.getString(KEY_DIRECTION, null))
        set(value) {
            sp.edit().putString(KEY_DIRECTION, value.name).apply()
        }

    private companion object {
        const val KEY_DIRECTION = "direction"
    }
}
