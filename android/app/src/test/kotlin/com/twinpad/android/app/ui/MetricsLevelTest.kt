package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * CR-213/CR-214 / TEST-0315: el slider de 4 niveles es excluyente — cada
 * nivel activa solo su capa del HUD (FPS, texto o avanzadas), nunca las
 * anteriores a la vez.
 */
class MetricsLevelTest {
    @Test
    fun `cada nivel muestra solo su capa del HUD`() {
        val expected =
            mapOf(
                MetricsLevel.OFF to Triple(false, false, false),
                MetricsLevel.FPS to Triple(true, false, false),
                MetricsLevel.TEXT to Triple(false, true, false),
                MetricsLevel.ADVANCED to Triple(false, false, true),
            )
        MetricsLevel.entries.forEach { level ->
            val (fps, text, advanced) = expected.getValue(level)
            assertEquals(level.name, fps, level.showsFps())
            assertEquals(level.name, text, level.showsText())
            assertEquals(level.name, advanced, level.showsAdvanced())
        }
    }

    @Test
    fun `el valor del slider se mapea al nivel`() {
        assertEquals(MetricsLevel.OFF, MetricsLevel.fromSliderValue(0))
        assertEquals(MetricsLevel.FPS, MetricsLevel.fromSliderValue(1))
        assertEquals(MetricsLevel.TEXT, MetricsLevel.fromSliderValue(2))
        assertEquals(MetricsLevel.ADVANCED, MetricsLevel.fromSliderValue(3))
        assertEquals(MetricsLevel.OFF, MetricsLevel.fromSliderValue(99))
    }
}
