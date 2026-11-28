package com.twinpad.android.app.ui

import com.twinpad.android.app.wire.KeyboardRequestMessage
import org.junit.Assert.assertEquals
import org.junit.Test

/** TEST-0263 — CR-153: el overlay de teclado se abre con la demanda del
 * juego (`keyboard_request` con «cemu» seleccionado), mantiene la apertura
 * manual mientras haya juego elegido y se cierra con el fin de sesión o con
 * `on=false`. */
class KeyboardOverlayPolicyTest {
    private val demand = KeyboardRequestMessage(on = true, text = "hola", maxLength = 24)

    @Test
    fun `game request opens the overlay with its text and limit`() {
        assertEquals(
            KeyboardOverlayDemand.Open(demand),
            KeyboardOverlayPolicy.resolve(demand, gameSelected = true, manual = false),
        )
    }

    @Test
    fun `game request without the game selected does not open`() {
        assertEquals(
            KeyboardOverlayDemand.Close,
            KeyboardOverlayPolicy.resolve(demand, gameSelected = false, manual = false),
        )
    }

    @Test
    fun `manual open survives a missing demand while a game is selected`() {
        assertEquals(
            KeyboardOverlayDemand.Keep,
            KeyboardOverlayPolicy.resolve(null, gameSelected = true, manual = true),
        )
    }

    @Test
    fun `manual open closes when the session loses its game`() {
        assertEquals(
            KeyboardOverlayDemand.Close,
            KeyboardOverlayPolicy.resolve(null, gameSelected = false, manual = true),
        )
    }

    @Test
    fun `game closing the keyboard closes the overlay`() {
        assertEquals(
            KeyboardOverlayDemand.Close,
            KeyboardOverlayPolicy.resolve(
                KeyboardRequestMessage(on = false, text = "", maxLength = 0),
                gameSelected = true,
                manual = true,
            ),
        )
    }

    @Test
    fun `manual open away from cemu is not reopened by a foreign request`() {
        assertEquals(
            KeyboardOverlayDemand.Close,
            KeyboardOverlayPolicy.resolve(demand, gameSelected = false, manual = true),
        )
    }
}
