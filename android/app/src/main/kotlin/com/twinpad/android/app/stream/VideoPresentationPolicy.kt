package com.twinpad.android.app.stream

/**
 * CR-188 (SPEC-003 §11 R3): cuándo se presenta un buffer decodificado.
 *
 * El objetivo es que dos buffers que salen del codec en el mismo instante no
 * caigan en el mismo vsync (lo que CR-048 evitaba), sin que la presentación se
 * quede por delante del reloj. Antes se aplazaba siempre que el buffer saliera
 * antes del hueco siguiente: si los frames llegaban en grupo, el ancla se
 * adelantaba un hueco por frame y la imagen se quedaba atrás para toda la
 * sesión (latencia visible en el teléfono con la imagen del PC al día).
 *
 * Regla: como mucho un hueco por delante. Con el ancla en el futuro (un buffer
 * ya aplazado), el siguiente se presenta ya y el ancla vuelve al reloj actual;
 * el retraso nunca se acumula.
 */
internal object VideoPresentationPolicy {
    /** Instante de presentación para un buffer que el codec entrega ahora
     * (`nowNs`), con `lastPresentNs` del último presentado (0 = ninguno) y
     * `slotNs` = hueco medido entre llegadas de AU. */
    fun targetPresentationNs(
        nowNs: Long,
        lastPresentNs: Long,
        slotNs: Long,
    ): Long {
        if (lastPresentNs == 0L || slotNs <= 0L) return nowNs
        // Ancla por delante del reloj: resincronizar en vez de encadenar.
        if (nowNs < lastPresentNs) return nowNs
        val nextSlotNs = lastPresentNs + slotNs
        return if (nowNs < nextSlotNs) nextSlotNs else nowNs
    }
}
