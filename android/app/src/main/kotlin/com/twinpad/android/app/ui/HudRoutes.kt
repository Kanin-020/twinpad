package com.twinpad.android.app.ui

import com.twinpad.android.app.audio.AudioState
import com.twinpad.android.app.hid.TransportMode
import com.twinpad.android.app.pairing.PairingViewModel
import com.twinpad.android.app.wire.StreamRoutes
import com.twinpad.android.app.wire.VideoStageStatsCodec

/** CR-146 (SPEC-002 R26): transporte de cada flujo para «Métricas avanzadas».
 * El vídeo solo existe por LAN; el audio, con el stream de audio activo; los
 * inputs, por la ruta real de los `input_report` (CR-148), no por la
 * preferencia de transporte elegida en el drawer.
 *
 * Vive junto al resto de la capa de HUD ([SessionHudRenderer],
 * [VideoStageStatsCodec]) y no en `PairingActivity`, que solo compone. */
internal fun hudRoutes(viewModel: PairingViewModel): StreamRoutes =
    StreamRoutes(
        video = viewModel.mediaTransport.value?.let { if (it) "LAN·UDP" else "LAN·TCP" },
        audio = if (viewModel.audioState.value != AudioState.INACTIVE) "LAN" else null,
        inputs =
            when (viewModel.inputsTransport()) {
                TransportMode.BLUETOOTH -> "BT"
                TransportMode.LAN -> "LAN"
                else -> null
            },
    )
