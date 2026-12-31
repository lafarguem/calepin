package calepin.app

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp

@Composable
fun ItemRow(
    name: String,
    preview: PagePreview?,
    activate: () -> Unit,
    depth: Int = 0,
    pageCount: UInt? = null,
    isDragged: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val colours = LocalColours.current
    Row(
        Modifier
            .fillMaxWidth()
            .clickable(
                interactionSource = null,
                indication = if (isDragged) null else LocalIndication.current,
                onClick = activate,
            )
            .then(modifier)
            .heightIn(min = 66.dp)
            .padding(start = 24.dp + 20.dp * depth, top = 9.dp, end = 20.dp, bottom = 9.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                name,
                color = colours.ink,
                fontSize = 22.sp,
                fontWeight = if (pageCount == null) FontWeight.Medium else FontWeight.Bold,
                letterSpacing = (-0.01).em,
                lineHeight = 1.35.em,
            )
            if (preview is PagePreview.Line && preview.text.isNotEmpty()) {
                Text(
                    preview.text,
                    color = colours.faint,
                    fontSize = 14.sp,
                    letterSpacing = 0.sp,
                    lineHeight = 1.35.em,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        pageCount?.let { Text("$it", color = colours.faint, fontSize = 14.sp) }
        if (preview is PagePreview.Picture) {
            val shape = RoundedCornerShape(10.dp)
            LineDrawing(
                preview.lines,
                colours.ink,
                lineWidth = 1f,
                Modifier
                    .background(colours.side, shape)
                    .border(1.dp, colours.line, shape)
                    .padding(6.dp)
                    .size(PagePreview.PICTURE_SIZE),
            )
        }
    }
}
