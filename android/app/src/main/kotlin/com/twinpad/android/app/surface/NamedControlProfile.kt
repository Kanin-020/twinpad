package com.twinpad.android.app.surface

import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlin.math.max
import kotlin.math.min

/** Alcance de un perfil táctil (SPEC-008 §2, CR-157): global o de un juego. */
enum class ProfileScope { GLOBAL, GAME }

/** Perfil nombrado del dispositivo (SPEC-008 §2/§5, CR-157). */
@Serializable
data class NamedControlProfile(
    /** Nombre visible y clave del perfil (1–64 chars). */
    val name: String,
    /** `global` o `game` (SPEC-008 §6, CR-157). */
    val scope: String,
    /** Juego asociado cuando `scope == "game"`; vacío si es global. */
    val game: String = "",
    val controls: List<TouchControl>,
) {
    val profileScope: ProfileScope get() = if (scope == SCOPE_GAME) ProfileScope.GAME else ProfileScope.GLOBAL

    /** Copia del perfil para la superficie (SPEC-008 §5). */
    fun toProfile(): ControlProfile = ControlProfile(if (profileScope == ProfileScope.GAME) game else "", controls)

    companion object {
        const val SCOPE_GLOBAL = "global"
        const val SCOPE_GAME = "game"
    }
}

/**
 * Resolución pura del perfil a mostrar (SPEC-008 §11 R2, CR-157): selección
 * del juego → perfil global activo → distribución predeterminada (`null`).
 * Sin perfiles aplicables devuelve `null` y el caller usa la plantilla.
 */
fun resolveActiveProfile(
    profiles: List<NamedControlProfile>,
    selectedGameProfile: String?,
    selectedGlobalProfile: String?,
): NamedControlProfile? {
    val game = profiles.firstOrNull { it.profileScope == ProfileScope.GAME && it.name == selectedGameProfile }
    if (game != null) return game
    return profiles.firstOrNull { it.profileScope == ProfileScope.GLOBAL && it.name == selectedGlobalProfile }
}

/** Estado editable de la copia en edición (SPEC-008 §6 `S0`). */
data class ProfileDraft(
    val name: String,
    val scope: ProfileScope,
    val game: String,
    val controls: List<TouchControl>,
)

/** Crea una copia editable de [source] con el nombre y alcance indicados. */
fun draftFrom(
    source: NamedControlProfile?,
    preset: ControlProfile,
    name: String,
    scope: ProfileScope,
    game: String,
): ProfileDraft {
    val controls = source?.controls ?: preset.controls
    return ProfileDraft(
        name = name,
        scope = scope,
        game = if (scope == ProfileScope.GAME) game else "",
        controls = controls,
    )
}

/** Convierte el borrador validado en perfil persistible. */
fun ProfileDraft.toNamedProfile(): NamedControlProfile =
    NamedControlProfile(
        name = name,
        scope = if (scope == ProfileScope.GAME) NamedControlProfile.SCOPE_GAME else NamedControlProfile.SCOPE_GLOBAL,
        game = game,
        controls = controls,
    )

/**
 * Mueve un control dentro de la superficie (SPEC-008 §4/§11 R3/R4, CR-157):
 * el origen se mantiene en 0…1 y el control nunca sale de la superficie.
 */
fun TouchControl.movedTo(
    x: Float,
    y: Float,
): TouchControl {
    val clampedX = clampOrigin(x, w)
    val clampedY = clampOrigin(y, h)
    return copy(x = clampedX, y = clampedY)
}

/**
 * Redimensiona un control con tamaño mínimo (§4: ≥ 0.05) sin salir de la
 * superficie ni deformar su origen.
 */
fun TouchControl.resizedTo(
    width: Float,
    height: Float,
): TouchControl {
    val clampedW = width.coerceIn(MIN_CONTROL_SIZE, MAX_COORD - x)
    val clampedH = height.coerceIn(MIN_CONTROL_SIZE, MAX_COORD - y)
    return copy(w = max(MIN_CONTROL_SIZE, clampedW), h = max(MIN_CONTROL_SIZE, clampedH))
}

