package com.twinpad.android.app.ui

import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import com.google.android.material.card.MaterialCardView
import com.twinpad.android.app.R
import com.twinpad.android.app.core.PairingUiState
import com.twinpad.android.app.pairing.PairingViewModel

/**
 * CR-097: pinta la lista de conexiones guardadas dentro de
 * `saved_devices_container` (fragment_saved_devices.xml). Mantiene la fila
 * expandida; las acciones delegan en el [PairingViewModel] y piden un nuevo
 * render con [rerender]. La conexión activa (U4/U6) muestra un punto verde,
 * esté o no transmitiendo (CR-138). CR-134: las conexiones inactivas ofrecen
 * «Conectar» (reanudar sin QR) además de «Olvidar».
 */
internal class SavedDevicesRenderer(
    private val activity: PairingActivity,
    private val container: View,
    private val viewModel: PairingViewModel,
    private val rerender: () -> Unit,
) {
    private var expandedSavedId: String? = null

    fun render(state: PairingUiState) {
        val list = container.findViewById<LinearLayout>(R.id.saved_devices_list) ?: return
        val saved = viewModel.savedLinks()
        val activeId = activeSavedSessionId(state)
        list.removeAllViews()
        if (saved.isEmpty()) {
            list.addView(
                TextView(activity).apply {
                    text = activity.getString(R.string.pairing_saved_empty)
                    setTextColor(activity.getColor(R.color.design_quiet_slate))
                },
            )
            return
        }
        saved.forEach { link ->
            val isActive = link.sessionId == activeId
            list.addView(
                linkCard(
                    savedDeviceLabel(link.name, activity.getString(R.string.pairing_saved_device_name)),
                    link.addr,
                    link.sessionId,
                    isActive,
                ),
            )
        }
    }

    /** Card Material de una conexión guardada; al tocarla despliega su acción. */
    private fun linkCard(
        label: String,
        addr: String,
        sessionId: String,
        isActive: Boolean,
    ): View {
        val card =
            LayoutInflater.from(activity).inflate(R.layout.item_saved_device, container as ViewGroup, false)
                as MaterialCardView
        card.findViewById<TextView>(R.id.saved_device_name).text = label
        card.findViewById<TextView>(R.id.saved_device_addr).text = addr
        // CR-138: el punto verde marca la conexión de la sesión vigente.
        card.findViewById<View>(R.id.saved_device_status)
            .visibility = if (isActive) View.VISIBLE else View.GONE
        val expanded = sessionId == expandedSavedId
        val action = card.findViewById<Button>(R.id.saved_device_action)
        action.visibility = if (isActive && expanded) View.VISIBLE else View.GONE
        action.text = activity.getString(R.string.pairing_saved_disconnect)
        action.setOnClickListener {
            expandedSavedId = null
            viewModel.onDisconnectRequested()
            rerender()
        }
        // CR-134: una conexión inactiva se puede conectar (reanudar sin QR) o
        // olvidar; con otra sesión viva «Conectar» queda registrado para cuando
        // esa sesión termine, sin interrumpirla.
        card.findViewById<View>(R.id.saved_device_actions).visibility =
            if (!isActive && expanded) View.VISIBLE else View.GONE
        card.findViewById<Button>(R.id.saved_device_connect).setOnClickListener {
            expandedSavedId = null
            viewModel.connectSavedLink(sessionId)
            rerender()
        }
        card.findViewById<Button>(R.id.saved_device_forget).setOnClickListener {
            expandedSavedId = null
            viewModel.forgetSavedLink(sessionId)
            rerender()
        }
        card.setOnClickListener {
            expandedSavedId = if (expandedSavedId == sessionId) null else sessionId
            rerender()
        }
        return card
    }
}

/**
 * CR-166: la tarjeta muestra siempre nombre + IP. CR-168: el nombre guardado
 * es el `device_name` que el servidor anuncia en el `pair_ack` (SPEC-001 §4.2);
 * si la vinculación no lo tiene (servidor antiguo), se usa la etiqueta local
 * que nombra al servidor. La IP queda siempre visible en la línea inferior.
 */
internal fun savedDeviceLabel(
    name: String,
    fallback: String,
): String = name.ifBlank { fallback }
