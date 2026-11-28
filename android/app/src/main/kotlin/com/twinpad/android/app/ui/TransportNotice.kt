package com.twinpad.android.app.ui

import com.twinpad.android.app.hid.InputTransport
import com.twinpad.android.app.hid.TransportMode

/**
 * CR-142: canales operativos que el modal necesita para avisar cuando el
 * transporte elegido no tiene ruta (SPEC-002 R25). `btReady` es el canal BT
 * HID operativo; `lanLinked` la sesión en estado Linked, sea cual sea su medio.
 * CR-150: `btSession` marca que esa sesión viaja por el canal SPP de Bluetooth
 * y `sessionReceiver` que el Plugin seleccionado sólo consume el
 * `input_report` de la sesión (Cemu), nunca el HID del sistema.
 */
internal data class TransportAvailability(
    val btReady: Boolean = false,
    val lanLinked: Boolean = false,
    val btSession: Boolean = false,
    val sessionReceiver: Boolean = false,
) {
    val anyRoute: Boolean
        get() = btReady || lanLinked
}

/** CR-142: aviso del selector de transporte; `NONE` = no se muestra nada. */
internal enum class TransportNotice {
    NONE,
    BT_FALLBACK_LAN,
    LAN_FALLBACK_BT,
    NO_ROUTE,

    /** CR-150: Cemu con sesión LAN y Bluetooth elegido: los inputs salen por la
     * sesión (que es lo único que el Plugin consume), no por el HID. */
    BT_SESSION_NEEDED,
}

/**
 * CR-142: función pura del aviso. `AUTO` nunca avisa mientras haya alguna ruta;
 * `BLUETOOTH`/`LAN` avisan cuando el canal elegido no está operativo, y dicen
 * por dónde salen los controles mientras tanto (o que no hay ruta).
 */
internal fun transportNotice(
    mode: TransportMode,
    availability: TransportAvailability,
): TransportNotice =
    when (mode) {
        TransportMode.AUTO -> if (availability.anyRoute) TransportNotice.NONE else TransportNotice.NO_ROUTE
        TransportMode.BLUETOOTH ->
            when {
                availability.btSession -> TransportNotice.NONE
                availability.sessionReceiver && availability.lanLinked -> TransportNotice.BT_SESSION_NEEDED
                availability.btReady -> TransportNotice.NONE
                availability.lanLinked -> TransportNotice.BT_FALLBACK_LAN
                else -> TransportNotice.NO_ROUTE
            }
        TransportMode.LAN ->
            when {
                availability.lanLinked -> TransportNotice.NONE
                availability.btReady -> TransportNotice.LAN_FALLBACK_BT
                else -> TransportNotice.NO_ROUTE
            }
    }

/**
 * CR-148 (SPEC-002 R26): medio real por el que viajan los `input_report`, que
 * es lo que rotula «Métricas avanzadas». `btSession` = la sesión enlazada va
 * por el canal SPP de Bluetooth (CR-144), así que el wire entero va por BT;
 * `gamepadRoute` = ruta que decide `HandoverPolicy`, el camino del HID BT o de
 * la sesión. La preferencia del drawer no aparece aquí: si el canal elegido no
 * está operativo, manda la ruta vigente. `null` = H0, no salen inputs.
 */
internal fun inputsTransportMode(
    btSession: Boolean,
    gamepadRoute: InputTransport,
): TransportMode? =
    when {
        btSession -> TransportMode.BLUETOOTH
        gamepadRoute == InputTransport.BT -> TransportMode.BLUETOOTH
        gamepadRoute == InputTransport.LAN -> TransportMode.LAN
        else -> null
    }
