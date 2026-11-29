package com.twinpad.android.app.surface

/** Gesto de edición sobre un control (SPEC-008 §4/§6, CR-157). */
enum class EditGesture { MOVE, RESIZE }

/** Arrastre en curso: control, gesto y punto de agarre normalizado. */
data class EditDrag(
    val index: Int,
    val gesture: EditGesture,
    val origin: TouchControl,
    val grabX: Float,
    val grabY: Float,
)

/** Fracción del ancho/alto del control que actúa como esquina de tamaño. */
private const val RESIZE_CORNER_FRACTION = 0.35f

/**
 * Índice del control bajo el punto para edición (SPEC-008 §4, CR-157): se
 * usa el rectángulo completo (no la hitbox circular del uso táctil) para que
 * mover/redimensionar sea predecible; a igualdad gana el superior.
 */
fun editIndexAt(
    controls: List<TouchControl>,
    nx: Float,
    ny: Float,
): Int {
    for (index in controls.indices.reversed()) {
        val control = controls[index]
        val inside =
            nx >= control.x && nx <= control.x + control.w &&
                ny >= control.y && ny <= control.y + control.h
        if (inside) return index
    }
    return -1
}

/** `true` si el punto cae en la esquina inferior derecha (redimensionar). */
fun isResizeCorner(
    control: TouchControl,
    nx: Float,
    ny: Float,
): Boolean {
    val cornerX = control.x + control.w * (1f - RESIZE_CORNER_FRACTION)
    val cornerY = control.y + control.h * (1f - RESIZE_CORNER_FRACTION)
    return nx >= cornerX && nx <= control.x + control.w && ny >= cornerY && ny <= control.y + control.h
}

/** Arrastre iniciado en el control bajo el punto, o `null` si no hay control. */
fun beginDrag(
    draft: ProfileDraft,
    nx: Float,
    ny: Float,
): EditDrag? {
    val index = editIndexAt(draft.controls, nx, ny)
    val control = draft.controls.getOrNull(index) ?: return null
    val gesture = if (isResizeCorner(control, nx, ny)) EditGesture.RESIZE else EditGesture.MOVE
    return EditDrag(index, gesture, control, nx, ny)
}

/**
 * Aplica el arrastre a la copia en edición (SPEC-008 §4/§11 R4, CR-157):
 * mover conserva el tamaño y redimensionar conserva el origen; ambos
 * respetan el tamaño mínimo y los límites de la superficie.
 */
fun ProfileDraft.applyDrag(
    drag: EditDrag,
    nx: Float,
    ny: Float,
): ProfileDraft {
    val dx = nx - drag.grabX
    val dy = ny - drag.grabY
    val updated =
        when (drag.gesture) {
            EditGesture.MOVE -> drag.origin.movedTo(drag.origin.x + dx, drag.origin.y + dy)
            EditGesture.RESIZE -> drag.origin.resizedTo(drag.origin.w + dx, drag.origin.h + dy)
        }
    return withControl(drag.index) { updated }
}

/**
 * Biblioteca de perfiles nombrados (SPEC-008 §5, CR-157): perfiles, global
 * activo y selección por juego. Todas las operaciones son puras; la E/S vive
 * en [ControlProfileStore].
 */
data class ProfileLibrary(
    val profiles: List<NamedControlProfile> = emptyList(),
    val activeGlobal: String? = null,
    val selectedByGame: Map<String, String> = emptyMap(),
) {
    /** Crea o reemplaza el perfil por nombre (mismo nombre = edición). */
    fun withProfile(profile: NamedControlProfile): ProfileLibrary {
        val index = profiles.indexOfFirst { it.name == profile.name }
        val updated =
            if (index >= 0) {
                profiles.toMutableList().also { it[index] = profile }
            } else {
                profiles + profile
            }
        return copy(profiles = updated)
    }

    /** Elimina el perfil y limpia cualquier selección que lo apuntara. */
    fun withoutProfile(name: String): ProfileLibrary =
        copy(
            profiles = profiles.filterNot { it.name == name },
            activeGlobal = activeGlobal?.takeIf { it != name },
            selectedByGame = selectedByGame.filterValues { it != name },
        )

    /** Marca el global activo (`null` = sin global, fallback al preset). */
    fun withGlobalSelection(name: String?): ProfileLibrary = copy(activeGlobal = name)

    /** Marca el perfil del juego (`null` = sin selección para ese juego). */
    fun withGameSelection(
        game: String,
        name: String?,
    ): ProfileLibrary {
        val updated = selectedByGame.toMutableMap()
        if (name == null) updated.remove(game) else updated[game] = name
        return copy(selectedByGame = updated)
    }

    /** Perfil que la superficie debe mostrar para [game] (R2). */
    fun resolve(game: String): NamedControlProfile? {
        // Elección explícita del preset para este juego (CR-157): no se cae
        // al global activo porque el usuario ha pedido la plantilla.
        if (selectedByGame[game] == PRESET_SELECTION) return null
        val resolved =
            resolveActiveProfile(
                profiles,
                selectedByGame[game],
                activeGlobal,
            ) ?: return null
        return resolved.takeIf { it.profileScope != ProfileScope.GAME || it.game == game }
    }

    /** Perfil global en uso, solo si existe en la biblioteca. */
    fun activeGlobalProfile(): NamedControlProfile? =
        profiles.firstOrNull { it.profileScope == ProfileScope.GLOBAL && it.name == activeGlobal }

    /** `true` si una edición con este nombre reemplazaría un perfil existente. */
    fun containsName(name: String): Boolean = profiles.any { it.name == name }

    companion object {
        /** Selección por juego que fuerza la plantilla de solo lectura. */
        const val PRESET_SELECTION: String = ":preset"

        fun from(document: NamedProfileCodec.Document): ProfileLibrary =
            ProfileLibrary(document.profiles, document.activeGlobal, document.selectedByGame)
    }
}

/** Documento persistible de la biblioteca (SPEC-008 §5, CR-157). */
fun ProfileLibrary.toDocument(): NamedProfileCodec.Document =
    NamedProfileCodec.Document(
        format = NamedProfileCodec.FORMAT,
        profiles = profiles,
        activeGlobal = activeGlobal,
        selectedByGame = selectedByGame,
    )
