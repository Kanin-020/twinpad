package com.twinpad.android.app.hid

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * TEST-0127 — CR-111 (revierte CR-098): el gamepad sale por el canal Bluetooth
 * HID cuando está operativo (por defecto); la LAN es respaldo (SPEC-004 §8.3).
 * TEST-0225 — CR-128: con receptor Cemu (sólo lee `input_report` de LAN) la
 * ruta LAN manda mientras la sesión esté Linked.
 * TEST-0227 — CR-130: con el mando virtual del Servidor activo la única ruta
 * es LAN con sesión; el HID local suspendido no se usa como respaldo.
 * TEST-0237 — CR-142: la preferencia del modal (Auto/Bluetooth/LAN) ordena
 * los dos canales operativos y nunca inventa una ruta (SPEC-002 R25).
 */
class HandoverPolicyTest {
    @Test
    fun btReadyRoutesToBluetoothFirst() {
        assertEquals(InputTransport.BT, HandoverPolicy.route(lanLinked = true, btReady = true))
        assertEquals(InputTransport.BT, HandoverPolicy.route(lanLinked = false, btReady = true))
    }

    @Test
    fun btDownWithLanRoutesToLanFallback() {
        assertEquals(InputTransport.LAN, HandoverPolicy.route(lanLinked = true, btReady = false))
    }

    @Test
    fun noRouteIsH0NoSend() {
        assertEquals(InputTransport.NONE, HandoverPolicy.route(lanLinked = false, btReady = false))
    }

    @Test
    fun cemuReceiverRoutesToLanWhileLinked() {
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(lanLinked = true, btReady = true, preferLan = true),
        )
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(lanLinked = true, btReady = false, preferLan = true),
        )
    }

    @Test
    fun virtualPadRoutesOnlyToLanWhileLinked() {
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                virtualPadActive = true,
            ),
        )
        assertEquals(
            InputTransport.NONE,
            HandoverPolicy.route(
                lanLinked = false,
                btReady = true,
                virtualPadActive = true,
            ),
        )
    }

    @Test
    fun transportPreferenceOrdersOperationalChannels() {
        // Bluetooth prefiere el canal HID si está listo y cae a LAN con sesión.
        assertEquals(
            InputTransport.BT,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                transportMode = TransportMode.BLUETOOTH,
            ),
        )
        // Cemu solo consume inputs por LAN: esa ruta prevalece incluso con
        // Bluetooth elegido, para no enviar el mando al HID que Cemu no lee.
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                preferLan = true,
                transportMode = TransportMode.BLUETOOTH,
            ),
        )
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = false,
                transportMode = TransportMode.BLUETOOTH,
            ),
        )
        // LAN prefiere la sesión y cae a BT sin ella.
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                transportMode = TransportMode.LAN,
            ),
        )
        assertEquals(
            InputTransport.BT,
            HandoverPolicy.route(
                lanLinked = false,
                btReady = true,
                transportMode = TransportMode.LAN,
            ),
        )
    }

    @Test
    fun transportPreferenceNeverInventsARoute() {
        assertEquals(
            InputTransport.NONE,
            HandoverPolicy.route(
                lanLinked = false,
                btReady = false,
                transportMode = TransportMode.BLUETOOTH,
            ),
        )
        assertEquals(
            InputTransport.NONE,
            HandoverPolicy.route(
                lanLinked = false,
                btReady = false,
                transportMode = TransportMode.LAN,
            ),
        )
        // El mando virtual del Servidor sigue teniendo prioridad (CR-130).
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                virtualPadActive = true,
                transportMode = TransportMode.BLUETOOTH,
            ),
        )
    }

    @Test
    fun autoKeepsTheCurrentPolicy() {
        assertEquals(
            InputTransport.LAN,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                preferLan = true,
                transportMode = TransportMode.AUTO,
            ),
        )
        assertEquals(
            InputTransport.BT,
            HandoverPolicy.route(
                lanLinked = true,
                btReady = true,
                transportMode = TransportMode.AUTO,
            ),
        )
    }

    @Test
    fun cemuReceiverFallsBackToBtWithoutLan() {
        assertEquals(
            InputTransport.BT,
            HandoverPolicy.route(lanLinked = false, btReady = true, preferLan = true),
        )
        assertEquals(
            InputTransport.NONE,
            HandoverPolicy.route(lanLinked = false, btReady = false, preferLan = true),
        )
    }
}
