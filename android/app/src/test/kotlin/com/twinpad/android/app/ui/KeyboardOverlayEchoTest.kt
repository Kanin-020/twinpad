package com.twinpad.android.app.ui

import android.os.Looper
import android.text.SpannableString
import android.view.View
import android.widget.EditText
import androidx.appcompat.app.AppCompatActivity
import com.twinpad.android.app.R
import com.twinpad.android.app.wire.KeyboardRequestMessage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * TEST-0325 — el eco de `keyboard_request` tras aplicar un update no debe
 * reasignar filtros ni reiniciar el IME; al abrir, el foco se pide antes del
 * IME para que Android asiente la conexión de entrada.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class KeyboardOverlayEchoTest {
    private lateinit var activity: AppCompatActivity
    private lateinit var controller: KeyboardOverlayController
    private val lines = mutableListOf<String>()

    private val overlay: View get() = activity.findViewById(R.id.keyboard_overlay)
    private val input: EditText get() = activity.findViewById(R.id.keyboard_input)

    @Before
    fun setUp() {
        activity = Robolectric.buildActivity(AppCompatActivity::class.java).setup().get()
        activity.setTheme(R.style.Theme_Twinpad)
        activity.setContentView(R.layout.fragment_session)
        controller = KeyboardOverlayController(activity) { lines += it }
    }

    @Test
    fun `abrir overlay enfoca el campo y aplica texto y techo`() {
        val demand = KeyboardRequestMessage(on = true, text = "hola", maxLength = 32)

        controller.apply(demand, gameSelected = true)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(View.VISIBLE, overlay.visibility)
        assertTrue("El campo debe recibir el foco al abrir el overlay", input.hasFocus())
        assertEquals("hola", input.text.toString())
        assertEquals(32, input.filters.single().filter("x".repeat(40), 0, 40, SpannableString(""), 0, 0).length)
    }

    @Test
    fun `eco con el mismo texto y techo no reasigna filtros ni pierde foco`() {
        val demand = KeyboardRequestMessage(on = true, text = "hola", maxLength = 32)
        controller.apply(demand, gameSelected = true)
        shadowOf(Looper.getMainLooper()).idle()
        val filtersBefore = input.filters

        controller.apply(demand, gameSelected = true)
        shadowOf(Looper.getMainLooper()).idle()

        assertSame("El eco no debe reasignar los filtros del campo", filtersBefore, input.filters)
        assertTrue("El eco no debe quitar el foco al campo", input.hasFocus())
        assertEquals("hola", input.text.toString())
    }
}
