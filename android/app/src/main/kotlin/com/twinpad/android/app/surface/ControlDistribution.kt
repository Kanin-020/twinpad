package com.twinpad.android.app.surface

/**
 * Distribuciones de fábrica del mando táctil (CR-196, SPEC-008 §11 R5). Cada
 * una es una VISTA del perfil: el JSON persistido no se reescribe y la vista
 * siempre se aplica sobre el perfil resuelto, así que cambiar de distribución
 * nunca encadena transformaciones.
 */
enum class ControlDistribution {
    /** Perfil tal como está guardado; la de fábrica de Twinpad. */
    TWINPAD,

    /** Twinpad con el stick izquierdo arriba y la cruceta abajo. */
    XBOX,

    /** Twinpad con las etiquetas △ □ ○ ✕ en los cuatro botones de cara. */
    PLAYSTATION,

    /** XBOX con los botones de cara de Nintendo: A derecha, B abajo, X arriba e Y izquierda. */
    NINTENDO,
    ;

    /** El mando físico permuta A↔B y X↔Y en esta distribución (CR-032). */
    val swapsFaceButtons: Boolean
        get() = this == NINTENDO

    /** XBOX y NINTENDO comparten el lado izquierdo: stick arriba, cruceta abajo. */
    val movesLeftSide: Boolean
        get() = this == XBOX || this == NINTENDO
}

/** Etiquetas de los cuatro botones de cara en un mando PlayStation. */
private val PLAYSTATION_LABELS: Map<String, String> =
    mapOf(
        "button_y" to "△",
        "button_x" to "□",
        "button_b" to "○",
        "button_a" to "✕",
    )

private const val MAX_COORD = 1f

/**
 * Lo que sube el lado izquierdo en XBOX y NINTENDO: la cruceta y el stick
 * izquierdo se mueven juntos, un poco, sin cambiar su separación.
 */
private const val LEFT_SIDE_RAISE = 0.02f

/**
 * Aplica [distribution] sobre [profile] (CR-196). Sin forma de cruz
 * reconocible, la permuta de cara no cambia nada ([applyFaceDistribution]);
 * el resto de vistas tampoco inventa controles.
 */
fun applyDistribution(
    profile: ControlProfile,
    distribution: ControlDistribution,
): ControlProfile {
    var result = profile
    if (distribution.movesLeftSide) {
        result = swapDpadAndLeftStick(result)
    }
    if (distribution.swapsFaceButtons) {
        result = applyFaceDistribution(result, nintendo = true)
    }
    if (distribution == ControlDistribution.PLAYSTATION) {
        result = withPlayStationLabels(result)
    }
    return result
}

/** Etiquetas △/□/○/✕ en los botones de cara; ids y HID no cambian. */
private fun withPlayStationLabels(profile: ControlProfile): ControlProfile =
    profile.copy(
        controls =
            profile.controls.map { control ->
                val label = PLAYSTATION_LABELS[control.hid]
                if (control.kind == ControlProfileCodec.KIND_BUTTON && label != null) {
                    control.copy(label = label)
                } else {
                    control
                }
            },
    )

/**
 * XBOX (y NINTENDO): la cruceta y el stick izquierdo intercambian su posición
 * (centros), cada uno conserva su tamaño, y el lado entero sube
 * [LEFT_SIDE_RAISE]; el stick derecho no se mueve.
 */
private fun swapDpadAndLeftStick(profile: ControlProfile): ControlProfile {
    val dpad = profile.controls.firstOrNull { it.kind == ControlProfileCodec.KIND_DPAD } ?: return profile
    val stick = profile.controls.firstOrNull { it.hid == "stick_l" } ?: return profile
    val dpadCenterX = dpad.x + dpad.w / 2
    val dpadCenterY = dpad.y + dpad.h / 2
    val stickCenterX = stick.x + stick.w / 2
    val stickCenterY = stick.y + stick.h / 2
    val movedDpad = dpad.centeredAt(stickCenterX, stickCenterY - LEFT_SIDE_RAISE)
    val movedStick = stick.centeredAt(dpadCenterX, dpadCenterY - LEFT_SIDE_RAISE)
    return profile.copy(
        controls =
            profile.controls.map { control ->
                when (control.id) {
                    dpad.id -> movedDpad
                    stick.id -> movedStick
                    else -> control
                }
            },
    )
}

/** Coloca el control con su centro en (cx, cy), dentro de 0…1. */
private fun TouchControl.centeredAt(
    cx: Float,
    cy: Float,
): TouchControl =
    copy(
        x = (cx - w / 2).coerceIn(0f, MAX_COORD - w),
        y = (cy - h / 2).coerceIn(0f, MAX_COORD - h),
    )
