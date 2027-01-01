package calepin.app

import android.content.res.AssetManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.LocalActivity
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Typography
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import calepin.core.ControlIcon
import calepin.core.Palette
import calepin.core.Polyline
import calepin.core.iconLinesOn24UnitGrid
import calepin.core.paletteRgb

// WHY: touch does not work on the top centimetre of the owner's phone
val UNTOUCHABLE_TOP = 64.dp

class Colours(palette: Palette) {
    val page = opaque(palette.page)
    val side = opaque(palette.side)
    val ink = opaque(palette.ink)
    val faint = opaque(palette.faint)
    val symbol = opaque(palette.symbol)
    val line = opaque(palette.line)
    val selected = opaque(palette.selected)
    val noteLink = opaque(palette.noteLink)
    val webLink = opaque(palette.webLink)

    private fun opaque(rgb: UInt) = Color(0xFF000000 or rgb.toLong())
}

val LocalColours = staticCompositionLocalOf { Colours(paletteRgb(dark = false)) }

@Composable
fun CalepinTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val activity = LocalActivity.current as? ComponentActivity
    LaunchedEffect(dark) { activity?.enableEdgeToEdge() }
    val colours = remember(dark) { Colours(paletteRgb(dark)) }
    val assets = LocalContext.current.assets
    val typography = remember(assets) { typography(instrumentSans(assets)) }
    CompositionLocalProvider(LocalColours provides colours) {
        MaterialTheme(materialColours(colours), typography = typography) {
            Surface(Modifier.fillMaxSize(), content = content)
        }
    }
}

private fun materialColours(colours: Colours): ColorScheme = lightColorScheme(
    primary = colours.ink,
    onPrimary = colours.page,
    surface = colours.page,
    onSurface = colours.ink,
    onSurfaceVariant = colours.faint,
    surfaceContainerHigh = colours.side,
    outline = colours.symbol,
)

private fun instrumentSans(assets: AssetManager) = FontFamily(
    listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
        .flatMap { weight ->
            val variation = FontVariation.Settings(FontVariation.weight(weight.weight))
            listOf(
                Font("InstrumentSans.ttf", assets, weight, FontStyle.Normal, variation),
                Font("InstrumentSans-Italic.ttf", assets, weight, FontStyle.Italic, variation),
            )
        },
)

private fun typography(family: FontFamily) = with(Typography()) {
    copy(
        headlineSmall = headlineSmall.copy(fontFamily = family),
        bodyLarge = bodyLarge.copy(fontFamily = family),
        bodyMedium = bodyMedium.copy(fontFamily = family),
        bodySmall = bodySmall.copy(fontFamily = family),
        labelLarge = labelLarge.copy(fontFamily = family),
    )
}

fun Modifier.floating(shape: Shape, colours: Colours, opacity: Float = 1f) =
    dropShadow(
        shape,
        Shadow(16.dp, Color.Black.copy(alpha = 0.13f * opacity), offset = DpOffset(0.dp, 4.dp)),
    )
        .background(colours.page.copy(alpha = opacity), shape)
        .border(1.dp, colours.line.copy(alpha = opacity), shape)

@Composable
fun <Screen> SlidingScreens(
    shown: Screen,
    depth: (Screen) -> Int,
    content: @Composable (Screen) -> Unit,
) {
    AnimatedContent(
        shown,
        transitionSpec = {
            val side = if (depth(targetState) < depth(initialState)) -1 else 1
            val enter = slideInHorizontally { side * it / 8 } + fadeIn()
            val exit = slideOutHorizontally { -side * it / 8 } + fadeOut()
            enter togetherWith exit using null
        },
    ) { screen -> content(screen) }
}

@Composable
fun LineDrawing(
    lines: List<Polyline>,
    color: Color,
    lineWidth: Float,
    modifier: Modifier,
    scale: Float = 1f,
) {
    Canvas(modifier) {
        val pixelsPerUnit = density * scale
        val path = Path()
        for (line in lines) {
            val start = line.positions.first()
            path.moveTo(start.x * pixelsPerUnit, start.y * pixelsPerUnit)
            for (position in line.positions.drop(1)) {
                path.lineTo(position.x * pixelsPerUnit, position.y * pixelsPerUnit)
            }
        }
        val stroke = Stroke(lineWidth * density, cap = StrokeCap.Round, join = StrokeJoin.Round)
        drawPath(path, color, style = stroke)
    }
}

@Composable
fun Icon(icon: ControlIcon, color: Color, size: Dp) {
    val scale = size.value / 24
    LineDrawing(
        lines = remember(icon) { iconLinesOn24UnitGrid(icon) },
        color = color,
        lineWidth = 1.5f * scale,
        modifier = Modifier.size(size),
        scale = scale,
    )
}
