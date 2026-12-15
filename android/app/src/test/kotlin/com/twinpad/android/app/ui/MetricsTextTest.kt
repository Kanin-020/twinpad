package com.twinpad.android.app.ui

import com.twinpad.android.app.wire.HostMetrics
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * CR-198/CR-213 / TEST-0303: la línea de métricas en texto muestra los mismos
 * datos del panel visual (CR-076 v2) en una sola línea y deja «—» en lo que
 * el host no reporta, sin inventar números.
 */
class MetricsTextTest {
    private fun metrics(
        gpu: Int? = 5,
        cpuTemp: Int? = 48,
        gpuTemp: Int? = null,
        vram: Pair<Long, Long>? = null,
    ) = HostMetrics(
        cpuPercent = 12,
        gpuPercent = gpu,
        ramUsedMb = 9_523,
        ramTotalMb = 15_974,
        gameFps = 59.8f,
        cpuTempC = cpuTemp,
        gpuTempC = gpuTemp,
        vramUsedMb = vram?.first,
        vramTotalMb = vram?.second,
    )

    @Test
    fun `sin host metrics todo queda sin dato en una sola linea`() {
        assertEquals(
            "CPU — · GPU — · RAM — · VRAM — · FPS — · Temp CPU — · GPU —",
            MetricsText.line(null),
        )
    }

    @Test
    fun `pinta los mismos datos del panel visual en una sola linea`() {
        // El separador decimal sigue al idioma del teléfono, como los gauges.
        val ram = "%.1f GB".format(9_523 / 1024.0) + " / " + "%.1f GB".format(15_974 / 1024.0)
        assertEquals(
            "CPU 12 % · GPU 5 % · RAM $ram · VRAM 812 / 2048 MB · FPS " +
                "%.1f".format(59.8f) + " · Temp CPU 48 °C · GPU 40 °C",
            MetricsText.line(metrics(vram = 812L to 2048L, gpuTemp = 40)),
        )
    }

    @Test
    fun `los datos que el host no reporta quedan como sin dato`() {
        val line = MetricsText.line(metrics(gpu = null, gpuTemp = null))
        assertEquals(
            "CPU 12 % · GPU — · RAM " + "%.1f GB".format(9_523 / 1024.0) + " / " +
                "%.1f GB".format(15_974 / 1024.0) + " · VRAM — · FPS " +
                "%.1f".format(59.8f) + " · Temp CPU 48 °C · GPU —",
            line,
        )
    }

    @Test
    fun `sin fps del juego queda sin dato`() {
        val metrics =
            HostMetrics(cpuPercent = 1, gpuPercent = null, ramUsedMb = 1, ramTotalMb = 2, gameFps = null)
        assertEquals(
            "CPU 1 % · GPU — · RAM 0.0 GB / 0.0 GB · VRAM — · FPS — · Temp CPU — · GPU —",
            MetricsText.line(metrics),
        )
    }
}
