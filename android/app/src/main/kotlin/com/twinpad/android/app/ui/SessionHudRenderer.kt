package com.twinpad.android.app.ui

import android.content.Context
import android.view.View
import android.widget.TextView
import androidx.core.view.isVisible
import com.twinpad.android.app.R
import com.twinpad.android.app.stream.StreamStats
import com.twinpad.android.app.wire.HostMetrics
import com.twinpad.android.app.wire.StreamRoutes
import com.twinpad.android.app.wire.VideoStageStatsCodec
import com.twinpad.android.app.wire.VideoStageStatsMessage

/**
 * HUD de la sesión: chip de fps/kbps (CR-112), línea de métricas en texto
 * (CR-198/CR-213) y bloque «Métricas avanzadas» (CR-054/CR-075). CR-214: un
 * único [MetricsLevel] excluyente decide qué capa se pinta.
 */
internal class SessionHudRenderer(
    private val context: Context,
    private val findView: (Int) -> View,
    private val stats: StreamStats,
    private val stageStats: () -> VideoStageStatsMessage?,
    private val routes: () -> StreamRoutes,
    private val hostMetrics: () -> HostMetrics?,
) {
    fun render(level: MetricsLevel) {
        renderChip(level.showsFps())
        renderMetricsText(level.showsText())
        val advancedVisible = level.showsAdvanced()
        renderStageLines(advancedVisible)
        renderStageDetails(advancedVisible)
    }

    /** CR-198/CR-213/CR-214: los datos del panel visual (CR-076 v2) en una
     * sola línea delgada en la parte superior, con el texto alineado a la
     * derecha; solo usa `host_metrics`, igual que el panel: la fuente es la PC,
     * no el teléfono (CR-079 v2). */
    private fun renderMetricsText(visible: Boolean) {
        val line = findView(R.id.hud_metrics_text) as TextView
        if (!visible) {
            line.isVisible = false
            return
        }
        line.text = MetricsText.line(hostMetrics())
        line.isVisible = true
    }

    private fun renderChip(hudVisible: Boolean) {
        val chip = findView(R.id.hud_chip) as TextView
        if (!hudVisible) {
            chip.isVisible = false
            return
        }
        stats.refresh()
        chip.text =
            context.getString(
                R.string.hud_chip_text,
                "%.0f fps".format(stats.fps),
                "%.0f fps".format(stats.receiveFps),
                "%.1f".format(stats.kbps / KBPS_PER_MBPS),
            )
        chip.isVisible = true
    }

    /** CR-214: el nivel 4 muestra siempre el bloque avanzado; sin estadísticas
     * de etapa se pinta «—» (nunca se inventan datos). */
    private fun renderStageLines(advancedVisible: Boolean) {
        val stageLine = findView(R.id.hud_stage) as TextView
        if (!advancedVisible) {
            stageLine.isVisible = false
            return
        }
        val formatted = stageStats()?.let(VideoStageStatsCodec::format) ?: NO_DATA
        stageLine.text = context.getString(R.string.hud_stage_title) + "\n" + formatted
        stageLine.isVisible = true
    }

    /** CR-146 (SPEC-002 R26): transporte de cada flujo (`Vídeo`/`Audio`/
     * `Inputs`) más lo que reporta el Plugin: backend del encoder (`HW`) y las
     * resoluciones de entrada (`E`, pre-escala) y salida (`S`). CR-214: sin
     * mensaje de etapa se muestran los flujos conocidos y se omiten HW/E/S. */
    private fun renderStageDetails(advancedVisible: Boolean) {
        val details = findView(R.id.hud_stage_details) as TextView
        if (!advancedVisible) {
            details.isVisible = false
            return
        }
        val detailsText = VideoStageStatsCodec.formatDetails(stageStats(), routes()) ?: NO_DATA
        details.text = detailsText
        details.isVisible = true
    }

    private companion object {
        /** CR-112: el chip muestra Mbps con un decimal. */
        const val KBPS_PER_MBPS = 1000.0

        /** Dato no disponible: mismo marcador que los gauges. */
        const val NO_DATA = "—"
    }
}
