package com.twinpad.android.app.bt

import android.app.Application
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.twinpad.android.app.core.PairingEvent
import com.twinpad.android.app.core.PairingUiState
import com.twinpad.android.app.hid.TransportMode
import com.twinpad.android.app.pairing.PairingCollaborators
import com.twinpad.android.app.pairing.PairingViewModel
import com.twinpad.android.app.ui.PairingLinkStore
import com.twinpad.android.app.ui.SavedLink
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * TEST-0246 — verifies SPEC-012 R9 (CR-144 §2.1) con el Servidor real: con el
 * selector en `AUTO`, un QR con `b` y la LAN inalcanzable (el `s` del QR se
 * sustituye por una dirección TEST-NET), la app reintenta por el canal SPP y
 * completa el Handshake. El QR vigente se pasa con `-e qr "twinpad://v1#..."`.
 */
@RunWith(AndroidJUnit4::class)
class AutoFallbackDeviceTest {
    @Test
    fun auto_falls_back_to_bluetooth_when_lan_is_unreachable() {
        val app =
            InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as Application
        // La página del QR (8430) solo escucha en loopback del PC, así que el
        // payload llega como argumento; el token es de un solo uso.
        val qr = InstrumentationRegistry.getArguments().getString("qr")
        assertTrue("falta el argumento -e qr", qr != null && qr.startsWith("twinpad://v1#"))
        // La LAN existe en el QR pero no responde: el fallo es E1, no un QR malo.
        // Puerto cerrado en el propio teléfono: rechazo inmediato, sin esperar
        // 5 s de timeout (el token del QR caduca si la página se recarga).
        val unreachable =
            qr!!
                .replace(Regex("s=[^&]+"), "s=$UNREACHABLE_HOST")
                .replace(Regex("p=[^&]+"), "p=$CLOSED_PORT")
        assertTrue("el QR debe publicar el canal BT (b)", unreachable.contains("&b="))

        // Sin vinculaciones guardadas: la reanudación de `init` dejaría la
        // máquina en U6 y el QR del test quedaría como enlace pendiente.
        val emptyStore: (Application) -> PairingLinkStore = {
            object : PairingLinkStore(it) {
                private val links = mutableListOf<SavedLink>()

                override fun loadAll() = links.toList()

                override fun save(link: SavedLink) {
                    links.removeAll { existing -> existing.sessionId == link.sessionId }
                    links.add(link)
                }

                override fun remove(sessionId: String) {
                    links.removeAll { existing -> existing.sessionId == sessionId }
                }
            }
        }
        val viewModel = PairingViewModel(app, PairingCollaborators(linkStore = emptyStore))
        try {
            // El ViewModel publica estado desde Main: los eventos entran ahí.
            InstrumentationRegistry.getInstrumentation().runOnMainSync {
                viewModel.setTransportMode(TransportMode.AUTO)
                viewModel.onEvent(PairingEvent.QrScanned(unreachable))
            }
            runBlocking {
                withTimeout(TIMEOUT_MS) {
                    while (viewModel.uiState.value !is PairingUiState.Linked &&
                        viewModel.uiState.value !is PairingUiState.Failure
                    ) {
                        delay(POLL_MS)
                    }
                }
            }
            val state = viewModel.uiState.value
            assertTrue("AUTO no llegó a Vinculado por BT: $state", state is PairingUiState.Linked)
        } finally {
            viewModel.onDisconnectRequested()
        }
    }

    private companion object {
        /** Loopback del teléfono: nada escucha ahí, la LAN falla al instante. */
        const val UNREACHABLE_HOST = "127.0.0.1"

        /** Puerto válido para QrParser (≥1024) y cerrado en el teléfono. */
        const val CLOSED_PORT = "1025"
        const val TIMEOUT_MS = 60_000L
        const val POLL_MS = 50L
    }
}
