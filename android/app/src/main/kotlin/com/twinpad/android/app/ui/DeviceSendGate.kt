package com.twinpad.android.app.ui

import android.content.Context
import android.content.pm.PackageManager

/**
 * CR-165: dispositivos de envío con interruptor en el drawer. Cada uno puede
 * faltar físicamente en el teléfono y la app debe avisarlo en vez de dejar el
 * interruptor encendido prometiendo una captura que nunca llega (SPEC-002 R31).
 */
internal enum class DeviceSend {
    NFC,
    MICROPHONE,
    CAMERA,
}

/** CR-165: qué hacer cuando el usuario enciende un interruptor de envío. */
internal enum class DeviceSendDecision {
    /** El ajuste puede quedar encendido. */
    ENABLE,

    /** El hardware no existe: avisar y devolver el interruptor a apagado. */
    WARN,
}

/** CR-165: regla pura del interruptor; solo apagar cuenta como aviso. */
internal object DeviceSendGate {
    fun decide(
        requested: Boolean,
        available: Boolean,
    ): DeviceSendDecision = if (requested && !available) DeviceSendDecision.WARN else DeviceSendDecision.ENABLE
}

/** CR-165: capacidades del teléfono que consulta el drawer. */
internal interface DeviceHardware {
    fun available(device: DeviceSend): Boolean
}

/**
 * CR-165: consulta las capacidades declaradas por el sistema, sin permisos ni
 * dependencias nuevas. Un teléfono sin el hardware devuelve `false` y el
 * drawer avisa; con el hardware presente el interruptor se comporta como
 * siempre (SPEC-002 R30).
 */
internal class AndroidDeviceHardware(
    private val context: Context,
) : DeviceHardware {
    override fun available(device: DeviceSend): Boolean {
        val feature =
            when (device) {
                DeviceSend.NFC -> PackageManager.FEATURE_NFC
                DeviceSend.MICROPHONE -> PackageManager.FEATURE_MICROPHONE
                DeviceSend.CAMERA -> PackageManager.FEATURE_CAMERA_ANY
            }
        return context.packageManager.hasSystemFeature(feature)
    }
}
