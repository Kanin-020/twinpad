package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * TEST-0267 — verifies CR-165 (SPEC-002 R31): un interruptor de envío solo
 * puede quedar encendido si el teléfono tiene el hardware. NFC, micrófono y
 * cámara ausentes producen aviso (toast + vuelta a apagado) y el mismo
 * dispositivo con hardware presente se enciende con normalidad.
 *
 * La consulta real a `PackageManager` y el toast se verifican en un teléfono;
 * aquí se cubre la decisión pura que usa el drawer.
 */
class DeviceSendGateTest {
    @Test
    fun `encender con hardware presente se aplica`() {
        assertEquals(DeviceSendDecision.ENABLE, DeviceSendGate.decide(requested = true, available = true))
    }

    @Test
    fun `encender sin hardware avisa en los tres dispositivos`() {
        assertEquals(3, DeviceSend.entries.size)
        assertTrue(DeviceSend.entries.all { DeviceSendGate.decide(true, false) == DeviceSendDecision.WARN })
    }

    @Test
    fun `apagar se aplica aunque falte el hardware`() {
        assertEquals(DeviceSendDecision.ENABLE, DeviceSendGate.decide(requested = false, available = false))
        assertEquals(DeviceSendDecision.ENABLE, DeviceSendGate.decide(requested = false, available = true))
    }
}
