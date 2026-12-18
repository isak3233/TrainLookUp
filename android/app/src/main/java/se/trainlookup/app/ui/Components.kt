package se.trainlookup.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import se.trainlookup.app.data.Level
import se.trainlookup.app.ui.theme.levelStyle

const val DISCLAIMER = "Bedömningen är en gissning. Ett tåg som ser ut att ställas in kan ändå gå."

@Composable
fun AssessmentChip(level: Level, modifier: Modifier = Modifier) {
    val style = levelStyle(level)
    Surface(
        modifier = modifier,
        shape = MaterialTheme.shapes.small,
        color = style.container,
        contentColor = style.content,
    ) {
        Row(modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)) {
            val prefix = if (level == Level.CANCELED) "✕ " else ""
            Text(
                text = prefix + style.text,
                style = MaterialTheme.typography.labelLarge,
                fontWeight = FontWeight.Bold,
            )
        }
    }
}

@Composable
fun Banner(text: String, isWarning: Boolean, modifier: Modifier = Modifier) {
    val container = if (isWarning) MaterialTheme.colorScheme.errorContainer else MaterialTheme.colorScheme.secondaryContainer
    val content = if (isWarning) MaterialTheme.colorScheme.onErrorContainer else MaterialTheme.colorScheme.onSecondaryContainer
    Surface(modifier = modifier, shape = MaterialTheme.shapes.medium, color = container, contentColor = content) {
        Column(modifier = Modifier.padding(12.dp)) {
            Text(text, style = MaterialTheme.typography.bodyMedium)
        }
    }
}
