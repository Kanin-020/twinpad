package com.twinpad.android.app.pairing

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * TEST-0261 — verifies SPEC-012 R5/R9 (CR-149): el fallback BT del modo `AUTO`
 * se consume una sola vez y deja de existir al completarse el Handshake, para
 * que una caída de la sesión ya establecida siga el camino de HB5 en vez de
 * abrir un SPP con un Handshake consumido (el servidor respondería E3).
 */
class AutoBtFallbackTest {
    private val fallback = AutoBtFallback()

    @Test
    fun claimReturnsTheHandshakeOnlyOnce() {
        fallback.arm("AA:BB:CC:DD:EE:FF", "{\"type\":\"pair_request\"}")

        assertEquals(
            AutoBtFallback.Request("AA:BB:CC:DD:EE:FF", "{\"type\":\"pair_request\"}"),
            fallback.claim(),
        )
        assertNull("dos caídas seguidas no abren dos SPP", fallback.claim())
    }

    @Test
    fun clearDropsThePendingFallback() {
        fallback.arm("AA:BB:CC:DD:EE:FF", "{\"type\":\"pair_resume\"}")
        fallback.clear()

        assertNull(fallback.claim())
    }

    @Test
    fun armingWithoutAddressDisarms() {
        fallback.arm("AA:BB:CC:DD:EE:FF", "{\"type\":\"pair_request\"}")
        // Modo `BLUETOOTH` o `LAN`: la LAN no se intenta, así que no hay nada
        // que reintentar por BT.
        fallback.arm(null, "{\"type\":\"pair_request\"}")

        assertNull(fallback.claim())
    }
}