/** Abre el selector de perfiles en este control (SPEC-008 §6 `S0`). */
fun ProfileDraft.withControl(
    index: Int,
    transform: (TouchControl) -> TouchControl,
): ProfileDraft {
    val current = controls.getOrNull(index) ?: return this
    return copy(controls = controls.toMutableList().also { it[index] = transform(current) })
}

private const val MIN_CONTROL_SIZE = 0.05f
private const val MAX_COORD = 1f

private fun clampOrigin(
    origin: Float,
    size: Float,
): Float = min(max(origin, 0f), max(0f, MAX_COORD - size))

/**
 * Códec y almacenamiento de perfiles nombrados (SPEC-008 §5, CR-157): un
 * único documento JSON con todos los perfiles, el perfil global activo y la
 * selección por juego. La E/S vive en [ControlProfileStore].
 */
object NamedProfileCodec {
    const val FORMAT: String = "twinpad-profiles-v2"
    const val MAX_NAME_CHARS: Int = 64
    private const val MAX_PROFILES = 64

    private val json =
        Json {
            encodeDefaults = true
            ignoreUnknownKeys = false
        }

    @Serializable
    data class Document(
        val format: String,
        val profiles: List<NamedControlProfile> = emptyList(),
        val activeGlobal: String? = null,
        val selectedByGame: Map<String, String> = emptyMap(),
    )

    /** Serializa el documento validando nombres y perfiles. */
    fun encode(document: Document): String {
        validate(document)
        return json.encodeToString(Document.serializer(), document.copy(format = FORMAT))
    }

    /** Decodifica el documento; documento inválido → [ProfileException]. */
    fun decode(text: String): Document {
        val document =
            try {
                json.decodeFromString(Document.serializer(), text)
            } catch (e: IllegalArgumentException) {
                throw ProfileException(ProfileError.MALFORMED, "JSON de perfiles malformado")
            }
        if (document.format != FORMAT) {
            throw ProfileException(ProfileError.FIELD, "format '${document.format}' != \"$FORMAT\"")
        }
        validate(document)
        return document.copy(activeGlobal = document.activeGlobal?.takeIf { it.isNotEmpty() })
    }

    private fun validate(document: Document) {
        if (document.profiles.size > MAX_PROFILES) {
            throw ProfileException(ProfileError.TOO_MANY_CONTROLS, "más de $MAX_PROFILES perfiles")
        }
        val names = mutableSetOf<String>()
        for (profile in document.profiles) {
            validateProfile(profile, names)
        }
    }

    private fun validateProfile(
        profile: NamedControlProfile,
        names: MutableSet<String>,
    ) {
        if (profile.name.isEmpty() || profile.name.length > MAX_NAME_CHARS) {
            throw ProfileException(ProfileError.FIELD, "nombre de perfil inválido: '${profile.name}'")
        }
        if (!names.add(profile.name)) {
            throw ProfileException(ProfileError.DUPLICATE_ID, "nombre de perfil duplicado: '${profile.name}'")
        }
        when (profile.scope) {
            NamedControlProfile.SCOPE_GLOBAL -> {
                if (profile.game.isNotEmpty()) {
                    throw ProfileException(ProfileError.FIELD, "perfil global '${profile.name}' con juego")
                }
            }
            NamedControlProfile.SCOPE_GAME -> {
                if (profile.game.isEmpty()) {
                    throw ProfileException(ProfileError.FIELD, "perfil de juego '${profile.name}' sin juego")
                }
            }
            else -> throw ProfileException(ProfileError.FIELD, "scope inválido en '${profile.name}': ${profile.scope}")
        }
        ControlProfileCodec.validate(profile.toProfile())
    }
}
