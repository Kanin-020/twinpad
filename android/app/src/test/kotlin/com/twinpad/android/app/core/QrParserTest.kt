package com.twinpad.android.app.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test
import java.util.Base64

/**
 * TEST-0242 — verifies SPEC-001 §4.1 (`b` opcional, E5) y SPEC-012 R2
 * (CR-144): la app solo ofrece el medio Bluetooth cuando el QR trae una
 * dirección BT canónica.
 */
class QrParserTest {
    private val token: String =
        Base64.getUrlEncoder().withoutPadding().encodeToString(ByteArray(32) { 3 })
    private val bt = "F8:89:D2:AE:DE:7A"

    private fun uri(vararg extra: String): String {
        val base = "twinpad://v1#s=192.168.1.50&p=8420&t=$token"
        return (listOf(base) + extra).joinToString("&")
    }

    @Test
    fun qr_without_bt_keeps_bt_addr_null() {
        assertNull(QrParser.parse(uri()).btAddr)
    }

    @Test
    fun qr_with_bt_exposes_canonical_address() {
        val payload = QrParser.parse(uri("b=$bt"))
        assertEquals(bt, payload.btAddr)
        assertEquals("192.168.1.50", payload.serverAddr)
        assertEquals(8420, payload.serverPort)
    }

    @Test
    fun bt_key_order_is_free() {
        val raw = "twinpad://v1#b=$bt&t=$token&p=8420&s=192.168.1.50"
        assertEquals(bt, QrParser.parse(raw).btAddr)
    }

    @Test
    fun malformed_bt_address_is_e5() {
        // Minúsculas, separador incorrecto, corta, larga, no hexadecimal y vacía.
        val invalid =
            listOf(
                "f8:89:d2:ae:de:7a",
                "F8-89-D2-AE-DE-7A",
                "F8:89:D2:AE:DE",
                "F8:89:D2:AE:DE:7A:00",
                "F8:89:D2:AE:DE:ZZ",
                "",
            )
        invalid.forEach { value ->
            assertThrows(PairingException::class.java) {
                QrParser.parse(uri("b=$value"))
            }
        }
    }

    @Test
    fun duplicated_bt_key_is_e5() {
        assertThrows(PairingException::class.java) {
            QrParser.parse(uri("b=$bt", "b=$bt"))
        }
    }

    @Test
    fun scan_carries_bt_address_into_connect_effect() {
        val machine = PairingStateMachine()
        val effects = machine.onEvent(PairingEvent.QrScanned(uri("b=$bt")))
        val connect = effects.filterIsInstance<Effect.Connect>().single()
        assertEquals(bt, connect.btAddr)
        assertEquals(8420, connect.port)
    }
}
