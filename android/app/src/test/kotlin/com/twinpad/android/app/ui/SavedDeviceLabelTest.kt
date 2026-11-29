package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * TEST-0269 — verifies CR-166 (SPEC-002 R32): las tarjetas de conexiones
 * guardadas muestran un nombre visible y la IP. Sin nombre persistido la
 * tarjeta usa la etiqueta del servidor; con nombre guardado lo respeta.
 */
class SavedDeviceLabelTest {
    private val fallback = "Servidor Twinpad"

    @Test
    fun `sin nombre guardado usa la etiqueta del servidor`() {
        assertEquals(fallback, savedDeviceLabel("", fallback))
        assertEquals(fallback, savedDeviceLabel("   ", fallback))
    }

    @Test
    fun `con nombre guardado lo respeta`() {
        assertEquals("PC de la sala", savedDeviceLabel("PC de la sala", fallback))
    }
}
