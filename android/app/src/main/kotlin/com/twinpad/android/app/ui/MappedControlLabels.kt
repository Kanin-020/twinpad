package com.twinpad.android.app.ui

import android.app.Activity
import com.twinpad.android.app.R
import com.twinpad.android.app.hid.MappedControl

/**
 * SPEC-002 R4 (i18n): las etiquetas que tienen palabras salen de recursos, así
 * el teléfono las muestra en su idioma (español en `values/`, inglés en
 * `values-en/`). Las siglas del mando (A/B/X/Y, LB/RB, Start…) y las etiquetas
 * que define el perfil del usuario se muestran tal cual.
 */
private val LABEL_RES: Map<MappedControl, Int> =
    mapOf(
        MappedControl.L3 to R.string.gamepad_label_left_stick,
        MappedControl.R3 to R.string.gamepad_label_right_stick,
        MappedControl.EXTRA_2 to R.string.gamepad_label_extra_button,
        MappedControl.STICK_LX to R.string.gamepad_label_left_stick_x,
        MappedControl.STICK_LY to R.string.gamepad_label_left_stick_y,
        MappedControl.STICK_RX to R.string.gamepad_label_right_stick_x,
        MappedControl.STICK_RY to R.string.gamepad_label_right_stick_y,
        MappedControl.TRIGGER_L2 to R.string.gamepad_label_trigger_l,
        MappedControl.TRIGGER_R2 to R.string.gamepad_label_trigger_r,
        MappedControl.DPAD_UP to R.string.gamepad_label_dpad_up,
        MappedControl.DPAD_DOWN to R.string.gamepad_label_dpad_down,
        MappedControl.DPAD_LEFT to R.string.gamepad_label_dpad_left,
        MappedControl.DPAD_RIGHT to R.string.gamepad_label_dpad_right,
    )

/** Recurso de la etiqueta, o `null` si no hay palabras que traducir. */
internal fun MappedControl.labelRes(): Int? = LABEL_RES[this]

/** Etiqueta de la entrada en el idioma del teléfono (respaldo: la del enum). */
internal fun MappedControl.localizedLabel(activity: Activity): String = labelRes()?.let(activity::getString) ?: label
