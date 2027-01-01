package calepin.app

import android.content.Context
import android.text.format.DateUtils
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import calepin.core.PageVersion

@Composable
fun HistoryScreen(history: PageHistory, state: NotebookState) {
    BackHandler {
        if (history.shownVersion == null) state.closeHistory() else history.shownVersion = null
    }
    SlidingScreens(history.shownVersion, depth = { if (it == null) 0 else 1 }) { version ->
        if (version == null) VersionList(history) else PastPage(history, version, state)
    }
}

@Composable
private fun PastPage(history: PageHistory, version: PageVersion, state: NotebookState) {
    val past = remember(version) { state.pastPage(history.page, version) }
    Box(Modifier.fillMaxSize()) {
        when (past) {
            is OpenedPage.OfNote -> NoteScreen(past.name, past.note, state, isReadOnly = true)
            is OpenedPage.OfWhiteboard -> BoardScreen(past.board, isReadOnly = true)
            null -> {}
        }
        if (version != history.versions.first()) {
            RestoreButton(Modifier.align(Alignment.BottomCenter)) {
                state.restore(history.page, version)
            }
        }
    }
}

@Composable
private fun VersionList(history: PageHistory) {
    val context = LocalContext.current
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        Text(
            "History of “${history.page.name}”",
            Modifier.padding(24.dp, 20.dp),
            color = LocalColours.current.faint,
            fontSize = 14.sp,
        )
        LazyColumn(Modifier.weight(1f), reverseLayout = true) {
            items(history.versions) { version ->
                val isCurrent = version == history.versions.first()
                ItemRow(
                    version.label(context),
                    if (isCurrent) PagePreview.Line("Current version") else null,
                    activate = { history.shownVersion = version },
                )
            }
        }
    }
}

private fun PageVersion.label(context: Context): String {
    val time = editedUntil?.toEpochMilli() ?: return "Earlier"
    return DateUtils.getRelativeDateTimeString(
        context,
        time,
        DateUtils.DAY_IN_MILLIS,
        DateUtils.WEEK_IN_MILLIS,
        0,
    ).toString()
}

@Composable
private fun RestoreButton(modifier: Modifier, restore: () -> Unit) {
    val colours = LocalColours.current
    Text(
        "Restore",
        modifier
            .navigationBarsPadding()
            .padding(bottom = 12.dp)
            .clip(CircleShape)
            .background(colours.ink)
            .clickable(onClick = restore)
            .padding(28.dp, 15.dp),
        color = colours.page,
        fontSize = 16.sp,
        fontWeight = FontWeight.SemiBold,
    )
}
