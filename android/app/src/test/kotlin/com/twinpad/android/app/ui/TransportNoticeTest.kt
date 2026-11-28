package com.twinpad.android.app.ui

import com.twinpad.android.app.hid.InputTransport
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

    /**
     * TEST-0259 — CR-148 (SPEC-002 R26): «Métricas avanzadas» rotula el medio
     * real de los `input_report`. La sesión por el canal SPP de BT manda sobre
     * la ruta del gamepad (todo el wire va por BT) y, con sesión LAN, el HID
     * BT operativo se rotula BT aunque la preferencia sea otra; sin ninguna
     * ruta no hay rótulo.
     */
    @Test
    fun inputsLabelFollowsTheRealRouteNotThePreference() {
        assertEquals(
            TransportMode.BLUETOOTH,
            inputsTransportMode(btSession = true, gamepadRoute = InputTransport.LAN),
        )
        assertEquals(
            TransportMode.BLUETOOTH,
            inputsTransportMode(btSession = false, gamepadRoute = InputTransport.BT),
        )
        assertEquals(
            TransportMode.LAN,
            inputsTransportMode(btSession = false, gamepadRoute = InputTransport.LAN),
        )
        assertEquals(
            null,
            inputsTransportMode(btSession = false, gamepadRoute = InputTransport.NONE),
        )
    }

    @Test
    fun cemuWarnsThatItsInputsTravelOnTheSessionNotOnHid() {
        // CR-150: con Cemu y sesión LAN, el HID operativo no alimenta al Plugin:
        // el aviso dice que los inputs salen por la sesión y cómo usar BT.
        assertEquals(
            TransportNotice.BT_SESSION_NEEDED,
            transportNotice(
                TransportMode.BLUETOOTH,
                TransportAvailability(btReady = true, lanLinked = true, sessionReceiver = true),
            ),
        )
        // Con la sesión ya por SPP, Bluetooth está operativo y no hay aviso.
        assertEquals(
            TransportNotice.NONE,
            transportNotice(
                TransportMode.BLUETOOTH,
                TransportAvailability(lanLinked = true, btSession = true, sessionReceiver = true),
            ),
        )
        // Un receptor que usa el HID del sistema conserva BT sin aviso.
        assertEquals(
            TransportNotice.NONE,
            transportNotice(
                TransportMode.BLUETOOTH,
                TransportAvailability(btReady = true, lanLinked = true),
            ),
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
