package com.twinpad.android.app.stream

/** CR-225: limita los pedidos de IDR del decodificador cuando entra en
 * espera de IDR (hueco §14 o desbordamiento del backlog). Así se recupera
 * el stream sin esperar solo a la IDR periódica ni abusar del canal de
 * control con cada AU descartada. */
internal class KeyframeRequestPolicy(
    private val minIntervalMs: Long = MIN_INTERVAL_MS,
) {
    private var lastRequestMs = -1L

    fun shouldRequest(nowMs: Long): Boolean {
        if (lastRequestMs >= 0 && nowMs - lastRequestMs < minIntervalMs) return false
        lastRequestMs = nowMs
        return true
    }

    companion object {
        internal const val MIN_INTERVAL_MS = 1_000L
    }
}
