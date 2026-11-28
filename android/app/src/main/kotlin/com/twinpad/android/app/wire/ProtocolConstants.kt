package com.twinpad.android.app.wire

/** Constantes del protocolo de sesión (SPEC-001 §4.2; ENG §5 P12). */
object ProtocolConstants {
    /** Bytes de nonces y proofs (base64url: 43 chars). */
    const val NONCE_BYTES: Int = 32

    /** Bytes del session_id (base64url: 22 chars). */
    const val SESSION_ID_BYTES: Int = 16

    /** Bytes del token del QR (SPEC-001 §4.1). */
    const val TOKEN_BYTES: Int = 32

    /** CR-055 (SPEC-001 §4.3 HB5): silencio máximo de la sesión (en ms) antes
     * de declarar la conexión terminada; el Servidor hace `ping` cada 5 s. */
    const val SESSION_HEARTBEAT_DEADLINE_MS: Int = 15_000

    /** Timeout de apertura del canal (TCP, SPP o media) y de la primera
     * respuesta del Handshake: 5 s (SPEC-002 §9 E1; SPEC-012 R3/BT-2). */
    const val CONNECT_TIMEOUT_MS: Int = 5_000

    // Límites del stream de video (SPEC-003 §4).
    const val MIN_DIM: Int = 16
    const val MAX_WIDTH: Int = 3840
    const val MAX_HEIGHT: Int = 2160

    // CR-029: `stream_start.fps` es metadata informativa (u8); 0 = unlimited.
    const val MIN_FPS: Int = 0
    const val MAX_FPS: Int = 255
    const val RGB_BYTES_PER_PIXEL: Int = 3
    const val GRAY_BYTES_PER_PIXEL: Int = 1

    /** Máscara de byte para convertir byte sin signo a valor RGB. */
    const val BYTE_MASK: Int = 0xFF

    /** Periodo del chequeo de frescura del stream (ms). */
    const val STREAM_TICK_MS: Long = 500L

    // Signature HID (SPEC-004 §2/§4; transporte inicial ADR-007).
    const val STICK_MIN: Int = -127
    const val STICK_MAX: Int = 127
    const val TRIGGER_MAX: Int = 255
    const val DPAD_NEUTRAL: Int = 8
    const val BUTTON_COUNT: Int = 12

    /** Direcciones del D-pad (SPEC-004 §4: 0–7 en sentido horario desde el norte). */
    const val DPAD_UP: Int = 0
    const val DPAD_RIGHT: Int = 2
    const val DPAD_DOWN: Int = 4
    const val DPAD_LEFT: Int = 6

    /** Máscaras de los 12 botones de SPEC-004 §4, orden de bits canónico. */
    const val BUTTON_BIT_A: Int = 1 shl 0
    const val BUTTON_BIT_B: Int = 1 shl 1
    const val BUTTON_BIT_X: Int = 1 shl 2
    const val BUTTON_BIT_Y: Int = 1 shl 3
    const val BUTTON_BIT_L1: Int = 1 shl 4
    const val BUTTON_BIT_R1: Int = 1 shl 5
    const val BUTTON_BIT_L3: Int = 1 shl 6
    const val BUTTON_BIT_R3: Int = 1 shl 7
    const val BUTTON_BIT_START: Int = 1 shl 8
    const val BUTTON_BIT_SELECT: Int = 1 shl 9
    const val BUTTON_BIT_EXTRA_1: Int = 1 shl 10
    const val BUTTON_BIT_EXTRA_2: Int = 1 shl 11

    /** Ejes yaw/pitch/roll del giroscopio absoluto (SPEC-004 §4). */
    const val GYRO_AXES: Int = 3

    /** Máximo de las coordenadas táctiles DRC normalizadas. */
    const val TOUCH_MAX: Int = 65_535

    /** Frecuencia de lectura de sensores enviada en input_report. */
    const val SENSOR_REPORT_INTERVAL_US: Int = 20_000

    // Detección de juegos (SPEC-006 §4; transporte ADR-008).
    const val GAME_ID_MAX: Int = 64
    const val GAME_NAME_MAX: Int = 128

    // Stream de audio (SPEC-005 §4): límite de un audio_chunk decodificado.
    const val AUDIO_CHUNK_MAX_BYTES: Int = 16 * 1024

    /** Parámetros v1 del audio demo del server (OQ §17: PCM s16le). */
    const val AUDIO_DEMO_RATE: Int = 44_100
}
