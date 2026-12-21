package com.twinpad.android.app.ui

import android.app.Activity
import android.text.InputFilter
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import com.twinpad.android.app.R
import com.twinpad.android.app.wire.KeyboardAction
import com.twinpad.android.app.wire.KeyboardInputCodec
import com.twinpad.android.app.wire.KeyboardRequestMessage

/** CR-153: techo de la apertura manual. UTF-8 usa ≤4 B por unidad UTF-16, así
 * que 512 nunca supera `KEYBOARD_TEXT_MAX_BYTES` (2048) al codificar. */
private const val MANUAL_MAX_CHARS: Int = 512

/** CR-153: resultado de resolver la visibilidad del overlay en un cambio de estado. */
internal sealed interface KeyboardOverlayDemand {
    /** Cierra el overlay sin avisar al juego. */
    data object Close : KeyboardOverlayDemand

    /** Mantiene la apertura manual vigente. */
    data object Keep : KeyboardOverlayDemand

    /** Abre el overlay con la demanda del juego. */
    data class Open(val request: KeyboardRequestMessage) : KeyboardOverlayDemand
}

/**
 * CR-153: regla pura del overlay — la demanda del juego (`keyboard_request`
 * con «cemu» seleccionado) manda; sin demanda, una apertura manual solo se
 * mantiene mientras haya juego elegido, y el fin de sesión cierra el overlay.
 */
internal object KeyboardOverlayPolicy {
    fun resolve(
        request: KeyboardRequestMessage?,
        gameSelected: Boolean,
        manual: Boolean,
    ): KeyboardOverlayDemand {
        val demand = request?.takeIf { it.on && gameSelected }
        return when {
            demand != null -> KeyboardOverlayDemand.Open(demand)
            // El juego cerró su teclado: la apertura manual ya no tiene destino.
            request?.on == false && gameSelected -> KeyboardOverlayDemand.Close
            manual && gameSelected -> KeyboardOverlayDemand.Keep
            else -> KeyboardOverlayDemand.Close
        }
    }
}

/**
 * CR-044: overlay de teclado de la sesión; reemplaza al teclado en pantalla de
 * Cemu mientras Twinpad esté conectado (el HLE `swkbd` no dibuja su overlay y
 * publica `keyboard_request` con el texto vigente y el techo de caracteres).
 *
 * El IME del teléfono vive bajo demanda: solo con el juego «cemu»
 * seleccionado y `keyboard_request on=true` se muestra. Cada cambio del IME
 * envía un `keyboard_input update` con el texto completo en base64url;
 * «Aceptar» envía `confirm` y «Cancelar» `cancel`. CR-165: la acción Done del
 * IME («Listo») solo oculta el teclado del teléfono, sin línea al wire: el
 * panel y el texto siguen abiertos y editables, y tocar el campo vuelve a
 * mostrar el IME. El desaparecer gobernado por Cemu (`on=false`) solo
 * oculta el overlay (ya conoce el cierre: no se replica hacia el wire).
 *
 * CR-153: el botón de teclado de la sesión abre el mismo overlay a mano,
 * sin esperar `keyboard_request`. Lo escrito sigue saliendo como
 * `keyboard_input` por la sesión viva, así que viaja por LAN o por el canal
 * SPP de Bluetooth según el transporte elegido en el drawer; no hay wire
 * nuevo ni ruta propia.
 */
