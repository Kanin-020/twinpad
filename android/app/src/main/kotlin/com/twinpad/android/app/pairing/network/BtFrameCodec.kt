package com.twinpad.android.app.pairing.network

import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.nio.ByteBuffer

/**
 * Framing del canal de sesión Bluetooth: líneas NDJSON de control de SPEC-001
 * §4.2 y frames binarios de SPEC-012 §3 (`0x00 | tipo | longitud | payload`).
 * CR-146: ningún tipo binario transporta datos; un frame se consume y se
 * descarta para no romper el canal.
 */
internal object BtFrameCodec {
    /** Primer byte de una línea de control NDJSON. */
    const val CONTROL_FIRST: Int = 0x7b

    /** Primer byte de un frame binario. */
    const val FRAME_FIRST: Int = 0x00

    /** Fin de línea del wire de control. */
    const val LINE_END: Int = 0x0a

    /** Payload máximo aceptado de un frame (SPEC-012 BT-3). */
    const val MAX_FRAME_BYTES: Int = 1_048_576

    /** Tope de una línea de control, con su `\n` (SPEC-012 §4). */
    const val MAX_LINE_BYTES: Int = 65_536

    /** Cabecera del frame: tipo (1 byte) + longitud (4 bytes). */
    private const val FRAME_HEADER_BYTES = 5

    /** Offset del campo longitud dentro de la cabecera. */
    private const val LENGTH_OFFSET = 1

    /** Tamaño del campo longitud. */
    private const val LENGTH_BYTES = 4

    /** Capacidad inicial al leer una línea de control. */
    private const val LINE_INITIAL_BYTES = 256

    /** Bloque de descarte del payload de un frame binario. */
    private const val SKIP_BUFFER_BYTES = 16 * 1024

    /** Unidad que llega por el canal (SPEC-012 §4). */
    sealed interface Unit {
        /** Línea NDJSON de control, con su `\n`. */
        data class Control(val line: ByteArray) : Unit

        /** Frame que se descarta sin cerrar el canal (SPEC-012 R4). */
        data object Ignored : Unit
    }

    /**
     * Lee la siguiente unidad. `null` = canal cerrado o frame inválido
     * (BT-3): el puente cierra el enlace como en una caída.
     */
    fun read(stream: InputStream): Unit? {
        val first = stream.read()
        if (first < 0) return null
        return when (first) {
            CONTROL_FIRST ->
                // El primer byte ya está consumido: el resto dispone del tope
                // menos uno para que la línea completa quepa en §4.
                readLine(stream, MAX_LINE_BYTES - 1)?.let { rest ->
                    Unit.Control(byteArrayOf(CONTROL_FIRST.toByte()) + rest)
                }
            FRAME_FIRST -> readFrame(stream)
            else -> Unit.Ignored // byte fuera de todo frame: se descarta
        }
    }

    /** Consume un frame completo; `null` si está truncado o su longitud no vale. */
    private fun readFrame(stream: InputStream): Unit? {
        val header = ByteArray(FRAME_HEADER_BYTES)
        if (!readFully(stream, header)) return null
        val length = ByteBuffer.wrap(header, LENGTH_OFFSET, LENGTH_BYTES).int
        if (length !in 0..MAX_FRAME_BYTES) return null
        // CR-146: ningún tipo binario transporta datos, así que el payload se
        // descarta sobre la marcha en vez de reservarlo (hasta 1 MB por frame).
        return if (skipFully(stream, length)) Unit.Ignored else null
    }

    /** Lee hasta `\n` incluido; `null` si el canal cierra a media línea o si
     * supera el tope de SPEC-012 §4 (BT-3). */
    private fun readLine(
        stream: InputStream,
        maxBytes: Int,
    ): ByteArray? {
        val line = ByteArrayOutputStream(LINE_INITIAL_BYTES)
        var byte = stream.read()
        while (byte >= 0) {
            line.write(byte)
            if (byte == LINE_END) return line.toByteArray()
            if (line.size() >= maxBytes) return null
            byte = stream.read()
        }
        return null
    }

    /** Consume [bytes] del stream sin reservarlos; `false` si se corta. */
    private fun skipFully(
        stream: InputStream,
        bytes: Int,
    ): Boolean {
        val scratch = ByteArray(minOf(SKIP_BUFFER_BYTES, bytes))
        var remaining = bytes
        while (remaining > 0) {
            val read = stream.read(scratch, 0, minOf(scratch.size, remaining))
            if (read <= 0) return false
            remaining -= read
        }
        return true
    }

    private fun readFully(
        stream: InputStream,
        target: ByteArray,
    ): Boolean {
        var offset = 0
        while (offset < target.size) {
            val read = stream.read(target, offset, target.size - offset)
            if (read <= 0) return false
            offset += read
        }
        return true
    }
}
