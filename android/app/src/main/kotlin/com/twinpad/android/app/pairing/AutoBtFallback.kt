package com.twinpad.android.app.pairing

/**
 * Fallback de `AUTO` (SPEC-012 R9): si el intento LAN no responde (E1), la app
 * reintenta **una sola vez** por BT con el Handshake ya calculado.
 *
 * El estado vale solo para el intento en curso: al completarse el Handshake
 * (U4) se desarma. Si sobreviviera, una caída de una sesión ya establecida
 * abriría un canal SPP con un Handshake consumido —el servidor responde E3— en
 * vez de seguir el camino de HB5 (R5) que el usuario espera.
 */
internal class AutoBtFallback {
    private var btAddr: String? = null
    private var handshakeLine: String? = null

    /** Arma el fallback; `btAddr` nulo lo desarma (modo `BLUETOOTH` o `LAN`). */
    @Synchronized
    fun arm(
        btAddr: String?,
        handshakeLine: String?,
    ) {
        this.btAddr = btAddr
        this.handshakeLine = if (btAddr == null) null else handshakeLine
    }

    /** Desarma el fallback: Handshake completado o sesión cerrada. */
    @Synchronized
    fun clear() {
        btAddr = null
        handshakeLine = null
    }

    /** Retira y devuelve el fallback vigente; dos caídas seguidas no abren dos SPP. */
    @Synchronized
    fun claim(): Request? {
        val addr = btAddr ?: return null
        val line = handshakeLine
        clear()
        return Request(addr, line)
    }

    /** Handshake a repetir por BT cuando la LAN del intento no responde. */
    data class Request(
        val btAddr: String,
        val handshakeLine: String?,
    )
}
