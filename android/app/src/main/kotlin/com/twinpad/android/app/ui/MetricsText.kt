package com.twinpad.android.app.ui

import com.twinpad.android.app.wire.HostMetrics

/** Sin dato: misma marca que los gauges (el texto nunca inventa números). */
private const val NO_DATA = "—"

/** Separador de la línea de encabezado (porcentajes). */
private const val SEP = " · "

/**
 * CR-198: bloque de **métricas en texto** del HUD. Pinta los mismos datos que
 * el panel visual (CR-076 v2: CPU, GPU, RAM, VRAM, FPS del juego y
 * temperaturas del host) pero como líneas de texto, con el mismo aspecto del
 * chip de fps (CR-112). Función pura: el formato se prueba sin Android y el
 * render solo la escribe en la `TextView`.
 */
internal object MetricsText {
    private const val MB_PER_GB = 1024.0
    private const val PERCENT_FORMAT = "%.0f %%"
    private const val GB_FORMAT = "%.1f GB"
    private const val FPS_FORMAT = "%.1f"
    private const val TEMP_FORMAT = "%.0f °C"

    /** Líneas del bloque; `null` (sin `host_metrics` aún) deja todo en «—». */
    fun lines(metrics: HostMetrics?): List<String> =
        listOf(
            "CPU " + percent(metrics?.cpuPercent) + SEP + "GPU " + percent(metrics?.gpuPercent),
            "RAM " + ram(metrics),
            "VRAM " + vram(metrics?.vramUsedMb, metrics?.vramTotalMb),
            "FPS " + metrics?.gameFps?.let { FPS_FORMAT.format(it) }.orNoData(),
            "Temp CPU " + temp(metrics?.cpuTempC) + SEP + "GPU " + temp(metrics?.gpuTempC),
        )

    private fun percent(value: Int?): String = value?.let { PERCENT_FORMAT.format(it.toDouble()) }.orNoData()

    private fun ram(metrics: HostMetrics?): String {
        if (metrics == null || metrics.ramTotalMb < 1L) return NO_DATA
        return GB_FORMAT.format(metrics.ramUsedMb / MB_PER_GB) +
            " / " + GB_FORMAT.format(metrics.ramTotalMb / MB_PER_GB)
    }

    /** VRAM en MB usada/total; sin par válido del DRM queda «—» (CR-086). */
    private fun vram(
        usedMb: Long?,
        totalMb: Long?,
    ): String {
        if (usedMb == null || totalMb == null || totalMb <= 0L) return NO_DATA
        return "$usedMb / $totalMb MB"
    }

    private fun temp(value: Int?): String = value?.let { TEMP_FORMAT.format(it.toDouble()) }.orNoData()

    private fun String?.orNoData(): String = this ?: NO_DATA
}
