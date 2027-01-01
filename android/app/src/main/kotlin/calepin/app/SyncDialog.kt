package calepin.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning

@Composable
fun SyncDialog(
    state: NotebookState,
    ask: (Question) -> Unit,
    close: () -> Unit,
) {
    val recoveryKey = state.recoveryKey
    if (recoveryKey != null) {
        AlertDialog(
            onDismissRequest = close,
            title = { Text("Sync is on") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    SelectionContainer { Text(recoveryKey, fontFamily = FontFamily.Monospace) }
                    Text(
                        "This is your recovery key. Type it on another device to add it. " +
                            "Keep a copy somewhere safe and private: it opens your notes, " +
                            "and if every device is lost nothing else can.",
                    )
                }
            },
            confirmButton = { TextButton(onClick = close) { Text("Done") } },
        )
        return
    }
    val context = LocalContext.current
    ActionSheet(close) {
        listOf(
            Action("Scan the code on your Mac") {
                val onlyQrCodes = GmsBarcodeScannerOptions.Builder()
                    .setBarcodeFormats(Barcode.FORMAT_QR_CODE)
                    .build()
                GmsBarcodeScanning.getClient(context, onlyQrCodes).startScan()
                    .addOnSuccessListener { state.joinSync(it.rawValue.orEmpty()) }
                    .addOnFailureListener(state::report)
            },
            Action("Type a recovery key") { ask(Question.TypedKey) },
            Action("Start from this phone") { state.startSync() },
        )
    }
}
