package calepin.app

import android.content.Context
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.CreateDocument
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.core.app.ShareCompat
import androidx.core.content.FileProvider
import calepin.core.Item
import java.io.File
import java.time.LocalDate

@Composable
fun rememberExport(state: NotebookState): () -> Unit {
    val context = LocalContext.current
    val askWhere = rememberLauncherForActivityResult(CreateDocument("application/zip")) { chosen ->
        if (chosen != null) {
            state.export(
                openZip = { context.contentResolver.openOutputStream(chosen) },
                showDone = { Toast.makeText(context, "Notes exported", Toast.LENGTH_SHORT).show() },
            )
        }
    }
    return { askWhere.launch("Calepin ${LocalDate.now()}.zip") }
}

fun share(page: Item, state: NotebookState, context: Context) =
    state.share(page, File(context.cacheDir, "shared")) { files ->
        val isPageAlone = files.size == 1
        val message = ShareCompat.IntentBuilder(context)
            .setType(if (isPageAlone) "text/markdown" else "*/*")
        for (file in files) {
            message.addStream(
                FileProvider.getUriForFile(context, "${context.packageName}.shared", file),
            )
        }
        message.startChooser()
    }
