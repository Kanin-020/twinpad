package com.twinpad.android.app.pairing.network

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer

/**
 * TEST-0254 — verifies SPEC-012 R4/R7 (CR-146): el framing entrega líneas de
 * control y consume/descarta los frames binarios sin romper el canal; una
 * longitud imposible o un frame truncado sí cierran el enlace (BT-3).
 *
 * TEST-0260 — verifies SPEC-012 §4 (CR-149): una línea de control por encima
 * de 65 536 bytes cierra el canal en vez de crecer sin tope, y el límite exacto
 * se acepta.
 */
class BtFrameCodecTest {
    @Test
    fun controlLinesAndBinaryFramesAreSplitInOrder() {
        val stream =
            ByteArrayOutputStream().apply {
                write("{\"type\":\"input_report\"}\n".toByteArray())
                write(binaryFrame(0x01, byteArrayOf(9, 8, 7)))
                write(binaryFrame(0x7f, byteArrayOf(0xaa.toByte())))
                write("{\"type\":\"game_select\"}\n".toByteArray())
            }.toByteArray()
        val input = ByteArrayInputStream(stream)

        assertArrayEquals(
            "{\"type\":\"input_report\"}\n".toByteArray(),
            (BtFrameCodec.read(input) as BtFrameCodec.Unit.Control).line,
        )
        // Ningún tipo binario transporta datos: se consume y se descarta.
        assertEquals(BtFrameCodec.Unit.Ignored, BtFrameCodec.read(input))
        assertEquals(BtFrameCodec.Unit.Ignored, BtFrameCodec.read(input))
        assertArrayEquals(
            "{\"type\":\"game_select\"}\n".toByteArray(),
            (BtFrameCodec.read(input) as BtFrameCodec.Unit.Control).line,
        )
        assertNull(BtFrameCodec.read(input))
    }

    @Test
    fun oversizedFrameClosesTheChannel() {
        val header =
            ByteBuffer.allocate(6).put(0x00).put(0x01.toByte())
                .putInt(BtFrameCodec.MAX_FRAME_BYTES + 1).array()
        assertNull(BtFrameCodec.read(ByteArrayInputStream(header)))
    }

    @Test
    fun truncatedFrameClosesTheChannel() {
        val header = ByteBuffer.allocate(6).put(0x00).put(0x01.toByte()).putInt(10).array()
        assertNull(BtFrameCodec.read(ByteArrayInputStream(header + byteArrayOf(1, 2))))
    }

    @Test
    fun controlLineAtTheSpecLimitIsAccepted() {
        // 0x7b + cuerpo + '\n' = 65 536 bytes justos (SPEC-012 §4).
        val body = ByteArray(BtFrameCodec.MAX_LINE_BYTES - 2) { 'a'.code.toByte() }
        val stream = byteArrayOf(0x7b) + body + byteArrayOf(0x0a)

        val unit = BtFrameCodec.read(ByteArrayInputStream(stream)) as BtFrameCodec.Unit.Control
        assertEquals(BtFrameCodec.MAX_LINE_BYTES, unit.line.size)
    }

    @Test
    fun controlLineOverTheSpecLimitClosesTheChannel() {
        // Sin '\n': al llegar al tope el canal se cierra en vez de seguir
        // acumulando bytes sin límite.
        val body = ByteArray(BtFrameCodec.MAX_LINE_BYTES - 1) { 'a'.code.toByte() }
        val stream = byteArrayOf(0x7b) + body
        assertNull(BtFrameCodec.read(ByteArrayInputStream(stream)))

        // Con '\n' justo después del tope tampoco cabe.
        assertNull(BtFrameCodec.read(ByteArrayInputStream(stream + byteArrayOf(0x0a))))
    }

    /** Frame binario bien formado: `0x00 | tipo | longitud | payload`. */
    private fun binaryFrame(
        type: Int,
        payload: ByteArray,
    ): ByteArray =
        ByteBuffer.allocate(6 + payload.size)
            .put(0x00)
            .put(type.toByte())
            .putInt(payload.size)
            .put(payload)
            .array()
}
