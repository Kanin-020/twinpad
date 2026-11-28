package com.twinpad.android.app.bt

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.twinpad.android.app.core.Effect
import com.twinpad.android.app.core.PairingEvent
import com.twinpad.android.app.core.PairingStateMachine
import com.twinpad.android.app.core.PairingUiState
import com.twinpad.android.app.pairing.network.BtSessionBridge
import com.twinpad.android.app.pairing.network.TcpPairingClient
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * TEST-0244 — verifies SPEC-012 R3/R5/R6 (CR-144) con el Servidor real: el
 * Handshake completo de SPEC-001 (pair_request → challenge → proof → ack) viaja
 * por el canal SPP, sin Wi-Fi. El QR se pasa como argumento de instrumentación
 * (`-e qr "twinpad://v1#..."`), el mismo que muestra la página local.
 */
@RunWith(AndroidJUnit4::class)
class BtPairingDeviceTest {
    private val bridge by lazy {
        BtSessionBridge(InstrumentationRegistry.getInstrumentation().targetContext)
    }
    private val network = TcpPairingClient()

    @After
    fun tearDown() {
        network.shutdown()
        bridge.stop()
    }

    @Test
    fun full_handshake_completes_over_bluetooth() {
        val qr = InstrumentationRegistry.getArguments().getString("qr")
        assertTrue("falta el argumento -e qr", qr != null && qr.startsWith("twinpad://v1#"))
        val machine = PairingStateMachine()
        val effects = machine.onEvent(PairingEvent.QrScanned(qr!!))
        val connect = effects.filterIsInstance<Effect.Connect>().single()
        assertTrue("el QR debe publicar el canal BT (b)", connect.btAddr != null)
        val port = bridge.start(connect.btAddr!!)
        assertTrue("el canal SPP no se abrió", port != null)
        effects.filterIsInstance<Effect.SendLine>().forEach { network.send(it.line) }
        network.connect(BtSessionBridge.LOOPBACK, port!!)

        runBlocking {
            var lines = 0
            while (lines < MAX_LINES && machine.state !is PairingUiState.Linked &&
                machine.state !is PairingUiState.Failure
            ) {
                val line = network.lines.first()
                machine
                    .onEvent(PairingEvent.WireMessage(line))
                    .filterIsInstance<Effect.SendLine>()
                    .forEach { network.send(it.line) }
                lines++
            }
        }
        assertTrue(
            "pairing por BT sin llegar a Vinculado: ${machine.state}",
            machine.state is PairingUiState.Linked,
        )
    }

    private companion object {
        const val MAX_LINES = 8
    }
}
