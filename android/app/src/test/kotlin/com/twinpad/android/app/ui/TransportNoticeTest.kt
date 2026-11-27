package com.twinpad.android.app.ui

import com.twinpad.android.app.hid.TransportMode
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * TEST-0238 — CR-142 (SPEC-002 R25): el modal avisa cuando el transporte
 * elegido no tiene canal operativo. Auto nunca avisa mientras haya ruta;
 * Bluetooth/LAN avisan indicando por dónde salen los controles mientras
 * tanto, o que no hay ruta.
 */
class TransportNoticeTest {
    @Test
    fun autoOnlyWarnsWhenNoRouteIsOperational() {
        assertEquals(
            TransportNotice.NONE,
            transportNotice(
                TransportMode.AUTO,
                TransportAvailability(btReady = true, lanLinked = true),
            ),
        )
        assertEquals(
            TransportNotice.NONE,
            transportNotice(TransportMode.AUTO, TransportAvailability(lanLinked = true)),
        )
        assertEquals(
            TransportNotice.NO_ROUTE,
            transportNotice(TransportMode.AUTO, TransportAvailability()),
        )
    }

    @Test
    fun bluetoothWarnsAndNamesTheLanFallback() {
        assertEquals(
            TransportNotice.NONE,
            transportNotice(
                TransportMode.BLUETOOTH,
                TransportAvailability(btReady = true),
            ),
        )
        assertEquals(
            TransportNotice.BT_FALLBACK_LAN,
            transportNotice(
                TransportMode.BLUETOOTH,
                TransportAvailability(btReady = false, lanLinked = true),
            ),
        )
        assertEquals(
            TransportNotice.NO_ROUTE,
            transportNotice(TransportMode.BLUETOOTH, TransportAvailability()),
        )
    }

    @Test
    fun lanWarnsAndNamesTheBluetoothFallback() {
        assertEquals(
            TransportNotice.NONE,
            transportNotice(TransportMode.LAN, TransportAvailability(lanLinked = true)),
        )
        assertEquals(
            TransportNotice.LAN_FALLBACK_BT,
            transportNotice(
                TransportMode.LAN,
                TransportAvailability(btReady = true, lanLinked = false),
            ),
        )
        assertEquals(
            TransportNotice.NO_ROUTE,
            transportNotice(TransportMode.LAN, TransportAvailability()),
        )
    }
}