class KeyboardOverlayController(
    private val activity: Activity,
    private val onLine: (String) -> Unit,
) {
    private val overlay = activity.findViewById<android.view.View>(R.id.keyboard_overlay)
    private val input = activity.findViewById<EditText>(R.id.keyboard_input)
    private val accept = activity.findViewById<android.widget.Button>(R.id.btn_keyboard_accept)
    private val cancel = activity.findViewById<android.widget.Button>(R.id.btn_keyboard_cancel)
    private val inputManager =
        activity.getSystemService(Activity.INPUT_METHOD_SERVICE) as InputMethodManager

    /** True mientras el overlay está visible (los watchers miran esto). */
    private var openState = false

    /** True mientras se aplica texto remoto: evita eco de la sync al wire. */
    private var applyingRemote = false

    /** CR-153: true cuando la apertura fue del usuario, no de `keyboard_request`. */
    private var manual = false

    /** Techo aplicado al campo; solo se reasignan los filtros cuando cambia. */
    private var appliedMaxLength: Int? = null

    init {
        input.addTextChangedListener(
            object : android.text.TextWatcher {
                override fun beforeTextChanged(
                    s: CharSequence?,
                    start: Int,
                    count: Int,
                    after: Int,
                ) = Unit

                override fun onTextChanged(
                    s: CharSequence?,
                    start: Int,
                    before: Int,
                    count: Int,
                ) = Unit

                override fun afterTextChanged(s: android.text.Editable?) {
                    if (openState && !applyingRemote) send(KeyboardAction.Update, s?.toString().orEmpty())
                }
            },
        )
        input.setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_DONE) {
                // CR-165: «Listo» cierra el teclado, no el form: el texto sigue
                // en el panel para corregirlo o aceptarlo con «Aceptar».
                hideIme()
                true
            } else {
                false
            }
        }
        // CR-165: con el IME oculto por Done, tocar el campo lo trae de vuelta.
        input.setOnClickListener { showIme() }
        accept.setOnClickListener { accept() }
        cancel.setOnClickListener { dismiss() }
        // CR-153: botón de teclado de la sesión (debajo de ajustes).
        activity.findViewById<android.widget.ImageButton>(R.id.btn_keyboard)
            .setOnClickListener { toggleManual() }
        // El overlay muere con la actividad; no hay nada que liberar.
    }

    /** Aplica la demanda vigente combinada (juego «cemu» + `keyboard_request`). */
    fun apply(
        request: KeyboardRequestMessage?,
        gameSelected: Boolean,
    ) {
        val demand = KeyboardOverlayPolicy.resolve(request, gameSelected, manual)
        when (demand) {
            KeyboardOverlayDemand.Close -> close(notifyGame = false)
            KeyboardOverlayDemand.Keep -> Unit
            is KeyboardOverlayDemand.Open -> {
                manual = false
                open(demand.request)
            }
        }
    }

    /**
     * CR-153: botón de teclado de la sesión. Abre el overlay a mano (texto
     * vacío y sin techo del juego); con el overlay ya abierto, lo cierra como
     * «Cancelar».
     */
    fun toggleManual() {
        if (openState) {
            dismiss()
            return
        }
        manual = true
        show("", MANUAL_MAX_CHARS)
    }

    /** Cierre por el usuario (botón «Cancelar»): informa de `cancel` a Cemu. */
    fun dismiss() = close(notifyGame = true)

    private fun open(demand: KeyboardRequestMessage) = show(demand.text, demand.maxLength)

    /** Muestra el overlay y sincroniza texto/techo sin pisar el IME si no cambian. */
    private fun show(
        text: String,
        maxLength: Int,
    ) {
        val opening = !openState
        if (opening) {
            overlay.visibility = android.view.View.VISIBLE
            openState = true
        }
        // Aplica texto/techo solo si difieren: el eco de Cemu tras aplicar
        // cada update no debe reiniciar cursor ni composición del IME.
        applyingRemote = true
        if (input.text?.toString() != text) {
            input.setText(text)
            input.setSelection(input.text?.length ?: 0)
        }
        applyingRemote = false
        if (appliedMaxLength != maxLength) {
            appliedMaxLength = maxLength
            input.filters = arrayOf(InputFilter.LengthFilter(maxLength))
        }
        if (opening) {
            // Al mostrar el overlay en el mismo instante que pide el foco, el
            // IME puede abrirse sin sesión de entrada activa (sin onStartInputView)
            // y las pulsaciones no llegan al campo. Pedir foco primero y mostrar
            // el IME después deja que Android asiente la conexión de entrada.
            input.requestFocus()
            input.post {
                if (openState) showIme()
            }
        }
    }

    /** CR-165: oculta el teclado del teléfono sin tocar overlay ni texto. */
    private fun hideIme() {
        inputManager.hideSoftInputFromWindow(input.windowToken, 0)
    }

    private fun showIme() {
        inputManager.showSoftInput(input, InputMethodManager.SHOW_IMPLICIT)
    }

    private fun close(notifyGame: Boolean) {
        if (!openState) return
        openState = false
        manual = false
        appliedMaxLength = null
        hideIme()
        overlay.visibility = android.view.View.GONE
        if (notifyGame) send(KeyboardAction.Cancel, "")
    }

    private fun accept() {
        if (!openState) return
        // El HLE «siempre acepta la entrada» (swkbd_finishInput): el juego
        // cierra el form y el `off` de vuelta llega por su disappear.
        send(KeyboardAction.Confirm, "")
    }

    private fun send(
        action: KeyboardAction,
        text: String,
    ) {
        onLine(KeyboardInputCodec.encode(action, text))
    }
}
