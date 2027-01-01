package calepin.app

import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.CreateDocument
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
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
