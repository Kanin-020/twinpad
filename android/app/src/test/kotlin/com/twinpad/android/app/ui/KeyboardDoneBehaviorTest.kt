package com.twinpad.android.app.ui

import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.Button
import android.widget.EditText
import androidx.appcompat.app.AppCompatActivity
import com.twinpad.android.app.R
import com.twinpad.android.app.wire.KeyboardAction
import com.twinpad.android.app.wire.KeyboardInputCodec
import com.twinpad.android.app.wire.KeyboardRequestMessage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * TEST-0268 — verifies CR-165 (SPEC-002 R27): la acción Done del IME («Listo»)
 * solo oculta el teclado del teléfono —no envía `keyboard_input`— y el panel
 * sigue visible con el texto; «Aceptar» envía `confirm` y «Cancelar» `cancel`.
 *
 * El IME real (que el teclado del sistema se oculte y vuelva a mostrarse al
 * tocar el campo) se verifica en un teléfono; aquí se cubre lo que la app
 * emite y el estado del overlay.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class KeyboardDoneBehaviorTest {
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

    private fun openWithDemand() {
        controller.apply(KeyboardRequestMessage(on = true, text = "hola", maxLength = 32), gameSelected = true)
    }

    @Test
    fun `done solo oculta el teclado y no envia nada`() {
        openWithDemand()
        assertEquals(View.VISIBLE, overlay.visibility)
        lines.clear()

        input.onEditorAction(EditorInfo.IME_ACTION_DONE)

        assertTrue("Done no debe emitir keyboard_input: $lines", lines.isEmpty())
        assertEquals(View.VISIBLE, overlay.visibility)
        assertEquals("hola", input.text.toString())
    }

    @Test
    fun `aceptar sigue enviando confirm`() {
        openWithDemand()
        lines.clear()

        activity.findViewById<Button>(R.id.btn_keyboard_accept).performClick()

        assertEquals(listOf(KeyboardInputCodec.encode(KeyboardAction.Confirm, "")), lines)
        assertEquals(View.VISIBLE, overlay.visibility)
    }

    @Test
    fun `cancelar envia cancel y cierra el panel`() {
        openWithDemand()
        lines.clear()

        activity.findViewById<Button>(R.id.btn_keyboard_cancel).performClick()

        assertEquals(listOf(KeyboardInputCodec.encode(KeyboardAction.Cancel, "")), lines)
        assertEquals(View.GONE, overlay.visibility)
    }
}
