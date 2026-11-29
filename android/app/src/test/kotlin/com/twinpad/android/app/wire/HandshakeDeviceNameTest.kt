package com.twinpad.android.app.wire

import com.twinpad.android.app.core.PairingException
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * TEST-0271 — verifies CR-168 (SPEC-001 §4.2): `pair_ack` lleva el nombre
 * legible del PC en `device_name` (opcional, 1–64 caracteres sin controles).
 * El codec lo emite solo cuando existe, lo decodifica tal cual y rechaza un
 * nombre inválido como cualquier otra desviación del contrato (E4).
 */
class HandshakeDeviceNameTest {
    /** `session_id` de 16 bytes en base64url sin relleno. */
    private val sessionId = "AAAAAAAAAAAAAAAAAAAAAA"

    @Test
    fun `ack con nombre viaja con device_name y vuelve intacto`() {
        val line = HandshakeCodec.encode(HandshakeMessage.Ack(sessionId, "fedora"))

        assertTrue(line.contains("\"device_name\":\"fedora\""))
        val ack = HandshakeCodec.decode(line) as HandshakeMessage.Ack
        assertEquals(sessionId, ack.sessionId)
        assertEquals("fedora", ack.deviceName)
    }

    @Test
    fun `ack sin nombre omite el campo y decodifica null`() {
        val line = HandshakeCodec.encode(HandshakeMessage.Ack(sessionId))

        assertTrue(!line.contains("device_name"))
        assertNull((HandshakeCodec.decode(line) as HandshakeMessage.Ack).deviceName)
    }

    @Test
    fun `un nombre invalido invalida la linea`() {
        val invalid = listOf(" fedora", "fedora ", "", "a".repeat(65), "fe\ndora")
        for (name in invalid) {
            val line =
                """{"type":"pair_ack","session_id":"$sessionId","device_name":${JsonPrimitive(name)}}"""
            assertThrows(PairingException::class.java) { HandshakeCodec.decode(line) }
        }
    }
}
