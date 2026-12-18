package se.trainlookup.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import se.trainlookup.app.data.Level

private val LightColors = lightColorScheme(primary = Color(0xFF1565C0))
private val DarkColors = darkColorScheme(primary = Color(0xFF90CAF9))

@Composable
fun TrainTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val context = LocalContext.current
    // minSdk 34 => dynamisk färg finns alltid.
    val scheme = if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    MaterialTheme(colorScheme = scheme, content = content)
}

/** Bedömningens färger är fasta (inte dynamiska) så att betydelsen alltid är densamma. */
data class LevelStyle(val text: String, val container: Color, val content: Color)

fun levelStyle(level: Level): LevelStyle = when (level) {
    Level.LIKELY -> LevelStyle("Går troligen", Color(0xFFC8E6C9), Color(0xFF1B5E20))
    Level.UNCERTAIN -> LevelStyle("Osäkert", Color(0xFFFFE082), Color(0xFF5D4000))
    Level.UNLIKELY -> LevelStyle("Går troligen inte", Color(0xFFFFCDD2), Color(0xFFB71C1C))
    Level.CANCELED -> LevelStyle("Inställt", Color(0xFF616161), Color(0xFFFFFFFF))
    Level.DEPARTED -> LevelStyle("Har avgått", Color(0xFFECEFF1), Color(0xFF455A64))
    Level.UNKNOWN -> LevelStyle("Okänt", Color(0xFFECEFF1), Color(0xFF455A64))
}
