package com.twinpad.android.app.pairing

import com.twinpad.android.app.core.PairingEvent
import com.twinpad.android.app.core.PairingStateMachine
import com.twinpad.android.app.core.PairingUiState
import com.twinpad.android.app.pairing.network.TcpPairingClient
import com.twinpad.android.app.ui.PairingLinkStore
import com.twinpad.android.app.ui.SavedLink

/**
 * CR-094: vinculaciones guardadas (cifradas) para reconectar al abrir la app.
 * Extraído de [PairingViewModel] para mantener su tamaño; el comportamiento no cambia.
 */
internal class SavedLinksController(
    private val machine: PairingStateMachine,
    private val network: TcpPairingClient,
    private val linkStore: PairingLinkStore,
    private val currentState: () -> PairingUiState,
    private val feed: (PairingEvent) -> Unit,
    /** CR-102: envía `pair_revoke` por un socket nuevo (resuelve el host
     * como la conexión normal, SPEC-009), sin esperar el `pair_ack`. */
    private val revokeLink: (SavedLink) -> Unit,
) {
    /** CR-094: al abrir la app, si hay una vinculación guardada, entra en U6 y
     * reanuda con `pair_resume` (el temporizador de reconexión la completa).
     * Reanuda la última guardada (la de `save` más reciente). */
    fun resumeLast() {
        val saved = linkStore.loadAll().lastOrNull() ?: return
        resumeLink(saved)
    }

    /** Vinculaciones guardadas, para la columna de dispositivos. */
    fun all(): List<SavedLink> = linkStore.loadAll()

    /** Conecta a un dispositivo guardado (fila activa): reanuda con `pair_resume`. */
    fun connect(sessionId: String) {
        val saved = linkStore.loadAll().firstOrNull { it.sessionId == sessionId } ?: return
        resumeLink(saved)
    }

    /** Olvida un dispositivo guardado (CR-209): revoca la ligadura en el
     * servidor (CR-102, SPEC-001 §8.3), cierra su sesión si sigue activa y
     * borra la vinculación local; el `pair_ack` no se espera. */
    fun forget(sessionId: String) {
        val active = (currentState() as? PairingUiState.Linked)?.sessionId
        val saved = linkStore.loadAll().firstOrNull { it.sessionId == sessionId }
        if (saved != null) revokeLink(saved)
        if (active == sessionId) {
            // CR-102: primero la máquina sale de U4 y después se cierra el
            // socket. Al revés, el EOF del cierre se procesa como caída y
            // programa un `pair_resume` espurio que el usuario no pidió.
            feed(PairingEvent.Cancelled)
            network.disconnect()
        }
        linkStore.remove(sessionId)
    }

    /** CR-094: guarda la vinculación cifrada para reconectar al abrir la app.
     * La clave sale de la máquina (`sessionKeyOrNull`, vigente tras pair_ack). */
    fun remember(linked: PairingUiState.Linked) {
        val key = machine.sessionKeyOrNull() ?: return
        // SPEC-009 §6: se guarda el host del QR (p. ej. `twinpad.local.`), no la
        // IP ya resuelta, para que cada reanudación lo re-resuelva (DHCP).
        val host = machine.lastConnectHost() ?: network.remoteHost() ?: return
        // CR-168: nombre real del PC anunciado en el `pair_ack`; si el servidor
        // no lo envía se conserva el que ya tuviera la vinculación.
        val previousName = linkStore.loadAll().firstOrNull { it.sessionId == linked.sessionId }?.name
        linkStore.save(
            SavedLink(
                sessionId = linked.sessionId,
                sessionKey = key,
                addr = host,
                port = machine.lastConnectPort(),
                name = machine.lastDeviceNameOrNull() ?: previousName.orEmpty(),
                btAddr = machine.lastBtAddrOrNull(),
            ),
        )
    }

    private fun resumeLink(saved: SavedLink) {
        if (machine.resumeFromLink(saved.sessionId, saved.sessionKey, saved.addr, saved.port, saved.btAddr)) {
            feed(PairingEvent.ResumeTick(0L))
        }
    }
}
