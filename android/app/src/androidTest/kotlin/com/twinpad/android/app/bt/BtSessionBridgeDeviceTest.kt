package com.twinpad.android.app.bt

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.twinpad.android.app.pairing.network.BtSessionBridge
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.net.Socket

/**
 * TEST-0243 — verifies SPEC-012 R3 (CR-144) en hardware: el teléfono abre el
 * canal SPP contra el Servidor Linux emparejado y el puente entrega la sesión
 * por loopback. No usa Wi-Fi: prueba el medio Bluetooth de extremo a extremo.
 *
 * Requiere `BLUETOOTH_CONNECT` concedido al paquete de la app en el dispositivo
 * (`adb shell pm grant com.twinpad.android.app android.permission.BLUETOOTH_CONNECT`).
 */
@RunWith(AndroidJUnit4::class)
class BtSessionBridgeDeviceTest {
    private val bridge by lazy {
        BtSessionBridge(InstrumentationRegistry.getInstrumentation().targetContext)
    }

    @After
    fun tearDown() {
        bridge.stop()
    }

    @Test
    fun spp_channel_reaches_the_server_over_bluetooth() {
        val port = bridge.start(SERVER_BT_ADDR)
        assertTrue("el canal SPP no se abrió contra $SERVER_BT_ADDR", port != null)
        val reply =
            runCatching {
                Socket(BtSessionBridge.LOOPBACK, port!!).use { socket ->
                    socket.soTimeout = REPLY_TIMEOUT_MS
                    socket.getOutputStream().write("{\"type\":\"pair_request\"}\n".toByteArray())
                    socket.getOutputStream().flush()
                    socket.getInputStream().bufferedReader().readLine()
                }
            }.getOrNull()
        // Cualquier respuesta del Servidor demuestra el trayecto completo
        // teléfono → RFCOMM → Servidor (una sesión sin handshake válido se
        // rechaza con su propio mensaje, no con silencio).
        assertTrue("sin respuesta por el canal BT (recibido: $reply)", reply != null)
    }

    private companion object {
        /** Adaptador del PC de banco (fedora, class MISC). */
        const val SERVER_BT_ADDR = "F8:89:D2:AE:DE:7A"
        const val REPLY_TIMEOUT_MS = 4_000
    }
}
