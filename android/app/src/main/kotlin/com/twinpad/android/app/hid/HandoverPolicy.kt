package com.twinpad.android.app.hid

/**
 * Transporte del gamepad (CR-059/ADR-009): ruta LAN de la sesión (SPEC-001)
 * o canal Bluetooth HID nativo; NONE es H0 (los controles no envían, §6).
 */
enum class InputTransport {
    /** Sesión LAN Linked: los reportes viajan por la conexión del server. */
    LAN,

    /** Canal BT operativo y LAN caída (o handshake fallido): salida HID. */
    BT,

    /** H0: sin canal operativo, los controles no envían. */
    NONE,
}

/**
 * CR-142: preferencia de transporte del modal de configuraciones avanzadas
 * (SPEC-002 R25). AUTO deja la ruta en manos de la política vigente;
 * BLUETOOTH y LAN sólo cambian el orden de preferencia entre un canal
 * operativo y la sesión LAN, nunca activan una ruta inexistente.
 */
enum class TransportMode { AUTO, BLUETOOTH, LAN }

/**
 * Política de handover del gamepad (CR-059/ADR-009): la decisión de ruta
 * LAN ↔ BT vive aquí, en una función pura. La cronología (arranque del
 * canal BT, liberación con histéresis) la gobierna el conmutador de la app.
 */
object HandoverPolicy {
    /** Ruta del transporte del gamepad (CR-111): canal BT HID si está operativo
     * (por defecto); si no, LAN si la sesión está Linked; sin ninguna, H0.
     * CR-128: con un receptor que no consume el HID del sistema —el Plugin
     * Cemu lee los inputs por LAN— la ruta LAN manda mientras haya sesión y
     * el BT queda como respaldo sin LAN, incluso con preferencia Bluetooth.
     * CR-130: con el mando virtual del Servidor activo el perfil HID local
     * está suspendido: la única ruta es LAN con sesión; sin sesión, H0.
     * CR-142: la preferencia del drawer (SPEC-002 R25) ordena los dos canales
     * operativos excepto el receptor Cemu: su Plugin no consume HID, así que
     * CR-128 fuerza LAN mientras la sesión esté Linked. El mando virtual del
     * Servidor también mantiene prioridad. */
    fun route(
        lanLinked: Boolean,
        btReady: Boolean,
        preferLan: Boolean = false,
        virtualPadActive: Boolean = false,
        transportMode: TransportMode = TransportMode.AUTO,
    ): InputTransport =
        when {
            virtualPadActive && lanLinked -> InputTransport.LAN
            virtualPadActive -> InputTransport.NONE
            preferLan && lanLinked -> InputTransport.LAN
            else -> preferredRoute(lanLinked, btReady, preferLan, transportMode)
        }

    /** CR-142: ruta según la preferencia de transporte (SPEC-002 R25). */
    private fun preferredRoute(
        lanLinked: Boolean,
        btReady: Boolean,
        preferLan: Boolean,
        transportMode: TransportMode,
    ): InputTransport =
        when (transportMode) {
            TransportMode.LAN -> if (lanLinked) InputTransport.LAN else btOrNone(btReady)
            TransportMode.BLUETOOTH -> if (btReady) InputTransport.BT else lanOrNone(lanLinked)
            TransportMode.AUTO ->
                when {
                    preferLan && lanLinked -> InputTransport.LAN
                    btReady -> InputTransport.BT
                    lanLinked -> InputTransport.LAN
                    else -> InputTransport.NONE
                }
        }

    private fun btOrNone(btReady: Boolean) = if (btReady) InputTransport.BT else InputTransport.NONE

    private fun lanOrNone(lanLinked: Boolean) = if (lanLinked) InputTransport.LAN else InputTransport.NONE
}
