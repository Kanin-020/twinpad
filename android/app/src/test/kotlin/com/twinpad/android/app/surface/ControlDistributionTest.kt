package com.twinpad.android.app.surface

// TEST-0301 — CR-196: distribuciones de fábrica del mando táctil
// (SPEC-008 §11 R5): Twinpad, XBOX, PlayStation y Nintendo como vistas del
// perfil resuelto, sin tocar el JSON persistido.
import org.junit.Assert.assertEquals
import org.junit.Test

class ControlDistributionTest {
    private val baseline = ControlProfileCodec.defaultProfile()

    private fun control(
        hid: String,
        profile: ControlProfile = baseline,
    ): TouchControl = profile.controls.first { it.hid == hid }

    private fun assertPosition(
        expectedX: Float,
        expectedY: Float,
        actual: TouchControl,
    ) {
        assertEquals(expectedX, actual.x, EPS)
        assertEquals(expectedY, actual.y, EPS)
    }

    @Test
    fun `twinpad deja el perfil tal como esta guardado`() {
        assertEquals(baseline, applyDistribution(baseline, ControlDistribution.TWINPAD))
    }

    @Test
    fun `xbox sube el stick izquierdo y baja la cruceta`() {
        val xbox = applyDistribution(baseline, ControlDistribution.XBOX)
        // La cruceta toma el centro del stick y al revés; cada uno conserva
        // su tamaño, el lado entero sube un poco y el stick derecho no se
        // mueve.
        assertPosition(0.06f, 0.375f, control("stick_l", xbox))
        assertPosition(0.05f, 0.645f, control("dpad", xbox))
        assertEquals(control("dpad", baseline).w, control("dpad", xbox).w, EPS)
        assertEquals(control("stick_l", baseline).h, control("stick_l", xbox).h, EPS)
        assertEquals(0.69f, control("stick_r", xbox).y, EPS)
        // Los botones de cara no cambian de posición.
        assertPosition(0.82f, 0.49f, control("button_a", xbox))
    }

    @Test
    fun `playstation pone las etiquetas sin mover los controles`() {
        val play = applyDistribution(baseline, ControlDistribution.PLAYSTATION)
        assertEquals("△", control("button_y", play).label)
        assertEquals("□", control("button_x", play).label)
        assertEquals("○", control("button_b", play).label)
        assertEquals("✕", control("button_a", play).label)
        // Mismas posiciones y sticks simétricos que Twinpad.
        baseline.controls.forEach { base ->
            val moved = play.controls.first { it.id == base.id }
            assertEquals(base.x, moved.x, EPS)
            assertEquals(base.y, moved.y, EPS)
            assertEquals(base.hid, moved.hid)
        }
        assertEquals(control("stick_l", play).y, control("stick_r", play).y, EPS)
        // Solo cambian las etiquetas: los HID siguen con su control.
        assertEquals("button_a", control("button_a", play).hid)
    }

    @Test
    fun `nintendo es xbox con la cara de nintendo`() {
        val nintendo = applyDistribution(baseline, ControlDistribution.NINTENDO)
        val xbox = applyDistribution(baseline, ControlDistribution.XBOX)
        // El lado izquierdo es el de XBOX, control por control.
        assertEquals(control("stick_l", xbox), control("stick_l", nintendo))
        assertEquals(control("dpad", xbox), control("dpad", nintendo))
        assertEquals(0.06f, control("stick_l", nintendo).x, EPS)
        assertEquals(0.375f, control("stick_l", nintendo).y, EPS)
        assertEquals(0.05f, control("dpad", nintendo).x, EPS)
        assertEquals(0.645f, control("dpad", nintendo).y, EPS)
        // Y la cara de Nintendo: A derecha, B abajo, X arriba, Y izquierda.
        assertPosition(0.90f, 0.39f, control("button_a", nintendo))
        assertPosition(0.82f, 0.49f, control("button_b", nintendo))
        assertPosition(0.84f, 0.29f, control("button_x", nintendo))
        assertPosition(0.74f, 0.39f, control("button_y", nintendo))
        // El stick derecho sí queda simétrico, como en Twinpad.
        assertEquals(0.69f, control("stick_r", nintendo).y, EPS)
    }

    private companion object {
        const val EPS = 1e-4f
    }
}
